import 'dart:io';
import 'dart:typed_data';

import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_native_reference/rhwp_native_flutter.dart';

import 'native_caret_follow_test.dart'
    show SelectionCaretTransport, openDocument;
import 'native_document_view_test.dart' show pumpUntil;

const _owner = String.fromEnvironment('RHWP_OWNER_LIBRARY');
const _native = String.fromEnvironment('RHWP_NATIVE_LIBRARY');

int _keyboardCalls(WidgetTester tester, String method) =>
    tester.testTextInput.log.where((call) => call.method == method).length;

Future<void> _testKeyboardResume(
  WidgetTester tester, {
  required bool closeConnection,
}) async {
  final transport = SelectionCaretTransport();
  final document = await openDocument(tester, transport);
  final viewport = NativePagedViewportController();
  NativeEditorController? editor;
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
    final view = find.byType(NativeEditorView);
    await pumpUntil(tester, () => editor?.ready == true);
    final origin = tester.getTopLeft(view);
    await tester.tapAt(origin + const Offset(50, 65));
    await pumpUntil(
      tester,
      () => tester.testTextInput.isVisible && editor!.pending == 0,
    );
    final shows = _keyboardCalls(tester, 'TextInput.show');
    final clients = _keyboardCalls(tester, 'TextInput.setClient');

    tester.testTextInput.hide();
    if (closeConnection) tester.testTextInput.closeConnection();
    await tester.pump();
    await pumpUntil(tester, () => editor!.pending == 0);
    expect(tester.testTextInput.isVisible, isFalse);

    final initialOffset = viewport.scrollOffset;
    await tester.drag(view, const Offset(0, -45));
    await tester.pump(const Duration(milliseconds: 500));
    expect(viewport.scrollOffset, greaterThan(initialOffset));
    expect(tester.testTextInput.isVisible, isFalse);
    expect(_keyboardCalls(tester, 'TextInput.show'), shows);

    await tester.tapAt(origin + const Offset(80, 80));
    await pumpUntil(tester, () => editor!.pending == 0);
    expect(tester.testTextInput.isVisible, isTrue);
    expect(_keyboardCalls(tester, 'TextInput.show'), shows + 1);
    expect(
      _keyboardCalls(tester, 'TextInput.setClient'),
      clients + (closeConnection ? 1 : 0),
    );
  } finally {
    await tester.pumpWidget(const SizedBox.shrink());
    await tester.pump(const Duration(milliseconds: 50));
    await tester.runAsync(document.dispose);
    viewport.dispose();
  }
}

class _ObjectHitTransport extends SelectionCaretTransport {
  bool onObject = true;

  @override
  Future<Map<String, Object?>> hostRequest(
    Map<String, Object?> request, {
    Uint8List? data,
  }) async {
    final reply = await super.hostRequest(request, data: data);
    if (onObject && (request['command'] as Map?)?['op'] == 'hitTest') {
      final completion = completions.firstWhere(
        (item) => item['requestId'] == reply['requestId'],
      );
      completion.addAll({
        'ok': false,
        'code': 'unsupported',
        'error': 'object/text-box hits are not supported',
      });
    }
    return reply;
  }
}

void main() {
  testWidgets(
    'a Native text-box hit leaves no error and a body tap still opens the IME',
    (tester) async {
      final document = (await tester.runAsync(() async {
        final bytes = await File(
          '../../samples/issue8167/tac_textbox_inline.hwpx',
        ).readAsBytes();
        final transport = await NativeOwnerTransport.connect(
          dispatcherLibrary: _owner,
          nativeLibrary: _native,
        );
        final opened = await NativeDocument.connect(transport);
        await opened.openBytes(bytes);
        return opened;
      }))!;
      NativeEditorController? editor;
      var pagePoints = 0;
      try {
        const size = Size(500, 320);
        await tester.pumpWidget(
          MaterialApp(
            home: Center(
              child: SizedBox.fromSize(
                size: size,
                child: NativeEditorView(
                  document: document,
                  touchNavigation: true,
                  onControllerChanged: (value) => editor = value,
                  onPagePoint: (page, x, y) => pagePoints++,
                ),
              ),
            ),
          ),
        );
        await pumpUntil(
          tester,
          () => editor?.ready == true,
          nativeStartupTimeout: const Duration(seconds: 10),
        );
        final transform = NativePageViewport.fit(
          (await tester.runAsync(() => document.pageSize(0)))!,
          size,
        );
        final origin = tester.getTopLeft(find.byType(NativeEditorView));
        Offset point(double x, double y) =>
            origin + transform.origin + Offset(x, y) * transform.zoom;
        await tester.runAsync(
          () => expectLater(
            document.request('hitTest', {'page': 0, 'x': 144, 'y': 138}),
            throwsA(
              isA<NativeCallException>().having(
                (error) => error.code,
                'code',
                'unsupported',
              ),
            ),
          ),
        );
        final selection = document.info!.selection;
        await tester.tapAt(point(144, 138));
        await pumpUntil(tester, () => pagePoints == 1 && editor!.pending == 0);
        expect(editor!.error, isNull);
        expect(document.info!.selection, selection);
        expect(tester.testTextInput.isVisible, isFalse);

        await tester.tapAt(point(85, 220));
        await pumpUntil(
          tester,
          () => editor!.pending == 0 && tester.testTextInput.isVisible,
        );
        expect(editor!.error, isNull);
        expect((document.info!.selection!['focus'] as Map)['paragraph'], 1);
      } finally {
        await tester.pumpWidget(const SizedBox.shrink());
        await tester.pump(const Duration(milliseconds: 50));
        await tester.runAsync(document.dispose);
      }
    },
    skip: _owner.isEmpty || _native.isEmpty,
  );

  testWidgets('object hit preserves selection, cursor follow and keyboard', (
    tester,
  ) async {
    final transport = _ObjectHitTransport();
    final document = await openDocument(tester, transport);
    NativeEditorController? editor;
    var caretIntents = 0, pagePoints = 0;
    try {
      await tester.pumpWidget(
        MaterialApp(
          home: Center(
            child: SizedBox(
              width: 300,
              height: 180,
              child: NativeEditorView(
                document: document,
                touchNavigation: true,
                onControllerChanged: (value) => editor = value,
                onCaretIntent: () => caretIntents++,
                onPagePoint: (page, x, y) => pagePoints++,
              ),
            ),
          ),
        ),
      );
      await pumpUntil(tester, () => editor?.ready == true);
      final hit =
          tester.getTopLeft(find.byType(NativeEditorView)) +
          const Offset(70, 65);
      final selection = document.info!.selection;
      transport.editorRequests.clear();

      await tester.tapAt(hit);
      await pumpUntil(tester, () => editor!.pending == 0);
      expect(pagePoints, 1);
      expect(caretIntents, 0);
      expect(tester.testTextInput.isVisible, isFalse);
      expect(editor!.error, isNull);
      expect(document.info!.selection, selection);
      expect(transport.editorRequests.map((command) => command['op']), [
        'hitTest',
      ]);

      final mouse = await tester.startGesture(
        hit,
        kind: PointerDeviceKind.mouse,
      );
      await pumpUntil(tester, () => editor!.pending == 0);
      transport.onObject = false;
      await mouse.moveBy(const Offset(10, 15));
      await mouse.up();
      await pumpUntil(tester, () => editor!.pending == 0);
      expect(caretIntents, 0);
      expect(transport.editorRequests.map((command) => command['op']), [
        'hitTest',
        'hitTest',
      ]);

      await tester.pump(const Duration(milliseconds: 400));
      await tester.tapAt(hit);
      await pumpUntil(
        tester,
        () => editor!.pending == 0 && tester.testTextInput.isVisible,
      );
      expect(caretIntents, 1);
      expect(editor!.error, isNull);
    } finally {
      await tester.pumpWidget(const SizedBox.shrink());
      await tester.pump(const Duration(milliseconds: 50));
      await tester.runAsync(document.dispose);
    }
  });

  testWidgets('a tap shows the hidden keyboard on its attached connection', (
    tester,
  ) async {
    await _testKeyboardResume(tester, closeConnection: false);
  });

  testWidgets('a closed keyboard connection waits for a new editing tap', (
    tester,
  ) async {
    await _testKeyboardResume(tester, closeConnection: true);
  });
}
