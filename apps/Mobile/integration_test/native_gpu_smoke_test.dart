// Device qualification: actual bundled Native owner -> Skia Ganesh -> EGL
// SurfaceProducer -> Flutter texture. The GL driver is recorded verbatim;
// software emulator rendering never counts as physical GPU qualification.
import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:integration_test/integration_test.dart';
import 'package:rhwp_native_reference/rhwp_native_flutter.dart';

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
        await tester.pumpWidget(
          MaterialApp(
            home: Scaffold(
              body: NativePagedDocumentView(
                document: current,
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
        final hit = await current.request('hitTest', {
          'page': 0,
          'x': 100.0,
          'y': 100.0,
        }, current.info!);
        final position = Map<String, Object?>.from(
          (hit['hit']! as Map)['position']! as Map,
        );
        proof['editSessionAlreadyActive'] = current.info!.editing;
        await editor!.point(0, 100.0, 100.0);
        expect(current.info!.selection?['anchor'], position);
        expect(current.info!.selection?['focus'], position);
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
        await document?.dispose();
        binding.reportData = {...?binding.reportData, 'androidGpu': proof};
        // A bounded, machine-readable receipt survives both flutter drive and
        // on-device log collection without writing user document content.
        // ignore: avoid_print
        print('RHWP_ANDROID_GPU_PROOF ${jsonEncode(proof)}');
      }
    },
    timeout: const Timeout(Duration(minutes: 8)),
  );
}
