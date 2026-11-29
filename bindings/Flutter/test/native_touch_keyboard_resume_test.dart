import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_native_reference/rhwp_native_flutter.dart';

import 'native_caret_follow_test.dart'
    show SelectionCaretTransport, openDocument;
import 'native_document_view_test.dart' show pumpUntil;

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

void main() {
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
