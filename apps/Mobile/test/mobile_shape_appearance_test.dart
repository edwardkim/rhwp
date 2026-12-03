import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_mobile/mobile_shape_appearance.dart';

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
}
