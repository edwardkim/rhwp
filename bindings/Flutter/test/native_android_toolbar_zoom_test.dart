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
  testWidgets('Android toolbar zoom follows rapid changes before GPU replay', (
    tester,
  ) async {
    debugDefaultTargetPlatformOverride = TargetPlatform.android;
    final plugin = AndroidPlugin()..install();
    final doc = await openDocument(tester, AndroidTransport());
    final pages = NativePagedViewportController();
    final gpu = NativeTextureController(
      document: doc,
      presentation: FakePresentation(),
      platform: NativeTexturePlatform.android,
      pollInterval: const Duration(milliseconds: 10),
    );
    try {
      await tester.pumpWidget(
        MaterialApp(
          home: Center(
            child: SizedBox(
              width: 300,
              height: 180,
              child: NativePagedDocumentView(
                document: doc,
                controller: pages,
                gpuController: gpu,
                touchNavigation: true,
                editable: false,
              ),
            ),
          ),
        ),
      );
      await pumpUntil(tester, () => gpu.canDisplay);
      await tester.pump();
      final texture = find.byType(Texture);
      final originalWidth =
          tester.getTopRight(texture).dx - tester.getTopLeft(texture).dx;
      final id = gpu.textureId;
      final submissions = plugin.submissions.length;
      // The toolbar, fit controls and modifier-wheel zoom call setZoom.
      plugin.publish = false;
      for (final (zoom, fitPage) in [
        (1.25, false),
        (1.5625, false),
        (1.25, true),
      ]) {
        pages.setZoom(zoom);
        if (fitPage) pages.jumpToPage(pages.currentPage);
        await tester.pump(const Duration(milliseconds: 16));
        final width =
            tester.getTopRight(texture).dx - tester.getTopLeft(texture).dx;
        expect(width / originalWidth, closeTo(zoom, .001));
        expect(plugin.submissions, hasLength(submissions));
      }
      await pumpUntil(tester, () => plugin.submissions.length > submissions);
      plugin.publish = true;
      await pumpUntil(tester, () => gpu.canDisplay);
      await tester.pump();
      final view = tester.widget<NativeTextureView>(
        find.byType(NativeTextureView),
      );
      expect(view.documentViewport!.zoom, 1.25);
      expect(
        tester.getTopRight(texture).dx - tester.getTopLeft(texture).dx,
        closeTo(originalWidth, .001),
      );
      expect(gpu.textureId, id);
      expect(plugin.submissions, hasLength(submissions + 1));
    } finally {
      await finish(tester, doc, gpu, plugin);
      pages.dispose();
    }
  });
}
