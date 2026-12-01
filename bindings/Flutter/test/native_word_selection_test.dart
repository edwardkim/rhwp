import 'dart:async';
import 'dart:typed_data';
import 'dart:ui' show SemanticsAction;

import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_native_reference/rhwp_native_flutter.dart';

import 'native_caret_follow_test.dart'
    show SelectionCaretTransport, openDocument;
import 'native_document_view_test.dart' show pumpUntil;

class WordSelectionTransport extends SelectionCaretTransport {
  WordSelectionTransport() {
    capabilities['textUnitSelection'] = true;
  }

  static const text = '앞 한글 문서 뒤';
  int hitScalar = 3;
  bool includeHitCaret = false;
  int anchor = 0, focus = 0;
  int wordSelections = 0;
  Completer<void>? holdNextHit;
  int get hitTests =>
      editorRequests.where((command) => command['op'] == 'hitTest').length;

  Map<String, Object?> _position(int scalar) => {
    ...SelectionCaretTransport.point,
    'scalarOffset': scalar,
  };

  @override
  Map<String, Object?> get info => {
    ...super.info,
    'selection': {'anchor': _position(anchor), 'focus': _position(focus)},
  };

  @override
  Future<Map<String, Object?>> hostRequest(
    Map<String, Object?> request, {
    Uint8List? data,
  }) async {
    final command = request['command'] as Map?;
    final operation = command?['op'];
    final observedHit = hitScalar;
    if (operation == 'hitTest') {
      final gate = holdNextHit;
      holdNextHit = null;
      await gate?.future;
    }
    if (operation == 'setSelection') {
      final range = command!['selection'] as Map;
      anchor = (range['anchor'] as Map)['scalarOffset'] as int;
      focus = (range['focus'] as Map)['scalarOffset'] as int;
    } else if (operation == 'executeCommand') {
      final action = command!['command'] as Map;
      expectSync(action['command'], 'selectTextUnit');
      expectSync(action['unit'], 'word');
      expectSync(action['position'], _position(hitScalar));
      wordSelections++;
      anchor = 2;
      focus = 4;
    }
    final reply = await super.hostRequest(request, data: data);
    if (operation == 'hitTest' ||
        operation == 'imeEditContext' ||
        operation == 'caretRect' ||
        operation == 'selectionRects') {
      final completion = completions.firstWhere(
        (item) => item['requestId'] == reply['requestId'],
      );
      if (operation == 'hitTest') {
        completion['hit'] = {
          'position': _position(observedHit),
          if (includeHitCaret)
            'caret': {
              'page': 0,
              'x': 30 + 16 * observedHit,
              'y': 20,
              'height': 12,
            },
        };
      } else if (operation == 'caretRect') {
        final position = command!['position'] as Map;
        (completion['caret'] as Map)['x'] =
            30 + 16 * (position['scalarOffset'] as int);
      } else if (operation == 'imeEditContext') {
        final context = (completion['context'] as Map)['context'] as Map;
        context['text'] = text;
        context['cursorScalar'] = focus;
        context['anchorScalar'] = anchor;
        context['position'] = _position(focus);
      } else {
        completion['rects'] = [
          {
            'page': 0,
            'bounds': {'x': 30, 'y': 20, 'width': 20, 'height': 12},
          },
        ];
      }
    }
    return reply;
  }
}

typedef _Exercise = Future<void> Function(
  WordSelectionTransport transport,
  NativeEditorController editor,
  Offset point,
);

Future<void> _withEditor(WidgetTester tester, _Exercise exercise) async {
  final transport = WordSelectionTransport();
  final document = await openDocument(tester, transport);
  NativeEditorController? editor;
  try {
    await tester.pumpWidget(
      MaterialApp(
        home: Center(
          child: SizedBox(
            width: 300,
            height: 200,
            child: NativeEditorView(
              document: document,
              touchNavigation: true,
              onControllerChanged: (value) => editor = value,
            ),
          ),
        ),
      ),
    );
    await pumpUntil(tester, () => editor?.ready == true);
    final origin = tester.getTopLeft(find.byType(NativeEditorView));
    await exercise(transport, editor!, origin + const Offset(100, 60));
    expect(tester.takeException(), isNull);
  } finally {
    await tester.pumpWidget(const SizedBox.shrink());
    await tester.pump();
    await tester.runAsync(document.dispose);
  }
}

void main() {
  testWidgets(
    'selection handles adjust the same range after lifting the finger',
    (tester) async {
      final semantics = tester.ensureSemantics();
      try {
        await _withEditor(tester, (transport, editor, point) async {
          final start = find.byKey(
            const ValueKey('nativeSelectionStartHandle'),
          );
          final end = find.byKey(const ValueKey('nativeSelectionEndHandle'));
          final finger = await tester.startGesture(point);
          await tester.pump(kLongPressTimeout);
          await pumpUntil(tester, () => transport.wordSelections == 1);
          await finger.up();
          await pumpUntil(
            tester,
            () => start.evaluate().isNotEmpty && end.evaluate().isNotEmpty,
          );

          transport.hitScalar = 1;
          await tester.drag(start, const Offset(-35, 0));
          await pumpUntil(
            tester,
            () => transport.anchor == 1 && editor.pending == 0,
          );
          expect(transport.focus, 4);
          await pumpUntil(tester, () => end.evaluate().isNotEmpty);

          // One hit is in flight, several movements are offered, then the finger
          // is lifted. Only the final queued position should survive.
          final hitCount = transport.hitTests;
          final gate = transport.holdNextHit = Completer<void>();
          final drag = await tester.startGesture(tester.getCenter(end));
          transport.hitScalar = 5;
          await drag.moveBy(const Offset(27, 0));
          await pumpUntil(tester, () => transport.holdNextHit == null);
          transport.hitScalar = 6;
          await drag.moveBy(const Offset(14, 0));
          transport.hitScalar = 8;
          await drag.moveBy(const Offset(14, 0));
          await drag.up();
          gate.complete();
          await pumpUntil(
            tester,
            () => transport.focus == 8 && editor.pending == 0,
          );
          expect(transport.anchor, 1);
          expect(transport.hitTests - hitCount, 2);
          expect(transport.wordSelections, 1);
          await tester.pump();
          final field = tester.getSemantics(find.bySemanticsLabel('현재 문단 입력'));
          expect(
            field.getSemanticsData().textSelection,
            const TextSelection(baseOffset: 1, extentOffset: 8),
          );

          transport.hitScalar = 7;
          await tester.tapAt(point + const Offset(100, 96));
          await pumpUntil(
            tester,
            () => transport.anchor == 7 && transport.focus == 7,
          );
          await tester.pump();
          expect(start, findsNothing);
          expect(end, findsNothing);
        });
      } finally {
        semantics.dispose();
      }
    },
  );

  testWidgets('long-press Native range is the platform text selection', (
    tester,
  ) async {
    final semantics = tester.ensureSemantics();
    try {
      await _withEditor(tester, (transport, editor, point) async {
        final finger = await tester.startGesture(point);
        await tester.pump(kLongPressTimeout);
        await pumpUntil(
          tester,
          () => transport.wordSelections == 1 && editor.pending == 0,
        );
        await finger.up();
        await tester.pump();
        final field = find.bySemanticsLabel('현재 문단 입력');
        final node = tester.getSemantics(field);
        final data = node.getSemanticsData();
        expect(data.value, WordSelectionTransport.text);
        expect(
          data.textSelection,
          const TextSelection(baseOffset: 2, extentOffset: 4),
        );
        for (final action in [
          SemanticsAction.longPress,
          SemanticsAction.copy,
          SemanticsAction.cut,
          SemanticsAction.paste,
          SemanticsAction.setSelection,
          SemanticsAction.moveCursorForwardByCharacter,
          SemanticsAction.moveCursorBackwardByWord,
          SemanticsAction.moveCursorForwardByWord,
        ]) {
          expect(data.hasAction(action), isTrue, reason: action.toString());
        }
        Future<void> action(SemanticsAction action, [Object? args]) async {
          final current = tester.getSemantics(field);
          current.owner!.performAction(current.id, action, args);
          await pumpUntil(tester, () => editor.pending == 0);
          await tester.pump();
        }

        await action(SemanticsAction.moveCursorForwardByWord, true);
        expect([transport.anchor, transport.focus], [2, 5]);
        await action(SemanticsAction.moveCursorBackwardByCharacter, false);
        expect([transport.anchor, transport.focus], [4, 4]);
        await action(SemanticsAction.setSelection, {'base': 7, 'extent': 2});
        expect([transport.anchor, transport.focus], [7, 2]);
        expect(
          tester.getSemantics(field).getSemanticsData().textSelection,
          const TextSelection(baseOffset: 7, extentOffset: 2),
        );
        final active = tester.getSemantics(field);
        for (final extent in [4, 5, 6]) {
          active.owner!.performAction(active.id, SemanticsAction.setSelection, {
            'base': 2,
            'extent': extent,
          });
        }
        await pumpUntil(tester, () => editor.pending == 0);
        await tester.pump();
        expect([transport.anchor, transport.focus], [2, 6]);
        expect(editor.error, isNull);
        await action(SemanticsAction.setSelection, {'base': 3, 'extent': 3});
        expect([transport.anchor, transport.focus], [3, 3]);
        expect(
          editor.document.info!.selection!['focus'],
          transport._position(3),
        );
        expect(
          tester
              .getSemantics(field)
              .getSemanticsData()
              .hasAction(SemanticsAction.longPress),
          isTrue,
        );
        await action(SemanticsAction.longPress);
        expect(editor.error, isNull);
        expect(transport.wordSelections, 2);
        expect([transport.anchor, transport.focus], [2, 4]);
      });
    } finally {
      semantics.dispose();
    }
  });

  for (final kind in [PointerDeviceKind.touch, PointerDeviceKind.mouse]) {
    testWidgets('${kind.name} double tap selects the Native word', (
      tester,
    ) async {
      await _withEditor(tester, (transport, editor, point) async {
        await tester.tapAt(point, kind: kind);
        await tester.pump(const Duration(milliseconds: 60));
        expect(transport.hitTests, greaterThan(0));
        expect(transport.wordSelections, 0);
        await tester.tapAt(point, kind: kind);
        await pumpUntil(
          tester,
          () => transport.wordSelections == 1 && editor.pending == 0,
        );
        expect(editor.value.selection.baseOffset, 2);
        expect(editor.value.selection.extentOffset, 4);
        expect(editor.rectangles, hasLength(1));
      });
    });
  }

  testWidgets('holding then lifting a finger retains the word selection', (
    tester,
  ) async {
    await _withEditor(tester, (transport, editor, point) async {
      final finger = await tester.startGesture(point);
      await tester.pump(kLongPressTimeout);
      await pumpUntil(
        tester,
        () => transport.wordSelections == 1 && editor.pending == 0,
      );
      expect(editor.value.selection.baseOffset, 2);
      expect(editor.value.selection.extentOffset, 4);
      await finger.up();
      await tester.pump(const Duration(milliseconds: 160));
      expect(transport.hitTests, 1);
      expect(editor.value.selection.baseOffset, 2);
      expect(editor.value.selection.extentOffset, 4);
    });
  });

  testWidgets('long-press drag keeps the initial word in either direction', (
    tester,
  ) async {
    await _withEditor(tester, (transport, editor, point) async {
      final finger = await tester.startGesture(point);
      await tester.pump(kLongPressTimeout);
      await pumpUntil(
        tester,
        () => transport.wordSelections == 1 && editor.pending == 0,
      );
      transport.hitScalar = 0;
      await finger.moveBy(const Offset(-60, 0));
      await pumpUntil(
        tester,
        () => transport.focus == 0 && editor.pending == 0,
      );
      expect(editor.value.selection.baseOffset, 4);
      expect(editor.value.selection.extentOffset, 0);

      transport.hitScalar = 8;
      await finger.moveBy(const Offset(120, 0));
      await pumpUntil(
        tester,
        () => transport.focus == 8 && editor.pending == 0,
      );
      expect(editor.value.selection.baseOffset, 2);
      expect(editor.value.selection.extentOffset, 8);
      await finger.up();
    });
  });

  testWidgets('two quick taps at different points place a single caret', (
    tester,
  ) async {
    await _withEditor(tester, (transport, editor, point) async {
      await tester.tapAt(point);
      await tester.pump(const Duration(milliseconds: 60));
      transport.hitScalar = 7;
      await tester.tapAt(point + const Offset(45, 0));
      await pumpUntil(
        tester,
        () => transport.focus == 7 && editor.pending == 0,
      );
      expect(transport.wordSelections, 0);
      expect(editor.value.selection.isCollapsed, isTrue);
      expect(editor.value.selection.extentOffset, 7);
    });
  });

  testWidgets('mouse drag reuses the hit caret and skips an unchanged range', (
    tester,
  ) async {
    await _withEditor(tester, (transport, editor, point) async {
      final mouse = await tester.startGesture(
        point,
        kind: PointerDeviceKind.mouse,
      );
      await pumpUntil(
        tester,
        () => transport.focus == 3 && editor.pending == 0,
      );
      transport.includeHitCaret = true;
      final requests = transport.editorRequests;
      requests.clear();
      transport.hitScalar = 6;
      await mouse.moveBy(const Offset(40, 0));
      await pumpUntil(
        tester,
        () => transport.focus == 6 && editor.pending == 0,
      );
      expect(editor.caret?['x'], 126);
      expect(requests.map((r) => r['op']), isNot(contains('caretRect')));
      expect(requests.map((r) => r['op']), isNot(contains('accessibility')));
      expect(
        editor.value.selection,
        const TextSelection(baseOffset: 3, extentOffset: 6),
      );

      requests.clear();
      await mouse.moveBy(const Offset(1, 0));
      await pumpUntil(
        tester,
        () => transport.hitTests > 0 && editor.pending == 0,
      );
      expect(requests.map((r) => r['op']), ['hitTest']);
      await mouse.up();
      await tester.pump(const Duration(milliseconds: 150));
      await pumpUntil(
        tester,
        () => requests.any((r) => r['op'] == 'accessibility'),
      );
    });
  });

  testWidgets('mouse drag still extends the selection from pointer down', (
    tester,
  ) async {
    await _withEditor(tester, (transport, editor, point) async {
      final mouse = await tester.startGesture(
        point,
        kind: PointerDeviceKind.mouse,
      );
      await pumpUntil(
        tester,
        () => transport.focus == 3 && editor.pending == 0,
      );
      transport.hitScalar = 8;
      await mouse.moveBy(const Offset(60, 0));
      await pumpUntil(
        tester,
        () => transport.focus == 8 && editor.pending == 0,
      );
      await mouse.up();
      await pumpUntil(tester, () => editor.pending == 0);
      expect(transport.wordSelections, 0);
      expect(editor.value.selection.baseOffset, 3);
      expect(editor.value.selection.extentOffset, 8);
    });
  });
}
