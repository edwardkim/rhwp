import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_mobile/mobile_tablet_toolbar.dart';

Widget _toolbarHost({
  required double width,
  required ValueChanged<MobileToolbarAction> onAction,
  bool enabled = true,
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
            disabledActions: disabledActions,
            selectedActions: selectedActions,
            zoomPercent: 125,
          ),
        ),
        if (editorFocus != null) TextField(focusNode: editorFocus),
      ],
    ),
  ),
);

void main() {
  testWidgets('command groups wrap at 720dp and share a wide tablet row', (
    tester,
  ) async {
    tester.view.devicePixelRatio = 1;
    tester.view.physicalSize = const Size(1100, 800);
    addTearDown(tester.view.resetDevicePixelRatio);
    addTearDown(tester.view.resetPhysicalSize);
    final open = find.byKey(MobileToolbarAction.open.key);
    final bold = find.byKey(MobileToolbarAction.bold.key);
    final zoom = find.byKey(MobileToolbarAction.zoomIn.key);

    await tester.pumpWidget(_toolbarHost(width: 720, onAction: (_) {}));
    expect(tester.getCenter(bold).dy, greaterThan(tester.getCenter(open).dy));
    expect(tester.getCenter(zoom).dy, tester.getCenter(bold).dy);
    expect(find.text('125%'), findsOneWidget);
    for (final action in MobileToolbarAction.values) {
      expect(find.byTooltip(action.label), findsOneWidget);
    }
    expect(tester.takeException(), isNull);

    await tester.pumpWidget(_toolbarHost(width: 1060, onAction: (_) {}));
    expect(tester.getCenter(bold).dy, tester.getCenter(open).dy);
    expect(tester.getCenter(bold).dx, greaterThan(tester.getCenter(open).dx));
    expect(tester.takeException(), isNull);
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
    expect(tester.widget<IconButton>(find.byKey(bold.key)).isSelected, isTrue);
    expect(tester.widget<IconButton>(find.byKey(undo.key)).onPressed, isNull);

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
