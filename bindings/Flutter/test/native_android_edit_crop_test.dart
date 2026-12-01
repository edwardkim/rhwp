import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_native_reference/rhwp_native_flutter.dart';

import 'native_android_gpu_view_test.dart'
    show AndroidPlugin, AndroidTransport, finish;
import 'native_caret_follow_test.dart' show openDocument;
import 'native_document_view_test.dart' show pumpUntil;
import 'support/fake_gpu_presentation.dart';

void main() {
  testWidgets(
    'keyboard opening clips the posted document at its original scale',
    (tester) async {
      debugDefaultTargetPlatformOverride = TargetPlatform.android;
      final plugin = AndroidPlugin()
        ..frameFreezeSupported = true
        ..install();
      final transport = AndroidTransport();
      final document = await openDocument(tester, transport);
      final gpu = NativeTextureController(
        document: document,
        presentation: FakePresentation(),
        platform: NativeTexturePlatform.android,
        pollInterval: const Duration(milliseconds: 10),
      );
      final pages = NativePagedViewportController()..setZoom(3);
      final height = ValueNotifier<double>(200);
      double? maxHeight;
      NativeEditorController? editor;
      try {
        await tester.pumpWidget(
          MaterialApp(
            home: Align(
              alignment: Alignment.topLeft,
              child: ValueListenableBuilder<double>(
                valueListenable: height,
                builder: (context, value, _) => SizedBox(
                  width: 300,
                  height: value,
                  child: NativePagedDocumentView(
                    document: document,
                    controller: pages,
                    gpuController: gpu,
                    touchNavigation: true,
                    maxViewportHeight: maxHeight,
                    onControllerChanged: (v) => editor = v,
                  ),
                ),
              ),
            ),
          ),
        );
        await pumpUntil(tester, () => gpu.canDisplay && editor?.ready == true);
        final id = gpu.textureId;
        final count = plugin.submissions.length;
        final origin = tester.getTopLeft(find.byType(Texture));
        plugin.publish = false;
        await tester.tapAt(origin + const Offset(90, 32));
        await pumpUntil(tester, () => tester.testTextInput.isVisible);
        for (final h in [180.0, 160.0, 120.0]) {
          tester.view.viewInsets = FakeViewPadding(bottom: 200 - h);
          height.value = h;
          await tester.pump(const Duration(milliseconds: 16));
          expect(tester.getSize(find.byType(NativeEditorView)).height, h);
          expect(
            tester.getSize(find.byType(Texture)).height,
            200,
            reason: 'Opening the IME must crop sharp GPU pixels without shrinking them.',
          );
          expect(tester.getTopLeft(find.byType(Texture)), origin);
          expect(
            find.byKey(const ValueKey('rhwp-native-texture-cover')),
            findsNothing,
          );
        }
        await tester.pump(const Duration(milliseconds: 300));
        expect(gpu.canDisplay, isTrue);
        expect(gpu.textureId, id);
        expect(plugin.submissions, hasLength(count));
        expect(transport.rasterCalls, 0);
        tester.view.resetViewInsets();
        height.value = 200;
        await tester.pump();
        expect(tester.getSize(find.byType(Texture)).height, 200);
        expect(plugin.submissions, hasLength(count));

        // Shrinking beyond the caret scrolls it into the available portion.
        // The pending native replacement keeps the same sharp document pixels.
        tester.view.viewInsets = const FakeViewPadding(bottom: 172);
        height.value = 28;
        await tester.pump();
        await pumpUntil(
          tester,
          () => pages.scrollOffset > 0 && plugin.submissions.length > count,
        );
        expect(
          tester.getTopLeft(find.byType(Texture)).dy,
          closeTo(origin.dy - pages.scrollOffset, .01),
        );
        expect(tester.widget<Texture>(find.byType(Texture)).freeze, isTrue);
        expect(
          find.byKey(const ValueKey('rhwp-native-texture-cover')),
          findsNothing,
        );
        plugin.publish = true;
        await pumpUntil(tester, () => gpu.canDisplay);

        // Toolbar chrome can reserve an unobscured target before its first hide.
        tester.view.resetViewInsets();
        maxHeight = 240;
        height.value = 120;
        await tester.pump();
        await pumpUntil(
          tester,
          () => gpu.canDisplay && gpu.documentSurfaceSize?.height == 240,
        );
        expect(tester.getSize(find.byType(Texture)).height, 240);
        height.value = 240;
        await tester.pump();
        expect(tester.getSize(find.byType(NativeEditorView)).height, 240);
        expect(tester.getSize(find.byType(Texture)).height, 240);
        maxHeight = 1e12;
        height.value = 160;
        await tester.pump();
        await pumpUntil(
          tester,
          () => gpu.canDisplay && gpu.documentSurfaceSize?.height == 160,
        );
        expect(gpu.needsCpuFallback, isFalse);
      } finally {
        tester.view.resetViewInsets();
        await finish(tester, document, gpu, plugin);
        pages.dispose();
        height.dispose();
      }
    },
  );
}
