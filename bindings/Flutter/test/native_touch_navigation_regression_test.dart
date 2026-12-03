import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_native_reference/rhwp_native_flutter.dart';

import 'native_caret_follow_test.dart'
    show SelectionCaretTransport, openDocument;
import 'native_document_view_test.dart' show pumpUntil;

class _DelayedNavigationTransport extends SelectionCaretTransport {
  _DelayedNavigationTransport() {
    pages = 6;
  }

  bool holdNextCaret = false;
  int? holdPage;
  double? caretY;
  Map<String, Object?>? _caretReply;
  Map<String, Object?>? _sizeReply;
  bool get caretHeld => _caretReply != null;
  bool get sizeHeld => _sizeReply != null;
  int get hitTests =>
      editorRequests.where((request) => request['op'] == 'hitTest').length;

  @override
  Future<Map<String, Object?>> hostRequest(
    Map<String, Object?> request, {
    Uint8List? data,
  }) async {
    final command = request['command'] as Map?;
    final operation = command?['op'];
    final reply = await super.hostRequest(request, data: data);
    if (operation == 'caretRect' && caretY != null) {
      final completion = completions.firstWhere(
        (item) => item['requestId'] == reply['requestId'],
      );
      completion['caret'] = {...completion['caret']! as Map, 'y': caretY};
    }
    if (operation == 'caretRect' && holdNextCaret) {
      holdNextCaret = false;
      _caretReply = _takeCompletion(reply);
    }
    if (operation == 'pageSize' && command?['page'] == holdPage) {
      holdPage = null;
      _sizeReply = _takeCompletion(reply)
        ..['size'] = {'width': 300.0, 'height': 580.0};
    }
    return reply;
  }

  Map<String, Object?> _takeCompletion(Map<String, Object?> reply) {
    final completion = completions.firstWhere(
      (item) => item['requestId'] == reply['requestId'],
    );
    completions.remove(completion);
    return completion;
  }

  void releaseCaret() {
    if (_caretReply case final reply?) completions.add(reply);
    _caretReply = null;
  }

  void releaseSize() {
    if (_sizeReply case final reply?) completions.add(reply);
    _sizeReply = null;
  }
}

class _TouchViewport {
  _TouchViewport(this.document, this.transport);

  static const size = Size(300, 160);
  final NativeDocument document;
  final _DelayedNavigationTransport transport;
  final controller = NativePagedViewportController();
  final height = ValueNotifier<double>(size.height);
  NativeEditorController? editor;
  NativeDocumentViewport? layout;

  static Future<void> run(
    WidgetTester tester,
    _DelayedNavigationTransport transport,
    Future<void> Function(_TouchViewport) exercise, {
    bool editable = true,
  }) async {
    final viewport = _TouchViewport(
      await openDocument(tester, transport),
      transport,
    );
    try {
      await tester.pumpWidget(
        MaterialApp(
          home: MediaQuery(
            data: const MediaQueryData(devicePixelRatio: 1),
            child: Center(
              child: ValueListenableBuilder<double>(
                valueListenable: viewport.height,
                builder: (_, height, child) =>
                    SizedBox(width: size.width, height: height, child: child),
                child: NativePagedDocumentView(
                  document: viewport.document,
                  controller: viewport.controller,
                  editable: editable,
                  touchNavigation: true,
                  onControllerChanged: (value) => viewport.editor = value,
                  onViewportReady: (value) => viewport.layout = value,
                ),
              ),
            ),
          ),
        ),
      );
      await pumpUntil(
        tester,
        () =>
            (!editable || viewport.editor?.ready == true) &&
            viewport.layout?.hasExactPageSize(0) == true,
      );
      await exercise(viewport);
    } finally {
      transport.releaseCaret();
      transport.releaseSize();
      await tester.pumpWidget(const SizedBox.shrink());
      await tester.pump(const Duration(milliseconds: 50));
      await tester.runAsync(viewport.document.dispose);
      viewport.controller.dispose();
      viewport.height.dispose();
    }
  }

  Future<void> focusEditor(
    WidgetTester tester, {
    Offset point = const Offset(45, 40),
  }) async {
    final before = transport.hitTests;
    final topLeft = tester.getTopLeft(find.byType(NativeEditorView));
    await tester.tapAt(topLeft + point);
    await pumpUntil(
      tester,
      () => transport.hitTests > before && editor!.pending == 0,
    );
    await tester.pump();
  }
}

Future<void> _extendDown(WidgetTester tester) async {
  await tester.sendKeyDownEvent(LogicalKeyboardKey.shiftLeft);
  await tester.sendKeyEvent(LogicalKeyboardKey.arrowDown);
  await tester.sendKeyUpEvent(LogicalKeyboardKey.shiftLeft);
}

Future<void> _browseWithTouch(WidgetTester tester) async {
  final page = tester.getRect(find.byType(NativePagedDocumentView));
  for (var gesture = 0; gesture < 2; gesture++) {
    final finger = await tester.startGesture(
      Offset(page.center.dx, page.bottom - 20),
    );
    for (var step = 0; step < 5; step++) {
      await finger.moveBy(const Offset(0, -55));
      await tester.pump(const Duration(milliseconds: 35));
    }
    await tester.pump(const Duration(milliseconds: 180));
    await finger.up();
    await tester.pump(const Duration(milliseconds: 180));
  }
}

void main() {
  testWidgets(
    'a delayed keyboard caret does not override later touch browsing',
    (tester) async {
      final transport = _DelayedNavigationTransport();
      await _TouchViewport.run(tester, transport, (viewport) async {
        await viewport.focusEditor(tester);
        expect(viewport.controller.scrollOffset, 0);

        transport.holdNextCaret = true;
        await _extendDown(tester);
        await pumpUntil(tester, () => transport.caretHeld);
        await _browseWithTouch(tester);
        final readingOffset = viewport.controller.scrollOffset;
        final oldCaretBottom =
            viewport.layout!.pageTop(1) + 172 * viewport.layout!.scale;
        expect(readingOffset, greaterThan(oldCaretBottom));

        transport.releaseCaret();
        await pumpUntil(tester, () => viewport.editor!.pending == 0);
        await tester.pump(const Duration(milliseconds: 100));
        expect(viewport.editor!.caret, containsPair('page', 1));
        expect(viewport.controller.scrollOffset, closeTo(readingOffset, .01));
      });
    },
  );

  testWidgets('an unchanged IME value does not follow a later caret refresh', (
    tester,
  ) async {
    final transport = _DelayedNavigationTransport();
    await _TouchViewport.run(tester, transport, (viewport) async {
      await viewport.focusEditor(tester);
      final editor = viewport.editor!;
      expect(tester.testTextInput.isVisible, isTrue);
      viewport.controller.scrollTo(90);
      await tester.pump(const Duration(milliseconds: 200));
      await pumpUntil(tester, () => viewport.document.isIdle);
      final readingOffset = viewport.controller.scrollOffset;
      expect(readingOffset, 90);
      final caret = viewport.layout!.geometryFor(0).caret(editor.caret!);
      expect(caret.bottom, lessThan(0));

      final requests = transport.editorRequests.length;
      tester.testTextInput.updateEditingValue(editor.value);
      await tester.pump();
      expect(editor.pending, 0);
      expect(transport.editorRequests, hasLength(requests));

      final refresh = editor.refresh();
      await pumpUntil(tester, () => editor.pending == 0);
      await refresh;
      await tester.pump();
      expect(viewport.controller.scrollOffset, readingOffset);
    });
  });

  testWidgets(
    'a recent keyboard selection still reveals its offscreen caret on touch view',
    (tester) async {
      final transport = _DelayedNavigationTransport();
      await _TouchViewport.run(tester, transport, (viewport) async {
        await viewport.focusEditor(tester);

        await _extendDown(tester);
        await pumpUntil(tester, () => viewport.editor!.pending == 0);
        expect(viewport.editor!.caret, containsPair('page', 1));
        await pumpUntil(
          tester,
          () =>
              viewport.controller.scrollOffset > 0 &&
              viewport.layout!.visiblePages.containsKey(1),
        );
        final caret = viewport.layout!
            .geometryFor(1)
            .caret(viewport.editor!.caret!);
        expect(caret.top, greaterThanOrEqualTo(-.01));
        expect(
          caret.bottom,
          lessThanOrEqualTo(_TouchViewport.size.height + .01),
        );
      });
    },
  );

  testWidgets(
    'late preceding-page dimensions preserve the visible document anchor',
    (tester) async {
      final transport = _DelayedNavigationTransport()..holdPage = 1;
      await _TouchViewport.run(tester, transport, (viewport) async {
        await pumpUntil(tester, () => transport.sizeHeld);
        final before = viewport.layout!;
        const page = 3;
        final requested = before.pageTop(page) + 22;
        final anchor = before.anchorAt(requested);
        expect(anchor.page, page);
        viewport.controller.scrollTo(requested);
        await tester.pump();
        expect(viewport.controller.scrollOffset, closeTo(requested, .01));

        transport.releaseSize();
        await pumpUntil(tester, () => viewport.layout!.hasExactPageSize(1));
        final after = viewport.layout!;
        expect(after.pageTop(page), greaterThan(before.pageTop(page)));
        expect(after.anchor.page, page);
        expect(
          viewport.controller.scrollOffset,
          closeTo(after.offsetForAnchor(anchor), .01),
        );
      }, editable: false);
    },
  );

  testWidgets(
    'a shrinking keyboard viewport reveals the tapped caret until the user scrolls',
    (tester) async {
      final transport = _DelayedNavigationTransport()..caretY = 136;
      await _TouchViewport.run(tester, transport, (viewport) async {
        await viewport.focusEditor(tester, point: const Offset(40, 140));
        expect(viewport.controller.scrollOffset, 0);

        viewport.height.value = 96;
        await tester.pump();
        final keyboardViewport = viewport.layout!;
        expect(keyboardViewport.viewport.height, 96);
        final caret = keyboardViewport
            .geometryFor(0)
            .caret(viewport.editor!.caret!);
        expect(caret.bottom, lessThanOrEqualTo(84.01));
        expect(viewport.controller.scrollOffset, greaterThan(0));

        viewport.height.value = _TouchViewport.size.height;
        await tester.pump();
        viewport.controller.scrollTo(10);
        await tester.pump();
        viewport.height.value = 96;
        await tester.pump();
        expect(viewport.controller.scrollOffset, 10);
      });
    },
  );

  testWidgets('press during a fling brakes without placing a text caret', (
    tester,
  ) async {
    final transport = _DelayedNavigationTransport();
    await _TouchViewport.run(tester, transport, (viewport) async {
      final page = tester.getRect(find.byType(NativeEditorView));
      await tester.flingFrom(page.center, const Offset(0, -45), 500);
      await tester.pump(const Duration(milliseconds: 16));
      final movingOffset = viewport.controller.scrollOffset;
      await tester.pump(const Duration(milliseconds: 24));
      expect(viewport.controller.scrollOffset, greaterThan(movingOffset));

      final editorWidget = tester.widget<NativeEditorView>(
        find.byType(NativeEditorView),
      );
      final visible = editorWidget.pageViewports!.values.first.pageBounds
          .intersect(Offset.zero & _TouchViewport.size);
      expect(visible.isEmpty, isFalse);
      final point = page.topLeft + visible.center;
      final before = transport.hitTests;
      final offset = viewport.controller.scrollOffset;
      final finger = await tester.startGesture(point);
      await tester.pump(const Duration(milliseconds: 48));
      expect(viewport.controller.scrollOffset, closeTo(offset, .01));
      await finger.up();
      for (var frame = 0; frame < 5; frame++) {
        await tester.pump(const Duration(milliseconds: 16));
      }
      expect(transport.hitTests, before);
      expect(viewport.controller.scrollOffset, closeTo(offset, .01));

      await tester.tapAt(point);
      await pumpUntil(tester, () => transport.hitTests == before + 1);
    });
  });
}
