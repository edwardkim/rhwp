import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_mobile/mobile_tablet_toolbar.dart';

Widget _toolbarHost({
  required double width,
  required ValueChanged<MobileToolbarAction> onAction,
  bool enabled = true,
  Map<String, Object?>? capabilities,
  Set<MobileToolbarAction> disabledActions = const {},
  Set<MobileToolbarAction> selectedActions = const {},
  FocusNode? editorFocus,
}) => MaterialApp(
  home: Scaffold(
    body: Column(
      children: [
        SizedBox(
          width: width,
          child: MobileTabletToolbar(
            onAction: onAction,
            enabled: enabled,
            capabilities: capabilities,
            disabledActions: disabledActions,
            selectedActions: selectedActions,
            pageIndicator: const Text('2 / 39'),
          ),
        ),
        if (editorFocus != null) TextField(focusNode: editorFocus),
      ],
    ),
  ),
);

void main() {
  testWidgets('tablet commands stay on one row and overflow remains usable', (
    tester,
  ) async {
    tester.view.devicePixelRatio = 1;
    tester.view.physicalSize = const Size(1100, 800);
    addTearDown(tester.view.resetDevicePixelRatio);
    addTearDown(tester.view.resetPhysicalSize);
    final toolbar = find.byType(MobileTabletToolbar);
    final open = find.byKey(MobileToolbarAction.open.key);
    final findCommand = find.byKey(MobileToolbarAction.find.key);
    final saveAs = find.byKey(MobileToolbarAction.saveAs.key);
    final more = find.byTooltip('도구 더 보기');
    final actions = <MobileToolbarAction>[];

    await tester.pumpWidget(_toolbarHost(width: 600, onAction: actions.add));
    expect(tester.getSize(toolbar).height, 48);
    expect(tester.getSize(open), const Size(44, 44));
    expect(tester.getCenter(findCommand).dy, tester.getCenter(open).dy);
    expect(find.text('2 / 39'), findsOneWidget);
    expect(saveAs, findsNothing);
    await tester.tap(more);
    await tester.pumpAndSettle();
    await tester.tap(saveAs);
    await tester.pumpAndSettle();
    expect(actions, [MobileToolbarAction.saveAs]);

    await tester.tap(find.text('서식'));
    await tester.pump();
    await tester.tap(find.byKey(MobileToolbarAction.fontName.key));
    await tester.pump();
    expect(actions.last, MobileToolbarAction.fontName);
    expect(tester.getSize(toolbar).height, 48);

    await tester.tap(find.text('삽입'));
    await tester.pump();
    await tester.tap(find.byKey(MobileToolbarAction.equation.key));
    await tester.pump();
    expect(actions.last, MobileToolbarAction.equation);

    await tester.tap(find.text('보기'));
    await tester.pump();
    await tester.tap(find.byKey(MobileToolbarAction.nextPage.key));
    await tester.pump();
    expect(actions.last, MobileToolbarAction.nextPage);
    expect(tester.takeException(), isNull);

    await tester.pumpWidget(_toolbarHost(width: 1060, onAction: actions.add));
    await tester.tap(find.text('편집'));
    await tester.pump();
    expect(tester.getSize(toolbar).height, 48);
    expect(tester.getCenter(saveAs).dy, tester.getCenter(open).dy);
    expect(more, findsNothing);
    expect(tester.takeException(), isNull);
  });

  testWidgets('unsupported commands and empty groups are hidden', (
    tester,
  ) async {
    await tester.pumpWidget(
      _toolbarHost(
        width: 600,
        onAction: (_) {},
        capabilities: const {'createTable': true},
      ),
    );
    expect(find.text('서식'), findsNothing);
    expect(find.byTooltip('찾기 및 바꾸기'), findsNothing);
    await tester.tap(find.text('삽입'));
    await tester.pump();
    expect(find.byTooltip('표 삽입'), findsOneWidget);
    expect(find.byTooltip('수식 삽입'), findsNothing);
    expect(find.byTooltip('도구 더 보기'), findsNothing);

    await tester.pumpWidget(
      _toolbarHost(width: 600, onAction: (_) {}, capabilities: const {}),
    );
    expect(find.text('삽입'), findsNothing);
    expect(find.byTooltip('문서 열기'), findsOneWidget);
  });

  testWidgets('toolbar obeys command availability and keeps editor focus', (
    tester,
  ) async {
    final editor = FocusNode();
    addTearDown(editor.dispose);
    final actions = <MobileToolbarAction>[];
    const bold = MobileToolbarAction.bold;
    const undo = MobileToolbarAction.undo;
    await tester.pumpWidget(
      _toolbarHost(
        width: 720,
        onAction: actions.add,
        disabledActions: const {undo},
        selectedActions: const {bold},
        editorFocus: editor,
      ),
    );
    editor.requestFocus();
    await tester.pump();
    expect(editor.hasFocus, isTrue);
    expect(tester.widget<IconButton>(find.byKey(undo.key)).onPressed, isNull);
    await tester.tap(find.text('서식'), kind: PointerDeviceKind.mouse);
    await tester.pump();
    expect(tester.widget<IconButton>(find.byKey(bold.key)).isSelected, isTrue);
    await tester.tap(find.byKey(bold.key), kind: PointerDeviceKind.mouse);
    await tester.pump();
    expect(actions, [bold]);
    expect(editor.hasFocus, isTrue);

    await tester.pumpWidget(
      _toolbarHost(width: 720, onAction: actions.add, enabled: false),
    );
    expect(tester.widget<IconButton>(find.byKey(bold.key)).onPressed, isNull);
    expect(actions, [bold]);
  });
}
