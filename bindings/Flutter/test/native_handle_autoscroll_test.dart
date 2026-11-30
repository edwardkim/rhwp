import 'dart:typed_data';

import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_native_reference/rhwp_native_flutter.dart';

import 'native_caret_follow_test.dart'
    show SelectionCaretTransport, openDocument;
import 'native_document_view_test.dart' show pumpUntil;

class _HandleTransport extends SelectionCaretTransport {
  _HandleTransport() {
    pages = 12;
    capabilities['textUnitSelection'] = true;
  }

  // Each page contains one paragraph. Its scalar offsets run down the page.
  static Map<String, Object?> position(int page, int scalar) => {
    ...SelectionCaretTransport.point,
    'paragraph': page,
    'scalarOffset': scalar,
  };

  static Map<String, Object?> caret(Map position) => {
    'page': position['paragraph'],
    'x': 32.0 + 21.0 * (position['scalarOffset'] as int).clamp(0, 9),
    'y': 10.0 + 8.0 * (position['scalarOffset'] as int),
    'height': 12.0,
  };

  var anchor = position(0, 0), focus = position(0, 0);
  final hits = <int>[];
  bool holdNextHit = false;
  Map<String, Object?>? heldHit;

  @override
  Map<String, Object?> get info => {
    ...super.info,
    'selection': {'anchor': anchor, 'focus': focus},
  };

  void releaseHit() {
    if (heldHit case final hit?) completions.add(hit);
    heldHit = null;
  }

  @override
  Future<Map<String, Object?>> hostRequest(
    Map<String, Object?> request, {
    Uint8List? data,
  }) async {
    final command = request['command'] as Map?;
    final op = command?['op'];
    if (op == 'executeCommand') {
      final action = command!['command'] as Map;
      if (action['command'] == 'selectTextUnit') {
        final page = (action['position'] as Map)['paragraph'] as int;
        anchor = position(page, 2);
        focus = position(page, 4);
      }
    } else if (op == 'setSelection') {
      final range = command!['selection'] as Map;
      anchor = Map<String, Object?>.from(range['anchor'] as Map);
      focus = Map<String, Object?>.from(range['focus'] as Map);
      spansParagraphs = anchor['paragraph'] != focus['paragraph'];
    }
    final reply = await super.hostRequest(request, data: data);
    if (op != 'hitTest' && op != 'caretRect' && op != 'imeEditContext') {
      return reply;
    }
    final result = completions.firstWhere(
      (entry) => entry['requestId'] == reply['requestId'],
    );
    if (op == 'hitTest') {
      final page = command!['page'] as int;
      final y = command['y'] as num;
      final target = position(page, ((y - 10) / 8).round().clamp(0, 23));
      hits.add(page);
      result['hit'] = {'position': target, 'caret': caret(target)};
      if (holdNextHit) {
        holdNextHit = false;
        completions.remove(result);
        heldHit = result;
      }
    } else if (op == 'caretRect') {
      result['caret'] = caret(command?['position'] as Map? ?? focus);
    } else if (!spansParagraphs) {
      final context = (result['context'] as Map)['context'] as Map;
      context['text'] = 'abcdefghijklmnopqrstuvwx';
      context['anchorScalar'] = anchor['scalarOffset'];
      context['cursorScalar'] = focus['scalarOffset'];
      context['position'] = focus;
    }
    return reply;
  }
}

void main() {
  for (final cancel in [false, true]) {
    final startingPage = cancel ? 5 : 0;
    final ending = cancel ? 'cancel at the top' : 'release at the bottom';
    testWidgets(
      'a held selection handle follows the scrolling pages and stops on $ending',
      (tester) async {
        final transport = _HandleTransport();
        final document = await openDocument(tester, transport);
        final viewport = NativePagedViewportController();
        NativeEditorController? editor;
        TestGesture? grip;
        try {
          await tester.pumpWidget(
            MaterialApp(
              home: Center(
                child: SizedBox(
                  width: 300,
                  height: 180,
                  child: NativePagedDocumentView(
                    document: document,
                    controller: viewport,
                    touchNavigation: true,
                    onControllerChanged: (value) => editor = value,
                  ),
                ),
              ),
            ),
          );
          await pumpUntil(tester, () => editor?.ready == true);
          if (cancel) {
            viewport.jumpToPage(startingPage);
          }
          final view = find.byType(NativeEditorView);
          await pumpUntil(
            tester,
            () =>
                tester
                    .widget<NativeEditorView>(view)
                    .pageViewports
                    ?.containsKey(startingPage) ==
                true,
          );
          final bounds = tester.getRect(view);
          final word = await tester.startGesture(
            bounds.topLeft + const Offset(70, 56),
          );
          await tester.pump(kLongPressTimeout);
          final handle = find.byKey(
            ValueKey(
              cancel
                  ? 'nativeSelectionStartHandle'
                  : 'nativeSelectionEndHandle',
            ),
          );
          await pumpUntil(tester, () => handle.evaluate().isNotEmpty);
          await word.up();
          Map<String, Object?> fixed() =>
              cancel ? transport.focus : transport.anchor;
          Map<String, Object?> moving() =>
              cancel ? transport.anchor : transport.focus;
          final fixedPosition = _HandleTransport.position(
            startingPage,
            cancel ? 4 : 2,
          );
          expect(fixed(), fixedPosition);

          final knob = tester.getCenter(handle);
          grip = await tester.startGesture(knob);
          // Cross touch slop away from the edge before parking at the bottom.
          await grip.moveBy(const Offset(23, 0));
          await tester.pump();
          await pumpUntil(tester, () => editor!.pending == 0);
          transport.holdNextHit = true;
          final originalScroll = viewport.scrollOffset;
          await grip.moveTo(
            Offset(knob.dx, cancel ? bounds.top + 3 : bounds.bottom - 3),
          );
          await pumpUntil(tester, () => transport.heldHit != null);
          final heldCount = transport.hits.length;
          // The current endpoint's page scrolls entirely out while the native
          // request is pending. There are no more physical pointer moves.
          await pumpUntil(
            tester,
            () =>
                (viewport.scrollOffset - originalScroll).abs() >
                bounds.height + 60,
          );
          expect(transport.hits, hasLength(heldCount));
          expect(fixed(), fixedPosition);
          transport.releaseHit();
          bool onNewPage(int page) =>
              cancel ? page < startingPage : page > startingPage;
          await pumpUntil(
            tester,
            () => onNewPage(moving()['paragraph'] as int),
          );
          expect(transport.hits.skip(heldCount).any(onNewPage), isTrue);
          expect(fixed(), fixedPosition);
          expect(
            viewport.scrollOffset,
            inExclusiveRange(0, viewport.maxScrollExtent),
          );

          if (cancel) {
            // The pointer is still stationary. Cancel with another hit in
            // flight, then release its reply after the viewport has stopped.
            transport.holdNextHit = true;
            await pumpUntil(tester, () => transport.heldHit != null);
            final previous = Map.of(moving());
            await grip.cancel();
            grip = null;
            final offsetAtCancel = viewport.scrollOffset;
            await tester.pump(const Duration(milliseconds: 32));
            expect(viewport.scrollOffset, offsetAtCancel);
            transport.releaseHit();
            await pumpUntil(tester, () => editor!.pending == 0);
            expect(moving(), previous);
          } else {
            await grip.up();
            grip = null;
          }
          await tester.pump();
          await pumpUntil(tester, () => editor!.pending == 0);
          final stoppedOffset = viewport.scrollOffset;
          final stoppedHits = transport.hits.length;
          final finalSelection = Map.of(moving());
          for (var frame = 0; frame < 12; frame++) {
            await tester.pump(const Duration(milliseconds: 16));
          }
          expect(viewport.scrollOffset, stoppedOffset);
          expect(transport.hits.length, stoppedHits);
          expect(moving(), finalSelection);
          expect(fixed(), fixedPosition);
          expect(tester.takeException(), isNull);
        } finally {
          transport.releaseHit();
          await grip?.cancel();
          await tester.pumpWidget(const SizedBox.shrink());
          await tester.pump();
          await tester.runAsync(document.dispose);
          viewport.dispose();
        }
      },
    );
  }
}
