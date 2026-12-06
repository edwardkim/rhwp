// 관계형: Android GPU 스냅샷·DPR·기존 프레임 보존·CPU 복귀를 검사한다.
// 합성 채널 검사이며 실제 GPU 픽셀 또는 실물 성능의 근거가 아니다.
import 'package:flutter/foundation.dart';
import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_native_reference/rhwp_native_flutter.dart';

import 'native_caret_follow_test.dart'
    show SelectionCaretTransport, openDocument;
import 'native_document_view_test.dart' show pumpUntil;
import 'native_texture_multipage_test.dart' show Captures;
import 'native_word_selection_test.dart' show WordSelectionTransport;
import 'support/fake_gpu_presentation.dart';
import 'native_producer_ready_test.dart' as ready;

class AndroidTransport extends SelectionCaretTransport with Captures {
  AndroidTransport() {
    enableGpu();
  }
  int rasterCalls = 0;
  @override
  Future<Map<String, Object?>> hostRequest(
    Map<String, Object?> request, {
    Uint8List? data,
  }) {
    final command = request['command'];
    if (command is Map &&
        const {
          'renderRegion',
          'renderTiledRegion',
          'renderPage',
          'renderPatch',
        }.contains(command['op'])) {
      ++rasterCalls;
    }
    return super.hostRequest(request, data: data);
  }
}

class _AndroidWordTransport extends WordSelectionTransport with Captures {}

class AndroidPlugin extends FakeTexturePlugin {
  AndroidPlugin() : super(NativeTexturePlatform.android) {
    nextTexture = 0;
  }
  bool frameFreezeSupported = false;
  Map<String, Object?>? posted;
  @override
  Map<String, Object?> status() {
    if (publish && acceptedStamp != null) posted = Map.of(acceptedStamp!);
    return {
      ...super.status(),
      'frameFreezeSupported': frameFreezeSupported,
      'hasFrame': posted != null && !closed && statusError == null,
      'renderedStamp': posted,
    };
  }
}

Future<void> drain(WidgetTester tester) async {
  for (var frame = 0; frame < 20; ++frame) {
    await tester.pump(const Duration(milliseconds: 10));
    await tester.runAsync(() => Future<void>.delayed(Duration.zero));
  }
}

Future<void> finish(
  WidgetTester tester,
  NativeDocument document,
  NativeTextureController gpu,
  AndroidPlugin plugin,
) async {
  final closed = gpu.close();
  await pumpUntil(tester, () => gpu.phase == NativeTexturePhase.closed);
  await closed;
  await tester.pumpWidget(const SizedBox.shrink());
  await tester.pump(const Duration(milliseconds: 100));
  gpu.dispose();
  await tester.runAsync(document.dispose);
  plugin.uninstall();
  debugDefaultTargetPlatformOverride = null;
  expect(NativeTextureController.retainedOwnedSnapshots, 0);
}

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  testWidgets(
    'Android accepts texture zero and a true-DPR target above 16MiB',
    (tester) async {
      final transport = AndroidTransport(), plugin = AndroidPlugin()..install();
      final document = await openDocument(tester, transport);
      final gpu = NativeTextureController(
        document: document,
        presentation: FakePresentation(),
        platform: NativeTexturePlatform.android,
        pollInterval: const Duration(milliseconds: 10),
      );
      try {
        final layout = NativeDocumentViewport(
          pages: const [NativePageSize(1200, 1400)],
          viewport: const Size(1200, 700),
        );
        gpu.configureDocument(layout, deviceScale: 3);
        await pumpUntil(tester, () => gpu.canDisplay);
        expect(gpu.textureId, 0);
        final request = plugin.submissions.single;
        expect(request['width'], 3600);
        expect(request['height'], 2100);
        expect((request['stamp']! as Map)['deviceScale'], 3);
        expect(transport.rasterCalls, 0);
        expect(transport.copied, isEmpty);
      } finally {
        await finish(tester, document, gpu, plugin);
      }
    },
  );

  testWidgets(
    'Android keeps its last GPU frame until current edit pixels cover the viewport',
    (tester) async {
      debugDefaultTargetPlatformOverride = TargetPlatform.android;
      final transport = AndroidTransport(), plugin = AndroidPlugin()..install();
      final document = await openDocument(tester, transport);
      final pages = NativePagedViewportController();
      final gpu = NativeTextureController(
        document: document,
        presentation: FakePresentation(),
        platform: NativeTexturePlatform.android,
        pollInterval: const Duration(milliseconds: 10),
      );
      var ready = 0;
      try {
        await tester.pumpWidget(
          MaterialApp(
            home: Center(
              child: MediaQuery(
                data: const MediaQueryData(devicePixelRatio: 3),
                child: SizedBox(
                  width: 300,
                  height: 180,
                  child: NativePagedDocumentView(
                    document: document,
                    controller: pages,
                    gpuController: gpu,
                    touchNavigation: true,
                    allowLargeDocuments: true,
                    onViewportReady: (_) => ++ready,
                  ),
                ),
              ),
            ),
          ),
        );
        await pumpUntil(tester, () => ready > 0 && gpu.canDisplay);
        expect(tester.widget<Texture>(find.byType(Texture)).textureId, 0);
        expect(plugin.submissions.last['width'], 900);
        expect(plugin.submissions.last['height'], 540);
        expect(transport.rasterCalls, 0);
        expect(transport.copied, isEmpty);
        final initial = plugin.submissions.length;
        plugin.publish = false;
        transport.gateNextBuffer = true;
        ++transport.revision;
        await tester.runAsync(document.refreshInfo);
        await pumpUntil(tester, () => plugin.submissions.length > initial);
        expect(gpu.canDisplay, isFalse);
        expect(gpu.retainsPreviousFrame, isTrue);
        expect(
          find.byKey(const ValueKey('rhwp-native-texture-cover')),
          findsNothing,
        );
        final cover = find.byKey(const ValueKey('rhwp-native-texture-cover'));
        await pumpUntil(tester, () => transport.bufferGates.isNotEmpty);
        expect(gpu.needsCpuPreview, isTrue);
        expect(
          cover,
          findsNothing,
          reason: 'An undecoded raster cannot cover the previous frame.',
        );
        transport.bufferGates.single.complete();
        await pumpUntil(tester, () => cover.evaluate().isNotEmpty);
        await tester.pump(const Duration(seconds: 33));
        expect(gpu.retainsPreviousFrame, isTrue);
        expect(gpu.needsCpuFallback, isFalse);
        expect(cover, findsOneWidget);
        final beforeScroll = plugin.submissions.length;
        pages.scrollTo(35);
        await pumpUntil(tester, () => plugin.submissions.length > beforeScroll);
        expect(gpu.retainsPreviousFrame, isTrue);
        expect(gpu.needsCpuPreview, isFalse);
        expect(
          cover,
          findsNothing,
          reason: 'Fast scroll must not flash cached CPU tiles.',
        );
        expect(
          (plugin.submissions.last['placements']! as List).first['originY'],
          closeTo(-105, .01),
        );
        expect(transport.rasterCalls, greaterThan(0));
        plugin.publish = true;
        await pumpUntil(tester, () => gpu.canDisplay);
        expect(gpu.retainsPreviousFrame, isFalse);
        expect(cover, findsNothing);
        expect(transport.copied, isNotEmpty);
        expect(tester.takeException(), isNull);
      } finally {
        await finish(tester, document, gpu, plugin);
        pages.dispose();
      }
    },
  );

  testWidgets(
    'Android device loss resumes the same touch viewport using CPU pixels',
    (tester) async {
      debugDefaultTargetPlatformOverride = TargetPlatform.android;
      final transport = AndroidTransport(), plugin = AndroidPlugin()..install();
      final document = await openDocument(tester, transport);
      final pages = NativePagedViewportController();
      final gpu = NativeTextureController(
        document: document,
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
                  document: document,
                  controller: pages,
                  gpuController: gpu,
                  touchNavigation: true,
                  allowLargeDocuments: true,
                ),
              ),
            ),
          ),
        );
        await pumpUntil(tester, () => gpu.canDisplay);
        pages.scrollTo(35);
        await pumpUntil(
          tester,
          () => gpu.canDisplay && plugin.submissions.length > 1,
        );
        final scroll = pages.scrollOffset;
        plugin.statusError = 'deviceLost';
        await pumpUntil(tester, () => gpu.needsCpuFallback);
        await pumpUntil(
          tester,
          () => transport.rasterCalls > 0 && transport.copied.isNotEmpty,
        );
        expect(pages.scrollOffset, scroll);
        expect(document.isDisposed, isFalse);
        expect(gpu.retainsPreviousFrame, isFalse);
        expect(tester.takeException(), isNull);
      } finally {
        plugin.statusError = null;
        await finish(tester, document, gpu, plugin);
        pages.dispose();
      }
    },
  );
  testWidgets(
    'late Android publication shows CPU pixels without replacing the accepted viewport',
    (tester) async {
      debugDefaultTargetPlatformOverride = TargetPlatform.android;
      final transport = AndroidTransport();
      final plugin = AndroidPlugin()
        ..publish = false
        ..install();
      final document = await openDocument(tester, transport);
      final gpu = NativeTextureController(
        document: document,
        presentation: FakePresentation(),
        platform: NativeTexturePlatform.android,
        operationTimeout: const Duration(seconds: 10),
      );
      var ready = 0;
      try {
        await tester.pumpWidget(
          MaterialApp(
            home: SizedBox(
              width: 300,
              height: 180,
              child: NativePagedDocumentView(
                document: document,
                gpuController: gpu,
                touchNavigation: true,
                onViewportReady: (_) => ++ready,
              ),
            ),
          ),
        );
        await pumpUntil(tester, () => plugin.submissions.isNotEmpty);
        final view = document.presentationGeneration;
        final accepted = plugin.submissions.length;
        final first = Map.of(plugin.acceptedStamp!);
        expect(transport.rasterCalls, 0);
        await pumpUntil(tester, () => gpu.needsCpuPreview && ready > 0);
        expect(transport.copied, isNotEmpty);
        expect(document.presentationGeneration, view);
        expect(plugin.submissions.length, accepted);
        expect(
          find.byKey(const ValueKey('rhwp-native-texture-cover')),
          findsOneWidget,
        );
        await tester.pump(const Duration(seconds: 34));
        expect(gpu.needsCpuFallback, isFalse);

        ++transport.revision;
        await tester.runAsync(document.refreshInfo);
        await pumpUntil(
          tester,
          () => plugin.acceptedStamp?['revision'] == transport.revision,
        );
        plugin.posted = first; // Late buffer for the superseded source.
        await tester.pump(const Duration(seconds: 33));
        expect(gpu.canDisplay, isFalse);
        expect(gpu.needsCpuPreview, isTrue);
        expect(gpu.needsCpuFallback, isFalse);
        plugin.publish = true;
        await pumpUntil(tester, () => gpu.canDisplay);
        expect(gpu.needsCpuPreview, isFalse);
        expect(
          find.byKey(const ValueKey('rhwp-native-texture-cover')),
          findsNothing,
        );
        expect(
          plugin.calls.where((method) => method == 'create'),
          hasLength(1),
        );
        expect(tester.takeException(), isNull);
      } finally {
        await finish(tester, document, gpu, plugin);
      }
    },
  );

  testWidgets('Android stops waiting for a frame that never arrives', (
    tester,
  ) async {
    final plugin = AndroidPlugin()
      ..publish = false
      ..install();
    final document = await openDocument(tester, AndroidTransport());
    final gpu = NativeTextureController(
      document: document,
      presentation: FakePresentation(),
      platform: NativeTexturePlatform.android,
      pollInterval: const Duration(seconds: 1),
    );
    try {
      gpu.configure(
        NativePageViewport.fit(
          const NativePageSize(300, 200),
          const Size(300, 180),
        ),
        deviceScale: 1,
      );
      await pumpUntil(tester, () => plugin.submissions.isNotEmpty);
      await tester.pump(const Duration(seconds: 59));
      expect(gpu.needsCpuPreview, isTrue);
      expect(gpu.needsCpuFallback, isFalse);
      await tester.pump(const Duration(seconds: 1));
      expect(gpu.needsCpuFallback, isTrue);
      expect(gpu.needsCpuPreview, isFalse);
      plugin.publish = true;
      await tester.pump(const Duration(seconds: 2));
      expect(gpu.canDisplay, isFalse);
    } finally {
      await finish(tester, document, gpu, plugin);
    }
  });

  testWidgets(
    'Android rejects a target wider than the Native GLES axis limit before capture',
    (tester) async {
      final transport = AndroidTransport(), plugin = AndroidPlugin()..install();
      final document = await openDocument(tester, transport);
      final gpu = NativeTextureController(
        document: document,
        presentation: FakePresentation(),
        platform: NativeTexturePlatform.android,
      );
      try {
        gpu.configureDocument(
          NativeDocumentViewport(
            pages: const [NativePageSize(300, 200)],
            viewport: const Size(2048.5, 100),
          ),
          deviceScale: 2,
        );
        expect(gpu.needsCpuFallback, isTrue);
        expect(transport.capturedPages, isEmpty);
        expect(plugin.submissions, isEmpty);
      } finally {
        await finish(tester, document, gpu, plugin);
      }
    },
  );

  testWidgets(
    'Android resolves a sparse jump before submitting a GPU viewport',
    (tester) async {
      debugDefaultTargetPlatformOverride = TargetPlatform.android;
      final transport = AndroidTransport()..pages = 383;
      final plugin = AndroidPlugin()..install();
      final document = await openDocument(tester, transport);
      final pages = NativePagedViewportController();
      final gpu = NativeTextureController(
        document: document,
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
                  document: document,
                  controller: pages,
                  gpuController: gpu,
                  touchNavigation: true,
                  allowLargeDocuments: true,
                ),
              ),
            ),
          ),
        );
        await pumpUntil(tester, () => gpu.canDisplay);
        expect(
          transport.commands.where((v) => v == 'pageSize').length,
          lessThan(15),
        );
        final before = plugin.submissions.length;
        pages.jumpToPage(382);
        await pumpUntil(
          tester,
          () => gpu.canDisplay && plugin.submissions.length > before,
        );
        expect(gpu.needsCpuFallback, isFalse);
        expect(transport.capturedPages.last, 382);
        expect(
          plugin.submissions.every(
            (v) => (v['placements']! as List).isNotEmpty,
          ),
          isTrue,
        );
        expect(
          transport.commands.where((v) => v == 'pageSize').length,
          lessThan(25),
        );
        expect(transport.rasterCalls, 0);
      } finally {
        await finish(tester, document, gpu, plugin);
        pages.dispose();
      }
    },
  );

  testWidgets(
    'Android texture zero wakes on ready and duplicate-serial surface loss',
    (tester) async {
      final plugin = ready.ReadyPlugin(NativeTexturePlatform.android)
        ..nextTexture = 0;
      plugin.install();
      final document = await openDocument(tester, AndroidTransport());
      final gpu = NativeTextureController(
        document: document,
        presentation: FakePresentation(),
        platform: NativeTexturePlatform.android,
      );
      try {
        gpu.configure(
          NativePageViewport.fit(
            const NativePageSize(600, 800),
            const Size(300, 240),
          ),
          deviceScale: 1,
        );
        await pumpUntil(tester, () => gpu.canDisplay && plugin.listens > 0);
        await plugin.emit(plugin.event());
        await tester.pump();
        final polled = plugin.statusCalls;
        await tester.pump(const Duration(seconds: 5));
        expect(plugin.statusCalls, polled);
        plugin.statusError = 'allocationFailed';
        await plugin.emit({...plugin.event(), 'event': 'producerUnavailable'});
        await tester.pump();
        expect(gpu.needsCpuFallback, isTrue);
        expect(plugin.statusCalls, greaterThan(polled));
      } finally {
        plugin.statusError = null;
        await ready.finish(tester, document, gpu, plugin);
      }
    },
  );
  for (final useFallback in [false, true]) {
    final output = useFallback ? 'CPU fallback' : 'visible texture';
    testWidgets(
      'Android body gestures place the caret, select and scroll on $output',
      (tester) async {
        debugDefaultTargetPlatformOverride = TargetPlatform.android;
        final transport = _AndroidWordTransport()..enableGpu();
        final plugin = AndroidPlugin()..install();
        final document = await openDocument(tester, transport);
        final pages = NativePagedViewportController();
        NativeEditorController? editor;
        final gpu = NativeTextureController(
          document: document,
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
                    document: document,
                    controller: pages,
                    gpuController: gpu,
                    touchNavigation: true,
                    onControllerChanged: (value) => editor = value,
                  ),
                ),
              ),
            ),
          );
          await pumpUntil(
            tester,
            () => gpu.canDisplay && editor?.ready == true,
          );
          if (useFallback) {
            plugin.statusError = 'deviceLost';
            await pumpUntil(
              tester,
              () => gpu.needsCpuFallback && transport.copied.isNotEmpty,
            );
          } else {
            expect(find.byType(Texture), findsOneWidget);
            expect(transport.copied, isEmpty);
          }
          final origin = tester.getTopLeft(
            find.byType(NativePagedDocumentView),
          );
          final point = origin + const Offset(80, 100);
          await tester.tapAt(point);
          await pumpUntil(
            tester,
            () => transport.focus == 3 && editor!.pending == 0,
          );
          expect(transport.anchor, 3);
          expect(tester.testTextInput.isVisible, isTrue);

          final mouse = await tester.startGesture(
            point,
            kind: PointerDeviceKind.mouse,
          );
          await pumpUntil(tester, () => editor!.pending == 0);
          transport.hitScalar = 7;
          await mouse.moveBy(const Offset(60, 0));
          await pumpUntil(
            tester,
            () => transport.focus == 7 && editor!.pending == 0,
          );
          await mouse.up();
          await pumpUntil(tester, () => editor!.pending == 0);
          expect(transport.anchor, 3);
          expect(pages.scrollOffset, 0);

          final hits = transport.hitTests;
          await tester.dragFrom(point, const Offset(0, -65));
          await tester.pump(const Duration(milliseconds: 16));
          expect(pages.scrollOffset, greaterThan(0));
          expect(transport.hitTests, hits);
          expect(tester.takeException(), isNull);
        } finally {
          plugin.statusError = null;
          await finish(tester, document, gpu, plugin);
          pages.dispose();
        }
      },
    );
  }

  for (final (height, freeze) in [
    (180.0, false),
    (180.0, true),
    (335.0, true),
  ]) {
    testWidgets('Android composites both pinch directions $height / $freeze', (
      tester,
    ) async {
      debugDefaultTargetPlatformOverride = TargetPlatform.android;
      final transport = AndroidTransport(),
          plugin = AndroidPlugin()
            ..frameFreezeSupported = freeze
            ..install();
      final document = await openDocument(tester, transport);
      final pages = NativePagedViewportController();
      final gpu = NativeTextureController(
        document: document,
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
                height: height,
                child: NativePagedDocumentView(
                  document: document,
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
        final texture = find.byType(Texture);
        final view = find.byType(NativePagedDocumentView);
        final initial = plugin.submissions.length;
        final rasterCalls = transport.rasterCalls;
        final origin = tester.getTopLeft(view);
        final center = origin + const Offset(150, 90);
        final left = await tester.startGesture(center - const Offset(46, 0));
        final right = await tester.startGesture(center + const Offset(46, 0));
        plugin.publish = false;
        Future<void> spread(double distance) async {
          await left.moveTo(center - Offset(distance, 0));
          await right.moveTo(center + Offset(distance, 0));
          await tester.pump(const Duration(milliseconds: 16));
        }

        void expectProjectedPages() {
          final scale = pages.zoom;
          final first = texture.first;
          final width =
              (tester.getTopRight(first) - tester.getTopLeft(first)).dx;
          expect(width, closeTo(300 * scale, .01));
          final projectedFocus =
              tester.getTopLeft(first) + const Offset(150, 90) * scale;
          if (scale > 1) {
            expect((projectedFocus - center).distance, lessThan(.01));
          }
          if (height > 300) {
            expect(texture, findsNWidgets(2));
            final secondTop = tester.getTopLeft(texture.at(1)).dy + 216 * scale;
            final firstBottom = tester.getTopLeft(first).dy + 200 * scale;
            expect(secondTop - firstBottom, closeTo(16, .01));
          }
          expect(plugin.submissions, hasLength(initial));
          expect(pages.androidRendererStatus!['output'], 'gpuTexture');
        }

        await spread(66);
        await spread(80);
        expect(pages.zoom, greaterThan(1));
        expectProjectedPages();
        expect(transport.rasterCalls, rasterCalls);
        await spread(35);
        expect(pages.zoom, lessThan(1));
        expectProjectedPages();
        // The projected source may contain multiple independently clipped
        // page layers even though all of them sample the same external image.
        List<(Offset, Offset, Rect)> layerGeometry() {
          return List.generate(texture.evaluate().length, (i) {
            final layer = texture.at(i);
            final clip = find
                .ancestor(
                  of: layer,
                  matching: find.byWidgetPredicate(
                    (w) => w is ClipRect && w.clipper != null,
                  ),
                )
                .first;
            return (
              tester.getTopLeft(layer),
              tester.getBottomRight(layer),
              tester
                  .widget<ClipRect>(clip)
                  .clipper!
                  .getClip(tester.getSize(clip)),
            );
          });
        }

        final sampled = layerGeometry();
        final finalZoom = pages.zoom;
        await right.up();
        await left.up();
        await pumpUntil(tester, () => plugin.submissions.length > initial);
        if (freeze) {
          void expectSameSample() {
            expect(gpu.canDisplay, isFalse);
            expect(
              tester.widgetList<Texture>(texture).every((t) => t.freeze),
              isTrue,
            );
            expect(layerGeometry(), sampled);
            expect(
              find.byKey(const ValueKey('rhwp-native-texture-cover')),
              findsNothing,
            );
            expect(pages.androidRendererStatus!['output'], 'gpuTexture');
          }

          expectSameSample();
          await pumpUntil(tester, () => gpu.needsCpuPreview);
          await tester.pump();
          expectSameSample();
        }
        plugin.publish = true;
        await pumpUntil(tester, () => gpu.canDisplay);
        await tester.pump();
        final finalPlan = tester
            .widget<NativeTextureView>(find.byType(NativeTextureView))
            .documentViewport!;
        expect(finalPlan.zoom, closeTo(finalZoom, .01));
        expect(plugin.submissions, hasLength(initial + 1));
        expect(texture, findsOneWidget);
        expect(tester.widget<Texture>(texture).freeze, isFalse);
        expect(tester.getTopLeft(texture), origin);
      } finally {
        await finish(tester, document, gpu, plugin);
        pages.dispose();
      }
    });
  }

  testWidgets('Android composites a drag without replaying each pointer move', (
    tester,
  ) async {
    debugDefaultTargetPlatformOverride = TargetPlatform.android;
    final transport = AndroidTransport(), plugin = AndroidPlugin()..install();
    final document = await openDocument(tester, transport);
    final pages = NativePagedViewportController();
    final gpu = NativeTextureController(
      document: document,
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
                document: document,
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
      final initial = plugin.submissions.length;
      final surface = find.byType(Texture);
      final origin = tester.getTopLeft(surface);
      plugin.publish = false;
      final finger = await tester.startGesture(tester.getCenter(surface));
      for (var i = 0; i < 4; ++i) {
        await finger.moveBy(const Offset(0, -16));
        await tester.pump(const Duration(milliseconds: 16));
      }
      expect(pages.scrollOffset, greaterThan(0));
      expect(
        tester.getTopLeft(surface).dy,
        closeTo(origin.dy - pages.scrollOffset, .01),
      );
      expect(plugin.submissions, hasLength(initial));
      expect(pages.androidRendererStatus!['output'], 'gpuTexture');

      // A long drag refreshes the texture while the finger is still down.
      await finger.moveBy(const Offset(0, -155));
      await tester.pump(const Duration(milliseconds: 16));
      await pumpUntil(tester, () => plugin.submissions.length > initial);
      final rebased = tester
          .widget<NativeTextureView>(find.byType(NativeTextureView))
          .documentViewport!
          .scrollOffset;
      expect(rebased, greaterThan(180));
      final refreshing = plugin.submissions.length;
      await finger.moveBy(const Offset(0, -20));
      await tester.pump(const Duration(milliseconds: 16));
      expect(plugin.submissions, hasLength(refreshing));
      expect(pages.androidRendererStatus!['output'], 'cpuTiles');
      plugin.publish = true;
      await pumpUntil(tester, () => gpu.canDisplay);
      await tester.pump();
      expect(
        tester.getTopLeft(surface).dy,
        closeTo(origin.dy + rebased - pages.scrollOffset, .01),
      );
      expect(pages.androidRendererStatus!['output'], 'gpuTexture');

      plugin.publish = false;
      // Release after a stationary sample to settle without starting a fling.
      await tester.pump(const Duration(milliseconds: 150));
      await finger.up();
      await pumpUntil(tester, () => plugin.submissions.length > refreshing);
      expect(gpu.canDisplay, isFalse);
      expect(
        find.byKey(const ValueKey('rhwp-native-texture-cover')),
        findsOneWidget,
      );
      final fallback = find.descendant(
        of: find.byKey(const ValueKey('rhwp-native-texture-cover')),
        matching: find.byType(CustomPaint),
      );
      final position = tester
          .widget<NativeTextureView>(find.byType(NativeTextureView))
          .documentViewport!;
      expect(position.scrollOffset, pages.scrollOffset);
      final sharpPixels = Path();
      final dpr = tester.view.devicePixelRatio;
      expect(
        fallback,
        paints..everything((method, args) {
          if (method == #drawImageRect) {
            final source = args[1] as Rect, destination = args[2] as Rect;
            if (source.width / destination.width >= dpr - .001 &&
                source.height / destination.height >= dpr - .001) {
              sharpPixels.addRect(destination);
            }
          }
          return true;
        }),
      );
      for (final page in position.visiblePages.values) {
        final paper = page.pageBounds.intersect(
          Offset.zero & position.viewport,
        );
        final missing = Path.combine(
          PathOperation.difference,
          Path()..addRect(paper.deflate(.01)),
          sharpPixels,
        );
        expect(
          missing.getBounds().isEmpty,
          isTrue,
          reason:
              'Legacy release replaced sharp document pixels with a preview.',
        );
      }
      plugin.publish = true;
      await pumpUntil(tester, () => gpu.canDisplay);
      expect(tester.getTopLeft(surface), origin);
      expect(plugin.calls.where((call) => call == 'create'), hasLength(1));
    } finally {
      await finish(tester, document, gpu, plugin);
      pages.dispose();
    }
  });

  testWidgets('Android keeps document pixels at the released drag position', (
    tester,
  ) async {
    debugDefaultTargetPlatformOverride = TargetPlatform.android;
    final transport = AndroidTransport(),
        plugin = AndroidPlugin()
          ..frameFreezeSupported = true
          ..install();
    final document = await openDocument(tester, transport);
    final pages = NativePagedViewportController()..setZoom(2);
    final gpu = NativeTextureController(
      document: document,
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
                document: document,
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
      final surface = find.byType(Texture);
      final cover = find.byKey(const ValueKey('rhwp-native-texture-cover'));
      final id = tester.widget<Texture>(surface).textureId;
      final origin = tester.getTopLeft(surface);
      final initial = plugin.submissions.length;
      plugin.publish = false;
      // The GPU can prepare the target even while its CPU edge preview waits.
      transport.gateNextBuffer = true;
      final finger = await tester.startGesture(tester.getCenter(surface));
      await finger.moveBy(const Offset(0, -32));
      await tester.pump(const Duration(milliseconds: 16));
      await finger.moveBy(const Offset(0, -32));
      await tester.pump(const Duration(milliseconds: 16));
      final held = tester.getTopLeft(surface);
      expect(held.dy, closeTo(origin.dy - pages.scrollOffset, .01));
      expect(held.dy, lessThan(origin.dy));
      await tester.pump(const Duration(milliseconds: 150));
      await finger.up();
      await pumpUntil(tester, () => tester.widget<Texture>(surface).freeze);

      // The new Surface buffer can arrive before Dart checks the producer's
      // stamp. Keep the already sampled image at exactly the last finger pose.
      for (final delay in [Duration.zero, const Duration(milliseconds: 300)]) {
        await tester.pump(delay);
        expect(cover, findsNothing, reason: 'Release hid the displayed frame.');
        expect(tester.widget<Texture>(surface).freeze, isTrue);
        expect(tester.getTopLeft(surface), held);
        expect(tester.widget<Texture>(surface).textureId, id);
        expect(pages.androidRendererStatus!['output'], 'gpuTexture');
      }
      for (final gate in transport.bufferGates) {
        if (!gate.isCompleted) gate.complete();
      }
      await pumpUntil(tester, () => plugin.submissions.length > initial);
      plugin.publish = true;
      await pumpUntil(tester, () => gpu.canDisplay);
      await tester.pump();
      expect(cover, findsNothing);
      expect(tester.getTopLeft(surface), origin);
      expect(tester.widget<Texture>(surface).freeze, isFalse);
      expect(tester.widget<Texture>(surface).textureId, id);
      expect(pages.scrollOffset, closeTo(origin.dy - held.dy, .01));
    } finally {
      for (final gate in transport.bufferGates) {
        if (!gate.isCompleted) gate.complete();
      }
      await finish(tester, document, gpu, plugin);
      pages.dispose();
    }
  });

  testWidgets(
    'Android read-only mode keeps the ImageReader surface and resumes navigation',
    (tester) async {
      debugDefaultTargetPlatformOverride = TargetPlatform.android;
      final transport = AndroidTransport(),
          plugin = AndroidPlugin()
            ..frameFreezeSupported = true
            ..install();
      final document = await openDocument(tester, transport);
      final pages = NativePagedViewportController();
      final gpu = NativeTextureController(
        document: document,
        presentation: FakePresentation(),
        platform: NativeTexturePlatform.android,
        pollInterval: const Duration(milliseconds: 10),
      );
      Widget view(bool editable) => MaterialApp(
        home: Center(
          child: SizedBox(
            width: 300,
            height: 180,
            child: NativePagedDocumentView(
              document: document,
              controller: pages,
              gpuController: gpu,
              touchNavigation: true,
              allowLargeDocuments: true,
              editable: editable,
            ),
          ),
        ),
      );
      try {
        await tester.pumpWidget(view(true));
        await pumpUntil(tester, () => gpu.canDisplay);
        final initial = plugin.submissions.length;
        await tester.pumpWidget(view(false));
        await drain(tester);
        expect(plugin.closed, isFalse);
        expect(gpu.canDisplay, isTrue);
        expect(plugin.calls.where((call) => call == 'create'), hasLength(1));
        await tester.dragFrom(
          tester.getCenter(find.byType(NativePagedDocumentView)),
          const Offset(0, -65),
        );
        expect(pages.scrollOffset, greaterThan(0));
        await pumpUntil(
          tester,
          () => gpu.canDisplay && plugin.submissions.length > initial,
        );
        // Each newly visible page supplies at most one bounded edge preview.
        expect(
          transport.regions.map((region) => region['page']).toSet(),
          hasLength(transport.rasterCalls),
        );
        expect(transport.rasterCalls, lessThanOrEqualTo(2));
      } finally {
        await finish(tester, document, gpu, plugin);
        pages.dispose();
      }
    },
  );
}
