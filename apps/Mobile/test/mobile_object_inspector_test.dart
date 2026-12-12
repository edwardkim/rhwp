import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_mobile/mobile_object_inspector.dart';

const _documentKey = ValueKey<String>('document');
const _documentButtonKey = ValueKey<String>('documentButton');
const _inspectorKey = ValueKey<String>('mobileObjectInspector');
const _valueKey = ValueKey<String>('propertyValue');
const _applyKey = ValueKey<String>('applyProperties');
const _continueKey = ValueKey<String>('openSubform');

Future<BuildContext> _mountInspector(
  WidgetTester tester,
  MobileObjectInspectorController inspector, {
  VoidCallback? onDocumentPress,
}) async {
  tester.view.devicePixelRatio = 1;
  tester.view.physicalSize = const Size(1000, 760);
  addTearDown(tester.view.resetDevicePixelRatio);
  addTearDown(tester.view.resetPhysicalSize);
  addTearDown(tester.view.resetViewInsets);
  addTearDown(inspector.dispose);
  await tester.pumpWidget(
    MaterialApp(
      theme: ThemeData(platform: TargetPlatform.android),
      home: Scaffold(
        body: MobileObjectInspectorViewport(
          inspector: inspector,
          viewport: (_) => ColoredBox(
            key: _documentKey,
            color: Colors.white,
            child: Align(
              alignment: Alignment.topLeft,
              child: TextButton(
                key: _documentButtonKey,
                onPressed: onDocumentPress,
                child: const Text('Document action'),
              ),
            ),
          ),
        ),
      ),
    ),
  );
  return tester.element(find.byType(MobileObjectInspectorViewport));
}

void main() {
  testWidgets('dock stays nonmodal and keeps its draft across resizes', (
    tester,
  ) async {
    final inspector = MobileObjectInspectorController();
    var documentPresses = 0;
    final context = await _mountInspector(
      tester,
      inspector,
      onDocumentPress: () => documentPresses++,
    );
    final document = find.byKey(_documentKey);
    final dock = find.byKey(_inspectorKey);
    final value = find.descendant(
      of: find.byKey(_valueKey),
      matching: find.byType(EditableText),
    );
    String fieldValue() => tester.widget<EditableText>(value).controller.text;

    inspector.begin();
    var draft = 'original';
    String? submitted;
    unawaited(
      presentMobileObjectForm<String>(
        context,
        inspector: inspector,
        builder: (_, close, side) => MobileObjectForm(
          side: side,
          title: const Text('Object properties'),
          onClose: close,
          content: TextFormField(
            key: _valueKey,
            initialValue: 'original',
            onChanged: (value) => draft = value,
          ),
          actions: [
            FilledButton(
              key: _applyKey,
              onPressed: () => close(draft),
              child: const Text('Apply'),
            ),
          ],
        ),
      ).then<void>((value) {
        submitted = value;
      }),
    );
    await tester.pump();

    expect(dock, findsOneWidget);
    expect(find.byType(AlertDialog), findsNothing);
    expect(Navigator.of(context).canPop(), isFalse);
    expect(tester.getRect(dock).right, closeTo(1000, 1));
    expect(
      tester.getRect(document).right,
      closeTo(tester.getRect(dock).left, 1),
    );
    await tester.tap(find.byKey(_documentButtonKey));
    expect(documentPresses, 1);
    expect(dock, findsOneWidget);

    await tester.enterText(find.byKey(_valueKey), 'edited draft');
    await tester.pump();
    expect(fieldValue(), 'edited draft');

    // Keep the tablet width but model a keyboard leaving only 80 dp of body.
    tester.view.viewInsets = const FakeViewPadding(bottom: 680);
    await tester.pump();
    expect(tester.takeException(), isNull);
    expect(dock, findsOneWidget);
    expect(fieldValue(), 'edited draft');

    tester.view.resetViewInsets();
    tester.view.physicalSize = const Size(500, 700);
    await tester.pump();
    expect(tester.takeException(), isNull);
    expect(document, findsOneWidget);
    expect(dock, findsOneWidget);
    expect(fieldValue(), 'edited draft');

    final apply = find.byKey(_applyKey);
    await tester.ensureVisible(apply);
    await tester.tap(apply);
    await tester.pump();
    expect(submitted, 'edited draft');
    inspector.end();
    await tester.pump();
    expect(dock, findsNothing);
  });

  testWidgets('invalidating a completed menu prevents its stale subform', (
    tester,
  ) async {
    final inspector = MobileObjectInspectorController();
    final context = await _mountInspector(tester, inspector);
    var firstFormCompleted = false;
    var attemptedSubform = false;
    int? choice;

    Future<void> openProperties() async {
      inspector.begin();
      try {
        choice = await presentMobileObjectForm<int>(
          context,
          inspector: inspector,
          builder: (_, close, side) => MobileObjectForm(
            side: side,
            title: const Text('Object properties'),
            onClose: close,
            content: TextButton(
              key: _continueKey,
              onPressed: () => close(1),
              child: const Text('Continue'),
            ),
          ),
        );
        firstFormCompleted = true;
        if (choice == null) return;
        attemptedSubform = true;
        await presentMobileObjectForm<void>(
          context,
          inspector: inspector,
          builder: (_, close, side) => MobileObjectForm(
            side: side,
            title: const Text('Stale subform'),
            onClose: close,
            content: const SizedBox.shrink(),
          ),
        );
      } finally {
        inspector.end();
      }
    }

    unawaited(openProperties());
    await tester.pump();
    final button = tester.widget<TextButton>(find.byKey(_continueKey));
    button.onPressed!();
    expect(firstFormCompleted, isFalse);
    inspector.invalidate();
    await tester.pump();
    await tester.pump();

    expect(firstFormCompleted, isTrue);
    expect(choice, isNull);
    expect(attemptedSubform, isFalse);
    expect(find.text('Stale subform'), findsNothing);
    expect(find.byKey(_inspectorKey), findsNothing);
    expect(tester.takeException(), isNull);
  });
}
