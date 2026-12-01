import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_native_reference/rhwp_native_flutter.dart';

import 'native_android_gpu_view_test.dart'
    show AndroidPlugin, AndroidTransport, finish;
import 'native_caret_follow_test.dart' show openDocument;
import 'native_document_view_test.dart' show pumpUntil;
import 'support/fake_gpu_presentation.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();
  testWidgets(
    'Android retries an explicitly unaccepted surface without duplicating ownership',
    (tester) async {
      final transport = AndroidTransport();
      final plugin = AndroidPlugin()
        ..submitError = 'notReady'
        ..install();
      final document = await openDocument(tester, transport);
      final presentation = FakePresentation();
      final gpu = NativeTextureController(
        document: document,
        presentation: presentation,
        platform: NativeTexturePlatform.android,
        pollInterval: const Duration(milliseconds: 20),
      );
      try {
        final layout = NativeDocumentViewport(
          pages: const [NativePageSize(800, 1000)],
          viewport: const Size(800, 1000),
        );
        gpu.configureDocument(layout, deviceScale: 2);
        await pumpUntil(tester, () => presentation.released.isNotEmpty);
        expect(plugin.owned, isEmpty);
        expect(gpu.needsCpuFallback, isFalse);
        plugin.submitError = null;
        await pumpUntil(tester, () => gpu.canDisplay);
        expect(plugin.submissions, hasLength(2));
        expect(
          presentation.released.toSet().intersection(plugin.owned),
          isEmpty,
        );
        expect(plugin.owned, hasLength(1));
      } finally {
        await finish(tester, document, gpu, plugin);
      }
    },
  );
  testWidgets(
    'Android tablet resumes the same GPU texture after a viewport exceeds the page budget',
    (tester) async {
      final transport = AndroidTransport();
      final plugin = AndroidPlugin()..install();
      final document = await openDocument(tester, transport);
      final gpu = NativeTextureController(
        document: document,
        presentation: FakePresentation(),
        platform: NativeTexturePlatform.android,
      );
      try {
        const page = NativePageSize(800, 1050);
        final dimensions = NativePageDimensions(pageCount: 8);
        for (var i = 0; i < dimensions.pageCount; i++) {
          dimensions.setPage(i, page);
        }
        NativeDocumentViewport layout(Size size, double zoom) =>
            NativeDocumentViewport.lazy(
              dimensions: dimensions,
              viewport: size,
              zoom: zoom,
              maxVisiblePages: 12,
            );
        final portrait = layout(const Size(800, 1280), 1);
        final overview = layout(const Size(800, 1280), .25);
        final landscape = layout(const Size(1280, 800), 1);
        expect(overview.visiblePages.length, greaterThan(4));

        gpu.configureDocument(portrait, deviceScale: 2);
        await pumpUntil(tester, () => gpu.canDisplay);
        final captured = transport.capturedPages.length;
        final id = gpu.textureId;
        gpu.configureDocument(overview, deviceScale: 2);
        expect(gpu.needsCpuFallback, isTrue);
        expect(gpu.retainsPreviousFrame, isFalse);
        gpu.invalidate();
        await gpu.pause();
        gpu.resume();
        await tester.pump(const Duration(milliseconds: 300));
        expect(gpu.needsCpuFallback, isTrue);
        expect(transport.capturedPages, hasLength(captured));

        gpu.configureDocument(landscape, deviceScale: 2);
        await pumpUntil(tester, () => gpu.canDisplay);
        expect(gpu.textureId, id);
        expect(gpu.diagnostic, isNull);
        expect(plugin.calls.where((c) => c == 'create'), hasLength(1));
        expect(plugin.submissions.last['width'], 2560);
        expect(plugin.submissions.last['height'], 1600);
      } finally {
        await finish(tester, document, gpu, plugin);
      }
    },
  );
}
