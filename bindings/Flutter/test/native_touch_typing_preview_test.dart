import 'dart:typed_data';
import 'dart:ui' as ui;

import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_native_reference/rhwp_native_flutter.dart';

import 'native_caret_follow_test.dart'
    show SelectionCaretTransport, openDocument;
import 'native_document_view_test.dart' show pumpUntil;

class _DelayedTypingTransport extends SelectionCaretTransport {
  _DelayedTypingTransport({required bool patch}) {
    delayCaret = patch;
    if (patch) {
      capabilities['renderPatch'] = true;
      capabilities['rasterCacheControls'] = true;
    }
  }

  static const committedText = 'ABBBBB';
  static const committedInk = Color(0xff147ba6);
  String currentText = 'A';
  double caretY = 20, startX = 20, endX = 150;
  int caretPage = 0;
  Size? sheet;
  int? pendingEdit;
  bool delayCaret = false;
  bool acceptOnSubmit = false;
  bool repaginateOnSubmit = false;
  int splits = 0;
  Map<String, Object?>? delayedCaret;
  Map<String, Object?>? submittedEdit;
  final _rasterRevisions = <int, int>{};
  final editedRequests = <Map<String, Object?>>[];
  final presentationRequests = <String>[];

  @override
  Map<String, Object?> get info {
    final position = {
      ...SelectionCaretTransport.point,
      'scalarOffset': currentText.length,
    };
    return {
      ...super.info,
      'selection': {'anchor': position, 'focus': position},
    };
  }

  @override
  Future<Map<String, Object?>> hostRequest(
    Map<String, Object?> request, {
    Uint8List? data,
  }) async {
    final command = request['command'] as Map?;
    final op = command?['op'];
    if (op == 'executeCommand' &&
        (command!['command']! as Map)['command'] == 'splitParagraph') {
      splits++;
      revision++;
      currentText = '';
    }
    if (op == 'applyImeEdit') {
      submittedEdit = Map<String, Object?>.from(command!);
      final id = pendingEdit = ++serial;
      if (acceptOnSubmit) {
        if (repaginateOnSubmit) pages++;
        acceptTyping();
      }
      return {'ok': true, 'requestId': id};
    }

    if (op == 'setRasterCacheLimit') {
      editedRequests.add(Map<String, Object?>.from(command!));
      final id = ++serial;
      completions.add({
        'ok': true,
        'requestId': id,
        'kind': 'rasterCacheLimit',
        'maxBytes': command['maxBytes'],
      });
      return {'ok': true, 'requestId': id};
    }
    final reply = await super.hostRequest(
      op == 'renderPatch'
          ? {
              ...request,
              'command': {...command!, 'op': 'renderRegion'},
            }
          : request,
      data: data,
    );
    if (op == 'pageSize' && sheet != null) {
      _completion(reply)['size'] = {
        'width': sheet!.width,
        'height': sheet!.height,
      };
    }
    if (op == 'pageSize' && revision != 0) {
      presentationRequests.add('pageSize');
      if (repaginateOnSubmit && command!['page'] == 0) {
        _completion(reply)['size'] = {'width': 300.0, 'height': 260.0};
      }
    }
    if (op == 'imeEditContext' && revision != 0) {
      final result = _completion(reply);
      final envelope = result['context']! as Map;
      final context = envelope['context']! as Map;
      context['text'] = currentText;
      context['cursorScalar'] = currentText.length;
      context['anchorScalar'] = currentText.length;
      context['position'] = {
        ...SelectionCaretTransport.point,
        'scalarOffset': currentText.length,
      };
    } else if (op == 'caretRect') {
      final result = _completion(reply);
      result['caret'] = {
        'page': caretPage,
        'x': revision == 0 ? startX : endX,
        'y': caretY,
        'height': 24,
      };
      if (delayCaret && revision > 0) {
        delayedCaret = result;
        completions.remove(result);
      }
    } else if (op == 'renderPatch' ||
        op == 'renderRegion' ||
        op == 'renderTiledRegion') {
      final target = command!['target']! as Map;
      final stamp = target['revision']! as int;
      _rasterRevisions[(reply['requestId']! as int) + 100] = stamp;
      if (stamp != 0) {
        editedRequests.add(Map<String, Object?>.from(command));
        presentationRequests.add(op as String);
      }
    }
    return reply;
  }

  Map<String, Object?> _completion(Map<String, Object?> reply) =>
      completions.firstWhere((item) => item['requestId'] == reply['requestId']);

  void finishCaret() {
    delayCaret = false;
    final result = delayedCaret;
    if (result != null) completions.add(result);
    delayedCaret = null;
  }

  void acceptTyping([String text = committedText]) {
    final request = pendingEdit;
    if (request == null) return;
    pendingEdit = null;
    currentText = text;
    revision++;
    completions.add({
      'ok': true,
      'requestId': request,
      'kind': 'edited',
      'outcome': {'revision': revision},
    });
  }

  @override
  Future<Uint8List> copyAndReleaseBuffer(int buffer, int byteLength) async {
    final stamp = _rasterRevisions.remove(buffer)!;
    final bytes = await super.copyAndReleaseBuffer(buffer, byteLength);
    final color = stamp == 0 ? Colors.white : committedInk;
    final argb = color.toARGB32();
    for (var i = 0; i < bytes.length; i += 4) {
      bytes[i] = (argb >> 16) & 255;
      bytes[i + 1] = (argb >> 8) & 255;
      bytes[i + 2] = argb & 255;
    }
    return bytes;
  }

  @override
  Future<void> releaseBuffer(int buffer) async {
    _rasterRevisions.remove(buffer);
    await super.releaseBuffer(buffer);
  }
}

Future<(int dark, int native)> _lineInk(
  WidgetTester tester,
  GlobalKey boundaryKey, {
  int lineTop = 21,
}) async {
  final boundary =
      boundaryKey.currentContext!.findRenderObject()! as RenderRepaintBoundary;
  return (await tester.runAsync(() async {
    final image = await boundary.toImage();
    try {
      final pixels = (await image.toByteData(
        format: ui.ImageByteFormat.rawRgba,
      ))!;
      int dark = 0, native = 0;
      for (var y = lineTop; y < lineTop + 21; y++) {
        for (var x = 28; x < 105; x++) {
          final offset = (y * image.width + x) * 4;
          final rgba = pixels.getUint32(offset, Endian.big);
          final red = rgba >> 24;
          final green = (rgba >> 16) & 255;
          final blue = (rgba >> 8) & 255;
          if (red < 70 && green < 70 && blue < 70) dark++;
          if (red == 20 && green == 123 && blue == 166) native++;
        }
      }
      return (dark, native);
    } finally {
      image.dispose();
    }
  }))!;
}

void main() {
  const edits = {
    'wrap': 'typing across a tablet line',
    'page': 'typing across a page',
    'hardware': 'a hardware Enter key',
    'action': 'an action-only IME Enter',
    'selector': 'the insertNewline selector',
    'ime': 'an IME paragraph edit followed by its action',
  };
  for (final entry in edits.entries) {
    testWidgets(
      '${entry.value} reveals the new native caret line at tablet resolution before a full tile',
      (tester) async {
        const dpr = 1.8250000476837158;
        const physical = Size(2800, 1481);
        tester.view
          ..physicalSize = physical
          ..devicePixelRatio = dpr;
        addTearDown(tester.view.reset);
        final transport = _DelayedTypingTransport(patch: true)
          ..sheet = const Size(1500, 1600)
          ..startX = 1430
          ..endX = 36
          ..caretY = 780;
        final document = await openDocument(tester, transport);
        final boundary = GlobalKey();
        final controller = NativePagedViewportController();
        NativeDocumentViewport? layout;
        NativeEditorController? editor;
        try {
          await tester.pumpWidget(
            MaterialApp(
              home: RepaintBoundary(
                key: boundary,
                child: NativePagedDocumentView(
                  document: document,
                  controller: controller,
                  touchNavigation: true,
                  onControllerChanged: (value) => editor = value,
                  onViewportReady: (value) => layout = value,
                ),
              ),
            ),
          );
          await pumpUntil(
            tester,
            () => editor?.ready == true && layout?.hasExactPageSize(0) == true,
          );
          // Pre-measure the following sheet, as a warmed document would.
          await pumpUntil(tester, () => layout!.hasExactPageSize(1));
          await tester.tapAt(const Offset(1445, 785));
          await pumpUntil(
            tester,
            () => editor!.pending == 0 && tester.testTextInput.isVisible,
          );
          await tester.pump();
          final kind = entry.key;
          transport
            ..caretY = kind == 'page' ? 40 : 815
            ..caretPage = kind == 'page' ? 1 : 0;
          if (kind == 'hardware') {
            await tester.sendKeyEvent(LogicalKeyboardKey.enter);
          } else if (kind == 'action') {
            await tester.testTextInput.receiveAction(TextInputAction.newline);
          } else if (kind == 'selector') {
            final client =
                tester.state(find.byType(NativeEditorView)) as TextInputClient;
            client.performSelector('insertNewline:');
          } else {
            final isBreak = kind == 'ime';
            if (isBreak) transport.capabilities['imeParagraphBreaks'] = true;
            tester.testTextInput.updateEditingValue(
              TextEditingValue(
                text: isBreak ? 'A\n' : 'AB',
                selection: const TextSelection.collapsed(offset: 2),
              ),
            );
            if (isBreak) {
              await tester.testTextInput.receiveAction(TextInputAction.newline);
            }
            await pumpUntil(tester, () => transport.pendingEdit != null);
            transport.acceptTyping(isBreak ? '' : 'AB');
          }
          // Deliver the original line crop first, while the authoritative
          // post-wrap caret is still in flight.
          await pumpUntil(
            tester,
            () =>
                transport.delayedCaret != null &&
                transport.editedRequests.any((r) => r['op'] == 'renderPatch'),
          );
          for (var i = 0; i < 3; ++i) {
            await tester.pump(const Duration(milliseconds: 1));
            await tester.runAsync(
              () => Future<void>.delayed(const Duration(milliseconds: 2)),
            );
          }
          transport.finishCaret();
          await pumpUntil(
            tester,
            () => editor!.pending == 0 && controller.scrollOffset > 0,
          );
          // Sample the decoded native patch before the 150ms idle tile pass.
          for (var i = 0; i < 12; ++i) {
            await tester.pump(const Duration(milliseconds: 1));
            await tester.runAsync(
              () => Future<void>.delayed(const Duration(milliseconds: 2)),
            );
          }
          final region = layout!
              .geometryFor(transport.caretPage)
              .caret(editor!.caret!);
          final line = (region.top + 1).floor();
          expect(
            line,
            inInclusiveRange(0, (physical.height / dpr).floor() - 21),
          );
          expect(transport.revision, 1);
          expect(
            transport.splits,
            const {'hardware', 'action', 'selector'}.contains(kind) ? 1 : 0,
          );
          final painted = await _lineInk(tester, boundary, lineTop: line);
          expect(
            painted.$2,
            greaterThan(100),
            reason: 'the revealed native line should paint before idle',
          );
          final renders = transport.editedRequests.where(
            (r) => (r['op'] as String).startsWith('render'),
          );
          expect(renders.map((r) => r['op']), ['renderPatch', 'renderPatch']);
          expect(renders.last['page'], transport.caretPage);
          expect(
            (renders.last['region']! as Map)['height'] as num,
            lessThanOrEqualTo(192 / dpr),
          );
        } finally {
          transport.finishCaret();
          transport.acceptTyping();
          await tester.pumpWidget(const SizedBox.shrink());
          await tester.pump(const Duration(milliseconds: 60));
          await tester.runAsync(document.dispose);
          controller.dispose();
        }
      },
    );
  }

  for (final hasPatch in [false, true]) {
    testWidgets(
      hasPatch
          ? 'accepted native ink appears before delayed caret geometry and replaces the previous pixels'
          : 'older engines retain original pixels until the native text strip arrives',
      (tester) async {
        final transport = _DelayedTypingTransport(patch: hasPatch);
        final document = await openDocument(tester, transport);
        final boundary = GlobalKey();
        final controller = NativePagedViewportController();
        NativeDocumentViewport? layout;
        NativeEditorController? editor;
        try {
          await tester.pumpWidget(
            MaterialApp(
              home: MediaQuery(
                data: const MediaQueryData(devicePixelRatio: 1),
                child: Center(
                  child: SizedBox(
                    width: 300,
                    height: 160,
                    child: RepaintBoundary(
                      key: boundary,
                      child: NativePagedDocumentView(
                        document: document,
                        controller: controller,
                        touchNavigation: true,
                        onControllerChanged: (value) => editor = value,
                        onViewportReady: (value) => layout = value,
                      ),
                    ),
                  ),
                ),
              ),
            ),
          );
          await pumpUntil(
            tester,
            () => editor?.ready == true && layout?.hasExactPageSize(0) == true,
          );
          final top = tester.getTopLeft(find.byType(NativeEditorView));
          await tester.tapAt(top + const Offset(35, 35));
          await pumpUntil(
            tester,
            () => editor!.pending == 0 && tester.testTextInput.hasAnyClients,
          );
          await tester.pump();
          expect(await _lineInk(tester, boundary), (0, 0));

          tester.testTextInput.updateEditingValue(
            TextEditingValue(
              text: _DelayedTypingTransport.committedText,
              selection: TextSelection.collapsed(
                offset: _DelayedTypingTransport.committedText.length,
              ),
            ),
          );
          await pumpUntil(tester, () => transport.pendingEdit != null);
          expect(document.info!.revision, 0);
          expect(
            ((transport.submittedEdit!['edit']! as Map)['replacement']!
                as Map)['text'],
            'BBBBB',
          );
          await tester.pump();
          final previewInk = await _lineInk(tester, boundary);
          // The keyboard has text but no resolved document font or baseline.
          // No platform-font glyphs may be painted on the old native page.
          expect(previewInk, (0, 0));

          transport.acceptTyping();
          await pumpUntil(
            tester,
            () =>
                document.info!.revision == 1 &&
                transport.editedRequests.isNotEmpty,
          );
          final region = transport.editedRequests.first['region']! as Map;
          expect(region['height'], inInclusiveRange(24.0, 48.0));
          expect(region['y'], lessThanOrEqualTo(20.0));

          var acceptedInk = (0, 0);
          for (var frame = 0; frame < 30; frame++) {
            await tester.pump(const Duration(milliseconds: 8));
            acceptedInk = await _lineInk(tester, boundary);
            if (acceptedInk.$2 > 100 && acceptedInk.$1 == 0) break;
          }
          expect(acceptedInk.$2, greaterThan(100));
          expect(acceptedInk.$1, 0);
          if (hasPatch) {
            expect(transport.delayedCaret, isNotNull);
            expect(editor!.pending, greaterThan(0));
            transport.finishCaret();
            expect(transport.editedRequests.map((r) => r['op']), [
              'renderPatch',
            ]);
            // A second line changes before the first tile is ready. The old
            // line patch must survive publication of the disjoint new one.
            transport.caretY = 94;
            final moved = editor!.command('moveRight');
            await pumpUntil(
              tester,
              () => editor!.caret?['y'] == 94 && editor!.pending == 0,
            );
            await moved;
            const next = '${_DelayedTypingTransport.committedText}C';
            tester.testTextInput.updateEditingValue(
              const TextEditingValue(
                text: next,
                selection: TextSelection.collapsed(offset: 7),
              ),
            );
            await pumpUntil(tester, () => transport.pendingEdit != null);
            transport.acceptTyping(next);
            await pumpUntil(
              tester,
              () =>
                  transport.editedRequests
                      .where((r) => r['op'] == 'renderPatch')
                      .length ==
                  2,
            );
            var secondInk = (0, 0);
            for (var frame = 0; frame < 30 && secondInk.$2 == 0; ++frame) {
              await tester.pump(const Duration(milliseconds: 5));
              secondInk = await _lineInk(tester, boundary, lineTop: 95);
            }
            expect(secondInk.$2, greaterThan(100));
            expect((await _lineInk(tester, boundary)).$2, greaterThan(100));
            expect(transport.editedRequests.map((r) => r['op']), [
              'renderPatch',
              'renderPatch',
            ]);
            await tester.pump(const Duration(milliseconds: 200));
            await pumpUntil(
              tester,
              () => transport.editedRequests.any(
                (r) => r['op'] == 'renderRegion',
              ),
            );
            expect(
              transport.editedRequests.skip(1).take(3).map((r) => r['op']),
              ['renderPatch', 'setRasterCacheLimit', 'renderRegion'],
            );
          } else {
            expect(transport.editedRequests.first['op'], 'renderRegion');
          }
        } finally {
          transport.finishCaret();
          transport.acceptTyping();
          await tester.pumpWidget(const SizedBox.shrink());
          await tester.pump(const Duration(milliseconds: 50));
          await tester.runAsync(document.dispose);
          controller.dispose();
        }
      },
    );
  }

  for (final repaginated in [false, true]) {
    testWidgets(
      repaginated
          ? 'repagination remeasures before the deferred native edit patch'
          : 'accepted native ink can lead page measurement after touch',
      (tester) async {
        final transport = _DelayedTypingTransport(patch: true);
        final document = await openDocument(tester, transport);
        final boundary = GlobalKey();
        final controller = NativePagedViewportController();
        NativeDocumentViewport? layout;
        NativeEditorController? editor;
        try {
          await tester.pumpWidget(
            MaterialApp(
              home: MediaQuery(
                data: const MediaQueryData(devicePixelRatio: 1),
                child: Center(
                  child: SizedBox(
                    width: 300,
                    height: 160,
                    child: RepaintBoundary(
                      key: boundary,
                      child: NativePagedDocumentView(
                        document: document,
                        controller: controller,
                        touchNavigation: true,
                        onControllerChanged: (value) => editor = value,
                        onViewportReady: (value) => layout = value,
                      ),
                    ),
                  ),
                ),
              ),
            ),
          );
          await pumpUntil(
            tester,
            () => editor?.ready == true && layout?.hasExactPageSize(0) == true,
          );
          final top = tester.getTopLeft(find.byType(NativeEditorView));
          await tester.tapAt(top + const Offset(35, 35));
          await pumpUntil(
            tester,
            () => editor!.pending == 0 && tester.testTextInput.hasAnyClients,
          );
          await tester.pump();
          final pointer = await tester.startGesture(
            top + const Offset(200, 65),
          );
          // The gesture is recognized but stops at the top of the document.
          await pointer.moveBy(const Offset(0, 45));
          transport
            ..acceptOnSubmit = true
            ..repaginateOnSubmit = repaginated;
          tester.testTextInput.updateEditingValue(
            const TextEditingValue(
              text: _DelayedTypingTransport.committedText,
              selection: TextSelection.collapsed(
                offset: _DelayedTypingTransport.committedText.length,
              ),
            ),
          );
          await tester.idle();
          expect(document.info?.pageCount, repaginated ? 3 : 2);
          expect(transport.delayedCaret, isNotNull);
          expect(transport.editedRequests, isEmpty);
          await pointer.cancel();
          transport.finishCaret();

          await pumpUntil(
            tester,
            () => transport.presentationRequests.isNotEmpty,
          );
          expect(
            transport.presentationRequests.first,
            repaginated ? 'pageSize' : 'renderPatch',
          );
          // Neither the prior page nor the delayed geometry is replaced with
          // locally typeset glyphs. The only new pixels come from Native.
          var ink = (0, 0);
          for (var i = 0; i < 30 && ink.$2 == 0; i++) {
            await tester.pump(const Duration(milliseconds: 5));
            ink = await _lineInk(tester, boundary);
          }
          expect(ink.$1, 0);
          expect(ink.$2, greaterThan(100));
          if (repaginated) expect(layout?.pages.first.height, 260);
          await tester.pump(const Duration(milliseconds: 200));
          await pumpUntil(
            tester,
            () => transport.presentationRequests.contains('pageSize'),
          );
        } finally {
          transport.finishCaret();
          transport.acceptTyping();
          await tester.pumpWidget(const SizedBox.shrink());
          await tester.pump(const Duration(milliseconds: 50));
          await tester.runAsync(document.dispose);
          controller.dispose();
        }
      },
    );
  }

  for (final obscured in [false, true]) {
    testWidgets(
      obscured
          ? 'a late keyboard shrink reveals a first typing caret that it covers'
          : 'a late keyboard shrink keeps a visible first typing caret still',
      (tester) async {
        final transport = _DelayedTypingTransport(patch: true)..caretY = 68;
        final document = await openDocument(tester, transport);
        final controller = NativePagedViewportController();
        final height = ValueNotifier<double>(160);
        NativeDocumentViewport? layout;
        NativeEditorController? editor;
        try {
          await tester.pumpWidget(
            MaterialApp(
              home: MediaQuery(
                data: const MediaQueryData(devicePixelRatio: 1),
                child: Center(
                  child: ValueListenableBuilder<double>(
                    valueListenable: height,
                    builder: (_, height, child) =>
                        SizedBox(width: 300, height: height, child: child),
                    child: NativePagedDocumentView(
                      document: document,
                      controller: controller,
                      touchNavigation: true,
                      onControllerChanged: (value) => editor = value,
                      onViewportReady: (value) => layout = value,
                    ),
                  ),
                ),
              ),
            ),
          );
          await pumpUntil(
            tester,
            () => editor?.ready == true && layout?.hasExactPageSize(0) == true,
          );
          final view = find.byType(NativeEditorView);
          await tester.tapAt(tester.getTopLeft(view) + const Offset(20, 70));
          await pumpUntil(
            tester,
            () => editor!.pending == 0 && tester.testTextInput.isVisible,
          );
          // The IME opens while the view still has an intermediate height.
          height.value = 112;
          await pumpUntil(tester, () => layout!.viewport.height == 112);
          expect(controller.scrollOffset, 0);

          tester.testTextInput.updateEditingValue(
            const TextEditingValue(
              text: 'A한',
              selection: TextSelection.collapsed(offset: 2),
            ),
          );
          await pumpUntil(tester, () => transport.pendingEdit != null);
          transport.caretY = obscured ? 84 : 70;
          transport.acceptTyping('A한');
          await pumpUntil(tester, () => transport.delayedCaret != null);
          transport.finishCaret();
          await pumpUntil(tester, () => editor!.pending == 0);
          await tester.pump();
          final before = layout!.geometryFor(0).caret(editor!.caret!);
          expect(before.bottom, obscured ? 108 : 94);
          expect(controller.scrollOffset, 0);

          height.value = 100;
          await pumpUntil(tester, () => layout!.viewport.height == 100);
          final after = layout!.geometryFor(0).caret(editor!.caret!);
          if (obscured) {
            expect(controller.scrollOffset, greaterThan(0));
            expect(after.bottom, lessThanOrEqualTo(100));
          } else {
            expect(controller.scrollOffset, 0);
            expect(after, before);
          }
        } finally {
          transport.finishCaret();
          transport.acceptTyping();
          await tester.pumpWidget(const SizedBox.shrink());
          await tester.pump(const Duration(milliseconds: 50));
          await tester.runAsync(document.dispose);
          controller.dispose();
          height.dispose();
        }
      },
    );
  }
}
