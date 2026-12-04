import 'dart:ui' show SemanticsAction;

import 'package:flutter/material.dart';
import 'package:flutter/semantics.dart' show CustomSemanticsAction;
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_native_reference/rhwp_native_flutter.dart';
import 'package:rhwp_native_reference/src/native_semantic_text.dart';

import 'native_document_view_test.dart' show pumpUntil;

void main() {
  Map<String, Object?> point(int paragraph, int offset, {int? cell}) => {
    'section': 0,
    'paragraph': cell == null ? paragraph : 9,
    'cellPath': [
      if (cell != null) {'control': 2, 'cell': cell, 'paragraph': paragraph},
    ],
    'scalarOffset': offset,
  };
  Map<String, Object?> node(int paragraph, String text, {int? cell}) => {
    'start': point(paragraph, 0, cell: cell),
    'end': point(paragraph, text.runes.length, cell: cell),
    'text': text,
    'textComplete': true,
  };

  test('reverse ranges in one table cell preserve exact native paragraph addresses', () {
    final anchor = point(1, 2, cell: 1), focus = point(0, 1, cell: 1);
    final nodes = [
      node(0, '무관', cell: 0),
      node(0, 'a😀', cell: 1),
      node(1, '끝!', cell: 1),
    ];
    final text = NativeSemanticText.fromSelection(nodes, anchor, focus)!;
    expect(text.value.text, 'a😀\n끝!');
    expect(
      text.value.selection,
      const TextSelection(baseOffset: 6, extentOffset: 1),
    );
    expect(text.positionAt(6), anchor);
    expect(text.positionAt(1), focus);
    expect(text.positionAt(3), point(0, 2, cell: 1));
    expect(text.positionAt(4), point(1, 0, cell: 1));
    expect(() => text.positionAt(2), throwsFormatException);
    expect(
      NativeSemanticText.fromSelection(nodes, anchor, point(0, 1, cell: 0)),
      isNull,
    );
    expect(
      NativeSemanticText.fromSelection(nodes.sublist(2), anchor, focus),
      isNull,
    );
  });

  const owner = String.fromEnvironment('RHWP_OWNER_LIBRARY');
  const library = String.fromEnvironment('RHWP_NATIVE_LIBRARY');
  testWidgets(
    'platform selection and copy span Native paragraphs, then extend by grapheme',
    (tester) async {
      final handle = tester.ensureSemantics();
      final document = (await tester.runAsync(() async {
        final transport = await NativeOwnerTransport.connect(
          dispatcherLibrary: owner,
          nativeLibrary: library,
        );
        return NativeDocument.connect(transport);
      }))!;
      Future<void> finish(Future<void> operation) async {
        var done = false;
        final tracked = operation.whenComplete(() {
          done = true;
        });
        await pumpUntil(tester, () => done);
        await tracked;
        await tester.pump();
      }

      NativeEditorController? controller;
      String? copied;
      try {
        await finish(document.newDocument());
        await tester.pumpWidget(
          MaterialApp(
            home: NativeEditorView(
              document: document,
              onControllerChanged: (value) => controller = value,
              viewportBuilder: (_, _, _, _, _) => const SizedBox.expand(),
              writeClipboard: (plain, html) async {
                copied = plain;
              },
            ),
          ),
        );
        await pumpUntil(tester, () => controller?.ready == true);
        final editor = controller!;
        const content = '예전 단락\n한👩‍💻글 끝';
        await finish(
          editor.setEditingValue(
            const TextEditingValue(
              text: content,
              selection: TextSelection.collapsed(offset: content.length),
            ),
          ),
        );
        final anchor = point(1, 4), focus = point(0, 3);
        await finish(
          document
              .request('setSelection', {
                'selection': {'anchor': anchor, 'focus': focus},
              })
              .then<void>((_) {}),
        );
        await finish(editor.refresh());
        expect(editor.ready, isFalse);
        expect(editor.value, TextEditingValue.empty);
        final range = find.bySemanticsLabel('선택한 텍스트'),
            field = find.bySemanticsLabel('현재 문단 입력');
        final span = tester.getSemantics(range).getSemanticsData();
        expect(span.value, content);
        expect(
          span.textSelection,
          TextSelection(baseOffset: content.indexOf('글'), extentOffset: 3),
        );
        Future<void> act(
          Finder finder,
          SemanticsAction action, [
          Object? args,
        ]) async {
          final node = tester.getSemantics(finder);
          expect(node.getSemanticsData().hasAction(action), isTrue);
          node.owner!.performAction(node.id, action, args);
          await pumpUntil(tester, () => editor.pending == 0);
          await tester.pump();
        }

        await act(range, SemanticsAction.copy);
        expect(copied, '단락\n한👩‍💻');
        final start = content.indexOf('👩');
        await act(range, SemanticsAction.setSelection, {
          'base': start,
          'extent': start,
        });
        expect(
          tester.getSemantics(field).getSemanticsData().value,
          '한👩‍💻글 끝',
        );
        await act(field, SemanticsAction.moveCursorForwardByCharacter, true);
        expect(document.info!.selection, {
          'anchor': point(1, 1),
          'focus': point(1, 4),
        });
        await act(field, SemanticsAction.copy);
        expect(copied, '👩‍💻');
        final sentence = tester
            .getSemantics(field)
            .getSemanticsData()
            .customSemanticsActionIds!
            .singleWhere(
              (id) => CustomSemanticsAction.getAction(id)?.label == '문장 선택',
            );
        await act(field, SemanticsAction.customAction, sentence);
        await act(field, SemanticsAction.copy);
        expect(copied, '한👩‍💻글 끝');
        expect(editor.error, isNull);
      } finally {
        await tester.pumpWidget(const SizedBox.shrink());
        await tester.pump();
        await tester.runAsync(document.dispose);

        handle.dispose();
      }
    },
    skip: owner.isEmpty || library.isEmpty,
  );
}
