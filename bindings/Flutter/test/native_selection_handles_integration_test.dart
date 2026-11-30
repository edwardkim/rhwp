import 'dart:ui' show SemanticsAction;

import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_native_reference/rhwp_native_flutter.dart';

import 'native_document_view_test.dart' show pumpUntil;

const _owner = String.fromEnvironment('RHWP_OWNER_LIBRARY');
const _native = String.fromEnvironment('RHWP_NATIVE_LIBRARY');
const _text = '앞 한글 문서를 검증합니다 뒤';
const _pasteText = '새말';

class _TouchEditor {
  _TouchEditor(this.tester, this.document);

  final WidgetTester tester;
  final NativeDocument document;
  final navigation = NativePagedViewportController();
  final copied = <String>[];
  NativeDocumentViewport? layout;
  NativeEditorController? controller;

  (int, int) get range {
    final selection = document.info!.selection!;
    return (
      (selection['anchor'] as Map)['scalarOffset'] as int,
      (selection['focus'] as Map)['scalarOffset'] as int,
    );
  }

  Future<void> finish(Future<void> operation) async {
    var done = false;
    final tracked = operation.whenComplete(() {
      done = true;
    });
    await pumpUntil(tester, () => done);
    await tracked;
  }

  Future<Offset> location(int scalar) async {
    Map<String, Object?>? result;
    await finish(
      document
          .request('caretRect', {
            'position': {
              'section': 0,
              'paragraph': 0,
              'scalarOffset': scalar,
              'cellPath': <Object?>[],
            },
          })
          .then<void>((reply) => result = reply),
    );
    final origin = tester.getTopLeft(find.byType(NativeEditorView));
    return origin +
        layout!.geometryFor(0).caret(result!['caret'] as Map).centerLeft;
  }

  Future<void> selectWord(int start, int end) async {
    final point = Offset.lerp(
      await location(start),
      await location(start + 1),
      .6,
    )!;
    final finger = await tester.startGesture(point);
    try {
      await tester.pump(kLongPressTimeout);
      await pumpUntil(
        tester,
        () => range == (start, end) && controller!.pending == 0,
      );
    } finally {
      await finger.up();
      await tester.pump();
    }
  }
}

Future<void> _withTouchEditor(
  WidgetTester tester,
  Future<void> Function(_TouchEditor) exercise,
) async {
  final document = (await tester.runAsync(() async {
    final transport = await NativeOwnerTransport.connect(
      dispatcherLibrary: _owner,
      nativeLibrary: _native,
    );
    return NativeDocument.connect(transport);
  }))!;
  final view = _TouchEditor(tester, document);
  try {
    await view.finish(document.newDocument());
    await tester.pumpWidget(
      MaterialApp(
        theme: ThemeData(platform: TargetPlatform.android),
        home: Center(
          child: SizedBox(
            width: 720,
            height: 360,
            child: NativePagedDocumentView(
              document: document,
              touchNavigation: true,
              controller: view.navigation,
              onViewportReady: (geometry) => view.layout = geometry,
              onControllerChanged: (editor) => view.controller = editor,
              readClipboard: () async => (plain: _pasteText, html: null),
              writeClipboard: (text, _) async => view.copied.add(text),
            ),
          ),
        ),
      ),
    );
    await pumpUntil(
      tester,
      () => view.controller?.ready == true && view.layout != null,
    );
    await view.finish(
      view.controller!.setEditingValue(
        const TextEditingValue(
          text: _text,
          selection: TextSelection.collapsed(offset: _text.length),
        ),
      ),
    );
    await exercise(view);
  } finally {
    await tester.pumpWidget(const SizedBox.shrink());
    await tester.pump();
    await view.finish(document.dispose());
    view.navigation.dispose();
  }
}

void main() {
  testWidgets(
    'a released native selection can be extended with a handle and copied',
    (tester) async {
      final semantics = tester.ensureSemantics();
      try {
        await _withTouchEditor(tester, (view) async {
          await view.selectWord(2, 4);
          final end = find.byKey(const ValueKey('nativeSelectionEndHandle'));
          await pumpUntil(tester, () => end.evaluate().isNotEmpty);
          final field = find.bySemanticsLabel('현재 문단 입력');
          expect(
            tester.getSemantics(field).getSemanticsData().textSelection,
            const TextSelection(baseOffset: 2, extentOffset: 4),
          );

          final initialEnd = await view.location(4);
          final nextEnd = await view.location(12);
          final offsetBeforeDrag = view.navigation.scrollOffset;
          await tester.drag(end, nextEnd - initialEnd);
          await pumpUntil(
            tester,
            () => view.controller!.pending == 0 && view.range == (2, 12),
          );
          await tester.pump();
          expect(view.navigation.scrollOffset, offsetBeforeDrag);
          final node = tester.getSemantics(field);
          expect(
            node.getSemanticsData().textSelection,
            const TextSelection(baseOffset: 2, extentOffset: 12),
          );
          node.owner!.performAction(node.id, SemanticsAction.copy);
          await pumpUntil(
            tester,
            () => view.copied.isNotEmpty && view.controller!.pending == 0,
          );
          expect(view.copied.single, _text.substring(2, 12));
        });
      } finally {
        semantics.dispose();
      }
    },
    timeout: const Timeout(Duration(seconds: 60)),
    skip: _owner.isEmpty || _native.isEmpty,
  );

  testWidgets(
    'a mouse drag on the touch viewport selects without opening the keyboard',
    (tester) async {
      await _withTouchEditor(tester, (view) async {
        final start = await view.location(2);
        final end = await view.location(10);
        final mouse = await tester.startGesture(
          start,
          kind: PointerDeviceKind.mouse,
        );
        await pumpUntil(tester, () => view.range == (2, 2));
        final offset = view.navigation.scrollOffset;
        await mouse.moveTo(end);
        await pumpUntil(
          tester,
          () => view.range == (2, 10) && view.controller!.pending == 0,
        );
        await mouse.up();
        await pumpUntil(tester, () => view.controller!.pending == 0);
        await tester.pump();
        expect(view.range, (2, 10));
        expect(view.navigation.scrollOffset, offset);
        expect(tester.testTextInput.hasAnyClients, isTrue);
        expect(tester.testTextInput.isVisible, isFalse);

        await tester.sendEventToBinding(
          PointerScrollEvent(
            kind: PointerDeviceKind.mouse,
            position: end,
            scrollDelta: const Offset(0, 30),
          ),
        );
        await tester.pump();
        expect(view.navigation.scrollOffset, greaterThan(offset));
        expect(view.range, (2, 10));

        await tester.tapAt(await view.location(8));
        await pumpUntil(tester, () => tester.testTextInput.isVisible);
        expect(view.range, (8, 8));
      });
    },
    timeout: const Timeout(Duration(seconds: 60)),
    skip: _owner.isEmpty || _native.isEmpty,
  );

  testWidgets(
    'mouse selection after a multi-paragraph selection attaches without showing the keyboard',
    (tester) async {
      await _withTouchEditor(tester, (view) async {
        await tester.tapAt(await view.location(2));
        await pumpUntil(tester, () => tester.testTextInput.isVisible);
        final editor = view.controller!;
        await view.finish(editor.command('selectAll'));
        const paragraphs = 'first paragraph\nsecond paragraph';
        await view.finish(
          editor.setEditingValue(
            const TextEditingValue(
              text: paragraphs,
              selection: TextSelection.collapsed(offset: paragraphs.length),
            ),
          ),
        );
        await view.finish(editor.command('selectAll'));
        await tester.pump();
        expect(editor.ready, isFalse);
        expect(tester.testTextInput.hasAnyClients, isFalse);
        expect(tester.testTextInput.isVisible, isFalse);
        final mouse = await tester.startGesture(
          await view.location(2),
          kind: PointerDeviceKind.mouse,
        );
        await pumpUntil(tester, () => editor.pending == 0 && editor.ready);
        await mouse.up();
        await pumpUntil(tester, () => editor.pending == 0);
        await tester.pump();
        expect(tester.testTextInput.hasAnyClients, isTrue);
        expect(tester.testTextInput.isVisible, isFalse);
      });
    },
    timeout: const Timeout(Duration(seconds: 60)),
    skip: _owner.isEmpty || _native.isEmpty,
  );

  testWidgets(
    'the touch toolbar edits the real native range and dismisses on a body tap',
    (tester) async {
      await _withTouchEditor(tester, (view) async {
        final copy = find.text('복사');
        final cut = find.text('잘라내기');
        final paste = find.text('붙여넣기');
        final selectAll = find.text('전체 선택');
        Future<void> showWord(int start, int end) async {
          await view.selectWord(start, end);
          await pumpUntil(tester, () => copy.evaluate().isNotEmpty);
          expect(copy, findsOneWidget);
          expect(cut, findsOneWidget);
          expect(paste, findsOneWidget);
          expect(selectAll, findsOneWidget);
        }

        Future<void> tapBodyOutsideSelection() async {
          await tester.tapAt(await view.location(12));
          await pumpUntil(
            tester,
            () =>
                !view.controller!.hasNativeSelection &&
                view.controller!.pending == 0,
          );
          await tester.pump(kDoubleTapTimeout);
          expect(copy, findsNothing);
        }

        await showWord(2, 4);
        await tapBodyOutsideSelection();

        final word = Offset.lerp(
          await view.location(2),
          await view.location(3),
          .6,
        )!;
        await tester.tapAt(word);
        await tester.pump(const Duration(milliseconds: 60));
        await pumpUntil(tester, () {
          final (anchor, focus) = view.range;
          return anchor == focus &&
              focus >= 2 &&
              focus <= 3 &&
              view.controller!.pending == 0;
        });
        await tester.tapAt(word);
        await pumpUntil(
          tester,
          () => view.range == (2, 4) && view.controller!.pending == 0,
        );
        await pumpUntil(tester, () => copy.evaluate().isNotEmpty);
        expect(copy, findsOneWidget);
        await tester.tap(copy);
        await pumpUntil(
          tester,
          () => view.copied.length == 1 && view.controller!.pending == 0,
        );
        expect(view.copied.single, '한글');
        expect(view.controller!.value.text, _text);

        await tapBodyOutsideSelection();
        await showWord(2, 4);
        await tester.tap(cut);
        final cutText = _text.replaceRange(2, 4, '');
        await pumpUntil(
          tester,
          () =>
              view.controller!.pending == 0 &&
              view.controller!.value.text == cutText,
        );
        expect(view.copied, ['한글', '한글']);

        await showWord(3, 6);
        await tester.tap(paste);
        final pastedText = cutText.replaceRange(3, 6, _pasteText);
        await pumpUntil(
          tester,
          () =>
              view.controller!.pending == 0 &&
              view.controller!.value.text == pastedText,
        );

        await showWord(3, 5);
        await tester.tap(selectAll);
        await pumpUntil(tester, () => view.range == (0, pastedText.length));
      });
    },
    timeout: const Timeout(Duration(seconds: 60)),
    skip: _owner.isEmpty || _native.isEmpty,
  );
}
