// Device qualification: actual bundled Native owner -> Skia Ganesh -> EGL
// SurfaceProducer -> Flutter texture. The GL driver is recorded verbatim;
// software emulator rendering never counts as physical GPU qualification.
import 'dart:convert';
import 'dart:io';
import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:integration_test/integration_test.dart';
import 'package:rhwp_mobile/main.dart';
import 'package:rhwp_mobile/mobile_documents.dart';
import 'package:rhwp_native_reference/rhwp_native_flutter.dart';

part 'document_scroll_checks.dart';

Future<void> waitFor(
  WidgetTester tester,
  bool Function() done, {
  Duration timeout = const Duration(seconds: 90),
}) async {
  final clock = Stopwatch()..start();
  while (!done() && clock.elapsed < timeout) {
    await tester.pump(const Duration(milliseconds: 50));
  }
  expect(done(), isTrue);
}

void main() {
  final binding = IntegrationTestWidgetsFlutterBinding.ensureInitialized();
  testWidgets(
    'bundled Android editor renders an edited document through Skia GLES',
    (tester) async {
      final pages = NativePagedViewportController();
      NativeDocument? document;
      NativeEditorController? editor;
      NativeTextureController? gpu;
      int? lastTextureId;
      const channel = MethodChannel('rhwp_native/texture_android');
      Future<Map<Object?, Object?>> status(int? textureId) async =>
          (await channel.invokeMethod<Map<Object?, Object?>>('status', {
            'textureId': textureId,
          }))!;
      final proof = <String, Object?>{'physicalGpuVerified': false};
      Future<void> waitForPublication(
        String name,
        int expectedRevision,
        NativeTextureController? Function() controller,
      ) async {
        final clock = Stopwatch()..start();
        final phases = <String, int>{};
        var lastPhase = 'waitingForView';
        int? firstCpuPreviewMicros;
        try {
          await waitFor(tester, () {
            final gpu = controller();
            final elapsed = clock.elapsedMicroseconds;
            lastPhase = gpu?.phase.name ?? 'waitingForView';
            phases.putIfAbsent(lastPhase, () => elapsed);
            if (gpu == null) return false;
            lastTextureId = gpu.textureId ?? lastTextureId;
            if (gpu.needsCpuPreview) firstCpuPreviewMicros ??= elapsed;
            return gpu.canDisplay ||
                gpu.needsCpuFallback ||
                gpu.phase == NativeTexturePhase.failed;
          });
        } finally {
          proof[name] = {
            'expectedRevision': expectedRevision,
            'waitMicros': clock.elapsedMicroseconds,
            'lastObservedPhase': lastPhase,
            'phaseFirstObservedMicros': phases,
            'firstCpuPreviewRequestedMicros': firstCpuPreviewMicros,
          };
        }
      }

      try {
        document = await NativeDocument.connect(
          await NativeOwnerTransport.connectBundled(),
        );
        await document.newDocument();
        expect(
          (document.transport.capabilities['gpuGl']! as Map)['available'],
          isTrue,
        );
        final current = document;
        final pageSize = await current.pageSize(0);
        final screen = tester.view.physicalSize / tester.view.devicePixelRatio;
        final fitScale = math.min(1.0, screen.width / pageSize.width);
        pages.setZoom(
          ((screen.height + 160) / (pageSize.height * fitScale)).clamp(
            1.6,
            4.0,
          ),
        );
        await tester.pumpWidget(
          MaterialApp(
            home: Scaffold(
              body: NativePagedDocumentView(
                document: current,
                controller: pages,
                touchNavigation: true,
                allowLargeDocuments: true,
                onControllerChanged: (controller) => editor = controller,
              ),
            ),
          ),
        );
        final viewport = tester.getSize(find.byType(NativePagedDocumentView));
        proof['viewport'] = {
          'logicalWidth': viewport.width,
          'logicalHeight': viewport.height,
          'viewPhysicalWidth': tester.view.physicalSize.width,
          'viewPhysicalHeight': tester.view.physicalSize.height,
          'devicePixelRatio': tester.view.devicePixelRatio,
        };
        await waitForPublication(
          'firstPublication',
          current.info!.revision,
          () {
            final found = find.byType(NativeTextureView);
            if (found.evaluate().isEmpty) return null;
            gpu = tester.widget<NativeTextureView>(found).controller;
            return gpu;
          },
        );
        expect(gpu!.platform, NativeTexturePlatform.android);
        expect(gpu!.canDisplay, isTrue, reason: '${gpu!.diagnostic}');
        final before = await status(gpu!.textureId);
        proof['before'] = before;
        expect(before['nativeGpuActive'], isTrue);
        expect(before['backend'], 'openGlGanesh');
        expect(before['wholeFrameReadbacks'], 0);
        expect(before['wholeFrameCpuUploads'], 0);
        expect(before['glRenderer'], isA<String>());
        expect(before['glVersion'], contains('OpenGL ES'));
        await waitFor(tester, () => editor?.ready == true);
        proof['editSessionAlreadyActive'] = current.info!.editing;
        const insertedText = 'Skia GPU 가속 검사 😀';
        final editClock = Stopwatch()..start();
        await current.request('pasteText', {
          'text': insertedText,
        }, current.info!);
        final nativeEditMicros = editClock.elapsedMicroseconds;
        final revision = current.info!.revision;
        expect(
          revision,
          greaterThan((before['renderedStamp']! as Map)['revision']! as int),
        );
        await waitForPublication('editedPublication', revision, () => gpu);
        expect(gpu!.canDisplay, isTrue, reason: '${gpu!.diagnostic}');
        final after = await status(gpu!.textureId);
        proof['afterEdit'] = after;
        final report = pages.androidRendererStatus!;
        final published = report['lastGpuFrame'] as Map;
        expect(report['output'], 'gpuTexture');
        expect(published['backend'], 'openGlGanesh');
        expect(published['glRenderer'], after['glRenderer']);
        proof['rendererReportVerified'] = true;
        expect((after['renderedStamp']! as Map)['revision'], revision);
        proof['nativeEditMicros'] = nativeEditMicros;
        proof['editToObservedGpuFrameMicros'] = editClock.elapsedMicroseconds;
        expect(after['nativeGpuActive'], isTrue);
        expect(after['wholeFrameReadbacks'], 0);
        expect(after['wholeFrameCpuUploads'], 0);
        expect(
          after['framesSubmitted']! as num,
          greaterThan(before['framesSubmitted']! as num),
        );
        final reply = await current.request('imeEditContext');
        final input = NativeImeSnapshot(
          Map<String, Object?>.from(reply['context']! as Map),
        );
        expect(input.expected['revision'], revision);
        expect(input.value.text, insertedText);
        expect(
          input.value.selection,
          TextSelection.collapsed(offset: insertedText.length),
        );
        expect(current.info!.isDirty, isTrue);
        proof['insertedTextVerified'] = true;
        await binding.convertFlutterSurfaceToImage();
        await tester.pump();
        await binding.takeScreenshot('android-skia-gpu-edited');

        // Measure the actual Flutter texture while the pointer is still down.
        // Keep the text in view while releasing at a nonzero displacement.
        final texture = find.byType(Texture);
        final body = find.byType(NativeEditorView);
        expect(texture, findsOneWidget);
        expect(pages.maxScrollExtent - pages.scrollOffset, greaterThan(48));
        final originalScroll = pages.scrollOffset;
        final origin = tester.getTopLeft(texture);
        final finger = await tester.startGesture(tester.getCenter(body));
        late double scrollDelta;
        late Offset releasedOrigin;
        late double releasedScroll;
        try {
          await finger.moveBy(const Offset(0, -32));
          await tester.pump();
          await finger.moveBy(const Offset(0, -48));
          await tester.pump();
          scrollDelta = pages.scrollOffset - originalScroll;
          expect(scrollDelta, greaterThan(0));
          final textureDelta = tester.getTopLeft(texture).dy - origin.dy;
          expect(textureDelta, closeTo(-scrollDelta, 1));
          final moving = await status(gpu!.textureId);
          final submitted =
              (moving['framesSubmitted'] as int) -
              (after['framesSubmitted'] as int);
          final accepted =
              (moving['acceptedSerial'] as int) -
              (after['acceptedSerial'] as int);
          expect(submitted, 0);
          expect(accepted, 0);
          proof['drag'] = {
            'scrollDelta': scrollDelta,
            'textureDelta': textureDelta,
            'framesSubmittedDuringDrag': submitted,
            'framesAcceptedDuringDrag': accepted,
          };
          await finger.moveBy(Offset(0, scrollDelta - 24));
          await tester.pump();
          releasedOrigin = tester.getTopLeft(texture);
          releasedScroll = pages.scrollOffset;
          expect(releasedScroll - originalScroll, closeTo(24, 1));
          await binding.takeScreenshot('android-skia-drag-held');
        } finally {
          await finger.up();
        }
        final cover = find.byKey(const ValueKey('rhwp-native-texture-cover'));
        final textureId = tester.widget<Texture>(texture).textureId;
        final oldFrame = after['framesSubmitted'] as int;
        final canFreeze = after['frameFreezeSupported'];
        expect(canFreeze, isA<bool>());
        final release = <String, Object?>{
          'scrollDelta': releasedScroll - originalScroll,
          'frameFreezeSupported': canFreeze,
          'replacementObserved': false,
        };
        proof['release'] = release;
        Future<Map<String, Object?>> captureRelease(String name) async {
          final sample = <String, Object?>{
            'screenshot': name,
            'framesBefore': gpu!.androidPublishedFrame['framesSubmitted'],
            'phaseBefore': gpu!.phase.name,
            'coverBefore': cover.evaluate().isNotEmpty,
            'textureFrozenBefore': tester.widget<Texture>(texture).freeze,
          };
          await binding.takeScreenshot(name);
          sample['framesAfter'] = gpu!.androidPublishedFrame['framesSubmitted'];
          sample['phaseAfter'] = gpu!.phase.name;
          return sample;
        }

        var retainedSamples = 0;
        var coveredSamples = 0;
        final settleClock = Stopwatch()..start();
        while (settleClock.elapsed < const Duration(seconds: 90)) {
          await tester.pump(const Duration(milliseconds: 50));
          if (!release.containsKey('capture')) {
            final sample = await captureRelease('android-skia-drag-released');
            release['capture'] = sample;
            if (sample['phaseBefore'] == 'pending') {
              release['pendingCapture'] = sample;
            }
          }
          if (!release.containsKey('pendingCapture') &&
              gpu!.phase == NativeTexturePhase.pending) {
            release['pendingCapture'] = await captureRelease(
              'android-skia-drag-pending',
            );
          }
          final published =
              gpu!.androidPublishedFrame['framesSubmitted'] as int?;
          expect(texture, findsOneWidget);
          if (gpu!.canDisplay && published != null && published > oldFrame) {
            expect(cover, findsNothing);
            break;
          }
          if (cover.evaluate().isNotEmpty) {
            // Legacy SurfaceTexture cannot freeze its producer. Its complete
            // current document preview must cover the swap at the same pose.
            expect(canFreeze, isFalse);
            final view = tester.widget<NativeTextureView>(
              find.byType(NativeTextureView),
            );
            expect(view.hasCurrentCpuCover, isTrue);
            expect(pages.scrollOffset, closeTo(releasedScroll, 1));
            coveredSamples++;
            continue;
          }
          expect(tester.widget<Texture>(texture).textureId, textureId);
          expect(
            (tester.getTopLeft(texture) - releasedOrigin).distance,
            lessThan(1),
          );
          expect(pages.androidRendererStatus?['output'], 'gpuTexture');
          retainedSamples++;
        }
        expect(gpu!.canDisplay, isTrue);
        expect(
          gpu!.androidPublishedFrame['framesSubmitted'],
          greaterThan(oldFrame),
        );
        expect(pages.scrollOffset, closeTo(releasedScroll, 1));
        release.addAll({
          'retainedSamples': retainedSamples,
          'coveredSamples': coveredSamples,
          'replacementObserved': true,
        });

        // Tap inside the text so an ignored event cannot pass with the
        // insertion caret that is already at the end of the paragraph.
        final inside = {
          ...Map<String, Object?>.from(
            current.info!.selection!['focus'] as Map,
          ),
          'scalarOffset': 2,
        };
        final caret =
            (await current.request('caretRect', {'position': inside}))['caret']
                as Map;
        final page = tester.widget<NativeEditorView>(body).pageViewports![0]!;
        final local = page.caret(caret).centerLeft;
        final native = page.toNative(local);
        final hit = await current.request('hitTest', {
          'page': 0,
          'x': native.dx,
          'y': native.dy,
        }, current.info!);
        final target = (hit['hit']! as Map)['position'] as Map;
        final offset = target['scalarOffset'] as int;
        // The first four characters are ASCII; their scalar and UTF-16 offsets match.
        expect(offset, inInclusiveRange(1, 3));
        expect(gpu!.canDisplay, isTrue);
        expect(find.byType(Texture), findsOneWidget);
        final tap = tester.getTopLeft(body) + local;
        expect(tester.getRect(body).contains(tap), isTrue);
        await tester.tapAt(tap);
        await waitFor(tester, () {
          final focus = current.info!.selection?['focus'] as Map?;
          return focus?['scalarOffset'] == offset && editor!.pending == 0;
        });
        expect(current.info!.selection!['anchor'], target);
        expect(current.info!.selection!['focus'], target);
        expect(
          editor!.value.selection,
          TextSelection.collapsed(offset: offset),
        );
        proof['bodyTouchCaretVerified'] = true;
        final initialZoom = pages.zoom;
        final width =
            tester.getTopRight(texture).dx - tester.getTopLeft(texture).dx;
        final beforePinch = await status(gpu!.textureId);
        final center = tester.getCenter(body);
        final left = await tester.startGesture(center - const Offset(48, 0));
        final right = await tester.startGesture(center + const Offset(48, 0));
        try {
          Future<double> checkSpan(double halfSpan) async {
            await left.moveTo(center - Offset(halfSpan, 0));
            await right.moveTo(center + Offset(halfSpan, 0));
            await tester.pump();
            expect(texture, findsOneWidget);
            expect(cover, findsNothing);
            final ratio = pages.zoom / initialZoom;
            final transformedWidth =
                tester.getTopRight(texture).dx - tester.getTopLeft(texture).dx;
            expect(transformedWidth, closeTo(width * ratio, 1));
            return ratio;
          }

          // Cross gesture slop, then sample motion in both directions.
          await left.moveBy(const Offset(-14, 0));
          await right.moveBy(const Offset(14, 0));
          await tester.pump();
          final contracted = await checkSpan(38);
          final zoomIn = await checkSpan(84);
          final zoomOut = await checkSpan(40);
          expect(zoomIn, greaterThan(contracted + .1));
          expect(zoomOut, lessThan(zoomIn - .1));
          final moving = await status(gpu!.textureId);
          final submitted =
              (moving['framesSubmitted'] as int) -
              (beforePinch['framesSubmitted'] as int);
          final accepted =
              (moving['acceptedSerial'] as int) -
              (beforePinch['acceptedSerial'] as int);
          expect(submitted, 0);
          expect(accepted, 0);
          proof['pinch'] = {
            'zoomInRatio': zoomIn,
            'zoomOutRatio': zoomOut,
            'framesSubmittedDuringPinch': submitted,
            'framesAcceptedDuringPinch': accepted,
          };
        } finally {
          await right.up();
          await left.up();
        }
        await tester.pump();
        await waitFor(tester, () {
          final posted = gpu!.androidPublishedFrame['framesSubmitted'];
          return gpu!.canDisplay &&
              posted is int &&
              posted > (beforePinch['framesSubmitted'] as int);
        });
        proof['pinchReleasePublished'] = true;
        proof['passed'] = true;
      } finally {
        if (gpu != null) {
          proof['phase'] = gpu!.phase.name;
          proof['diagnostic'] = gpu!.diagnostic?.toString();
          final id = gpu!.textureId ?? lastTextureId;
          if (proof['passed'] != true && id != null) {
            try {
              proof['lastNativeStatus'] = await status(id)
                  .timeout(const Duration(seconds: 1));
            } on Object catch (error) {
              proof['lastNativeStatusError'] = error.runtimeType.toString();
            }
          }
          final closing = gpu!.close();
          await waitFor(tester, () => gpu!.phase == NativeTexturePhase.closed);
          await closing;
        }
        await tester.pumpWidget(const SizedBox.shrink());
        await tester.pump();
        pages.dispose();
        await document?.dispose();
        binding.reportData = {...?binding.reportData, 'androidGpu': proof};
        // A bounded, machine-readable receipt survives both flutter drive and
        // on-device log collection without writing user document content.
        // ignore: avoid_print
        print('RHWP_ANDROID_GPU_PROOF ${jsonEncode(proof)}');
      }
    },
    timeout: const Timeout(Duration(minutes: 8)),
    skip: !Platform.isAndroid,
  );
  testWidgets(
    'activating the editor keeps text sharp and document chrome follows a held scroll',
    (tester) => _checkDocumentScroll(tester, binding),
    timeout: const Timeout(Duration(minutes: 8)),
  );
}
