import 'dart:convert';
import 'dart:io';

import 'package:integration_test/integration_test_driver_extended.dart';

Future<void> main() async {
  final output = Directory(
    Platform.environment['RHWP_GPU_TEST_OUTPUT'] ?? 'build/android-gpu-proof',
  );
  await output.create(recursive: true);
  await integrationDriver(
    writeResponseOnFailure: true,
    onScreenshot: (name, bytes, [arguments]) async {
      if (!RegExp(r'^[a-zA-Z0-9_-]+$').hasMatch(name)) return false;
      await File('${output.path}/$name.png').writeAsBytes(bytes, flush: true);
      return true;
    },
    responseDataCallback: (data) async {
      if (data?['documentUi'] case final Map report) {
        await File('${output.path}/document-ui.json').writeAsString(
          const JsonEncoder.withIndent('  ').convert(report),
          flush: true,
        );
      }
      final gpu = data?['androidGpu'];
      await File('${output.path}/gpu-integration.json').writeAsString(
        const JsonEncoder.withIndent('  ').convert({'androidGpu': gpu}),
        flush: true,
      );
      final expected = Platform.environment['RHWP_EXPECT_GL_RENDERER']?.trim();
      if (expected == null || expected.isEmpty) return;
      final after = gpu is Map && gpu['passed'] == true
          ? gpu['afterEdit']
          : null;
      if (after is! Map ||
          after['softwareRenderer'] != false ||
          after['glRenderer'] is! String ||
          !(after['glRenderer'] as String).toLowerCase().contains(
            expected.toLowerCase(),
          )) {
        throw StateError(
          'Expected a hardware GL renderer matching "$expected". See gpu-integration.json.',
        );
      }
    },
  );
}
