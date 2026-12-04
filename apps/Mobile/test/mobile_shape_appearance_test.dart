import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_mobile/mobile_shape_appearance.dart';

Future<void> _open(
  WidgetTester tester,
  Map<String, Object?> properties,
  void Function(Map<String, Object?>?) onDone, {
  bool advanced = true,
  bool allowGradientCreation = true,
}) async {
  await tester.pumpWidget(
    MaterialApp(
      home: Scaffold(
        body: Builder(
          builder: (context) => TextButton(
            onPressed: () async => onDone(
              await editMobileShapeAppearance(
                context,
                properties,
                allowFillRemoval: true,
                allowAdvancedFill: advanced,
                allowGradientCreation: allowGradientCreation,
              ),
            ),
            child: const Text('열기'),
          ),
        ),
      ),
    ),
  );
  await tester.tap(find.text('열기'));
  await tester.pumpAndSettle();
}

Future<void> _choose(WidgetTester tester, Finder field, String label) async {
  await tester.ensureVisible(field);
  await tester.tap(field);
  await tester.pumpAndSettle();
  final option = find.text(label).last;
  await tester.ensureVisible(option);
  await tester.tap(option);
  await tester.pumpAndSettle();
}

Future<void> _write(WidgetTester tester, String name, String text) async {
  final field = find.byKey(ValueKey(name));
  await tester.ensureVisible(field);
  await tester.enterText(field, text);
  await tester.pumpAndSettle();
}

Future<void> _apply(WidgetTester tester) async {
  await tester.tap(find.text('적용'));
  await tester.pumpAndSettle();
}

void main() {
  for (final allowRemoval in [true, false]) {
    testWidgets('only offers removal on a compatible host ($allowRemoval)', (
      tester,
    ) async {
      Map<String, Object?>? edited;
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: Builder(
              builder: (context) => TextButton(
                onPressed: () async {
                  edited = await editMobileShapeAppearance(context, {
                    'fillType': 'solid',
                    'fillBgColor': 0x563412,
                  }, allowFillRemoval: allowRemoval);
                },
                child: const Text('채우기 편집'),
              ),
            ),
          ),
        ),
      );
      await tester.tap(find.text('채우기 편집'));
      await tester.pumpAndSettle();
      await tester.tap(find.text('색 채우기'));
      await tester.pumpAndSettle();
      final noFill = find.text('없음');
      if (allowRemoval) {
        await tester.tap(noFill);
        await tester.pumpAndSettle();
        await tester.tap(find.text('적용'));
        await tester.pumpAndSettle();
        expect(edited, {'fillType': 'none'});
      } else {
        expect(noFill, findsNothing);
        expect(edited, isNull);
      }
    });
  }

  const solid = {'shapeType': 'rectangle', 'fillType': 'solid'};

  testWidgets('older Native retains an existing gradient unchanged', (
    tester,
  ) async {
    var applied = false;
    await _open(
      tester,
      {...solid, 'fillType': 'gradient', 'gradientAngle': 75},
      (patch) {
        expect(patch, isNull);
        applied = true;
      },
      advanced: false,
    );
    expect(find.text('기존 채우기'), findsOneWidget);
    expect(find.byKey(const ValueKey('gradientAngle')), findsNothing);
    await _apply(tester);
    expect(applied, isTrue);
  });

  testWidgets('pattern color and transparency are sent as a sparse patch', (
    tester,
  ) async {
    Map<String, Object?>? result;
    await _open(tester, solid, (patch) => result = patch);
    await _choose(tester, find.byKey(const ValueKey('fillPatType')), '격자');
    await _write(tester, 'fillPatColor', '#00BBAA');
    await _write(tester, 'fillAlpha', '127');
    await _apply(tester);
    expect(result, {
      'fillPatType': 4,
      'fillPatColor': 0xAABB00,
      'fillAlpha': 127,
    });
  });

  testWidgets(
    'older advanced Native does not create a gradient without stops',
    (tester) async {
      await _open(tester, solid, (_) {}, allowGradientCreation: false);
      await tester.tap(
        find.widgetWithText(DropdownButtonFormField<String>, '채우기 종류'),
      );
      await tester.pumpAndSettle();
      expect(find.text('그러데이션'), findsNothing);
    },
  );

  testWidgets('gradient switching supplies defaults and edited parameters', (
    tester,
  ) async {
    Map<String, Object?>? result;
    await _open(tester, solid, (patch) => result = patch);
    await _choose(
      tester,
      find.widgetWithText(DropdownButtonFormField<String>, '채우기 종류'),
      '그러데이션',
    );
    await _choose(tester, find.byKey(const ValueKey('gradientType')), '원형');
    await _write(tester, 'gradientAngle', '90');
    await _write(tester, 'gradientCenterX', '25');
    await _apply(tester);
    expect(result, {
      'fillType': 'gradient',
      'gradientType': 2,
      'gradientAngle': 90,
      'gradientCenterX': 25,
      'gradientCenterY': 50,
      'gradientBlur': 0,
      'fillAlpha': 0,
    });
  });

  testWidgets('image fill requires a numeric embedded image ID', (
    tester,
  ) async {
    Map<String, Object?>? result;
    await _open(tester, solid, (patch) => result = patch);
    await _choose(
      tester,
      find.widgetWithText(DropdownButtonFormField<String>, '채우기 종류'),
      '그림',
    );
    await _apply(tester);
    expect(result, isNull);
    expect(find.text('1~65535 범위의 정수를 입력하세요.'), findsOneWidget);
    await _write(tester, 'imageBinDataId', '1');
    await _choose(tester, find.byKey(const ValueKey('imageFillMode')), '가운데');
    await _write(tester, 'imageBrightness', '-10');
    await _apply(tester);
    expect(result, {
      'fillType': 'image',
      'imageBinDataId': 1,
      'imageFillMode': 'center',
      'imageBrightness': -10,
      'imageContrast': 0,
      'imageEffect': 0,
    });
  });

  testWidgets('HWP image fit keeps its label and sends no additional edits', (
    tester,
  ) async {
    Map<String, Object?>? result;
    await _open(tester, {
      ...solid,
      'fillType': 'image',
      'imageBinDataId': 1,
      'imageFillMode': 'none',
    }, (patch) => result = patch);
    expect(find.text('비율에 맞춤'), findsOneWidget);
    await _write(tester, 'imageBrightness', '15');
    await _apply(tester);
    expect(result, {'imageBrightness': 15});
  });

  testWidgets('image fill edits leave imported modes and effects alone', (
    tester,
  ) async {
    Map<String, Object?>? result;
    await _open(tester, {
      ...solid,
      'fillType': 'image',
      'imageBinDataId': 1,
      'imageFillMode': 'rightCenter',
      'imageEffect': 3,
      'fillAlpha': 80,
    }, (patch) => result = patch);
    expect(find.text('기존 값'), findsNWidgets(2));
    expect(find.byKey(const ValueKey('fillAlpha')), findsNothing);
    await _write(tester, 'imageBrightness', '15');
    await _apply(tester);
    expect(result, {'imageBrightness': 15});
  });
}
