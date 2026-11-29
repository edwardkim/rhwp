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
  static const committedText = 'ABBBBB';
  static const committedInk = Color(0xff147ba6);
  int? pendingEdit;
  Map<String, Object?>? submittedEdit;
  final _rasterRevisions = <int, int>{};
  final editedRequests = <Map<String, Object?>>[];

  @override
  Map<String, Object?> get info {
    final position = {
      ...SelectionCaretTransport.point,
      'scalarOffset': revision == 0 ? 1 : committedText.length,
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
    if (op == 'applyImeEdit') {
      submittedEdit = Map<String, Object?>.from(command!);
      pendingEdit = ++serial;
      return {'ok': true, 'requestId': pendingEdit};
    }

    final reply = await super.hostRequest(request, data: data);
    if (op == 'imeEditContext' && revision != 0) {
      final result = _completion(reply);
      final envelope = result['context']! as Map;
      final context = envelope['context']! as Map;
      context['text'] = committedText;
      context['cursorScalar'] = committedText.length;
      context['anchorScalar'] = committedText.length;
      context['position'] = {
        ...SelectionCaretTransport.point,
        'scalarOffset': committedText.length,
      };
    } else if (op == 'caretRect') {
      final result = _completion(reply);
      result['caret'] = {
        'page': 0,
        'x': revision == 0 ? 20 : 150,
        'y': 20,
        'height': 24,
      };
    } else if (op == 'renderRegion' || op == 'renderTiledRegion') {
      final target = command!['target']! as Map;
      final stamp = target['revision']! as int;
      _rasterRevisions[(reply['requestId']! as int) + 100] = stamp;
      if (stamp != 0) editedRequests.add(Map<String, Object?>.from(command));
    }
    return reply;
  }

  Map<String, Object?> _completion(Map<String, Object?> reply) =>
      completions.firstWhere((item) => item['requestId'] == reply['requestId']);

  void acceptTyping() {
    final request = pendingEdit;
    if (request == null) return;
    pendingEdit = null;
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
  GlobalKey boundaryKey,
) async {
  final boundary =
      boundaryKey.currentContext!.findRenderObject()! as RenderRepaintBoundary;
  return (await tester.runAsync(() async {
    final image = await boundary.toImage();
    try {
      final pixels = (await image.toByteData(
        format: ui.ImageByteFormat.rawRgba,
      ))!;
      int dark = 0, native = 0;
      for (var y = 21; y < 42; y++) {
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
  testWidgets(
    'local typing paints before Native accepts and a small fresh text strip replaces it',
    (tester) async {
      final transport = _DelayedTypingTransport();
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
        expect(previewInk.$1, greaterThan(20));
        expect(previewInk.$2, 0);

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
      } finally {
        transport.acceptTyping();
        await tester.pumpWidget(const SizedBox.shrink());
        await tester.pump(const Duration(milliseconds: 50));
        await tester.runAsync(document.dispose);
        controller.dispose();
      }
    },
  );
}
