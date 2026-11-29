import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:integration_test/integration_test.dart';
import 'package:rhwp_mobile/main.dart' as app;

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();

  testWidgets('Draws the first page of the HWP and HWPX samples', (
    tester,
  ) async {
    app.main();
    await tester.pump();

    Object? previousImage;
    for (final sample in [('HWP 샘플', 17), ('HWPX 샘플', 1)]) {
      await tester.tap(find.text(sample.$1));
      final caption = find.text('${sample.$1} · 1 / ${sample.$2}');
      final timer = Stopwatch()..start();
      var rendered = false;
      while (!rendered && timer.elapsed < const Duration(seconds: 45)) {
        await tester.pump(const Duration(milliseconds: 50));
        for (final view in tester.widgetList<RawImage>(find.byType(RawImage))) {
          final image = view.image;
          if (image != null &&
              image.width > 0 &&
              image.height > 0 &&
              !identical(image, previousImage) &&
              caption.evaluate().isNotEmpty) {
            previousImage = image;
            rendered = true;
            break;
          }
        }
      }
      expect(rendered, isTrue, reason: '${sample.$1} 첫 페이지 프레임');
    }

    await tester.pumpWidget(const SizedBox.shrink());
    await tester.pumpAndSettle();
  });
}
