import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_native_reference/rhwp_native_flutter.dart';

import 'native_android_gpu_view_test.dart'
    show AndroidPlugin, AndroidTransport, finish;
import 'native_caret_follow_test.dart' show openDocument;
import 'native_document_view_test.dart' show pumpUntil;
import 'support/fake_gpu_presentation.dart';

class _DriverPlugin extends AndroidPlugin {
  @override
  Map<String, Object?> status() => {
    ...super.status(),
    'backend': 'openGlGanesh',
    'glRenderer': 'Test GL driver',
    'softwareRenderer': false,
  };
}

void main() {
  testWidgets('report follows the displayed renderer after Android fallback', (
    tester,
  ) async {
    debugDefaultTargetPlatformOverride = TargetPlatform.android;
    final plugin = _DriverPlugin()..install();
    final document = await openDocument(tester, AndroidTransport());
    final pages = NativePagedViewportController();
    final gpu = NativeTextureController(
      document: document,
      presentation: FakePresentation(),
      platform: NativeTexturePlatform.android,
    );
    try {
      expect(pages.androidRendererStatus, isNull);
      await tester.pumpWidget(
        MaterialApp(
          home: NativePagedDocumentView(
            document: document,
            controller: pages,
            gpuController: gpu,
            touchNavigation: true,
          ),
        ),
      );
      await pumpUntil(tester, () => gpu.canDisplay);
      final active = pages.androidRendererStatus!;
      expect(active['output'], 'gpuTexture');
      expect(active['phase'], 'visible');
      expect(active['width'], greaterThan(0));
      expect(active['height'], greaterThan(0));
      expect((active['lastGpuFrame'] as Map)['glRenderer'], 'Test GL driver');
      expect(active.containsKey('reason'), isFalse);

      plugin.statusError = 'deviceLost';
      await pumpUntil(tester, () => gpu.needsCpuFallback);
      final fallback = pages.androidRendererStatus!;
      expect(fallback['output'], 'cpuTiles');
      expect(fallback['reason'], contains('deviceLost'));
      expect(fallback['lastGpuFrame'], active['lastGpuFrame']);
    } finally {
      plugin.statusError = null;
      await finish(tester, document, gpu, plugin);
      expect(pages.androidRendererStatus, isNull);
      pages.dispose();
    }
  });
}
