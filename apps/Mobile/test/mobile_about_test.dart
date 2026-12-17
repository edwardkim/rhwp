import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_mobile/main.dart';
import 'package:rhwp_mobile/mobile_about.dart';
import 'package:rhwp_mobile/mobile_documents.dart';

void main() {
  testWidgets('home and information use the RHWP logo and installed version', (
    tester,
  ) async {
    const channel = MethodChannel('kr.rhwp.mobile/documents');
    final messenger =
        TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger;
    messenger.setMockMethodCallHandler(channel, (call) async {
      if (call.method == 'appVersion') {
        return {'version': '2.9.7', 'build': '436'};
      }
      return null;
    });
    addTearDown(() => messenger.setMockMethodCallHandler(channel, null));
    await tester.pumpWidget(const MobileApp());
    await tester.pump();
    expect(find.byType(RhwpLogo), findsOneWidget);
    await tester.tap(find.byTooltip('파일'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('앱 정보'));
    await tester.pumpAndSettle();
    expect(find.byType(RhwpLogo), findsOneWidget);
    expect(find.text('2.9.7 (436)'), findsOneWidget);
    expect(find.text('문서 렌더링'), findsNothing);
    expect(find.text('MIT · © 2025–2026 Edward Kim'), findsOneWidget);
    await tester.tap(find.text('오픈 소스 라이선스'));
    await tester.pumpAndSettle();
    expect(find.byType(LicensePage), findsOneWidget);
  });

  testWidgets(
    'copies current CPU fallback and labels the previous GPU driver',
    (tester) async {
      const channel = MethodChannel('kr.rhwp.mobile/documents');
      final messenger =
          TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger;
      String? copied;
      messenger.setMockMethodCallHandler(channel, (call) async {
        if (call.method == 'setClipboard') {
          copied = (call.arguments as Map)['plain'] as String;
        }
        return null;
      });
      addTearDown(() => messenger.setMockMethodCallHandler(channel, null));
      const report = {
        'output': 'cpuTiles',
        'phase': 'fallback',
        'reason': 'deviceLost',
        'width': 2560,
        'height': 1500,
        'dpr': 2.0,
        'lastGpuFrame': {'backend': 'openGlGanesh', 'glRenderer': 'Test GL'},
      };
      await tester.pumpWidget(
        MaterialApp(
          home: Builder(
            builder: (context) => TextButton(
              onPressed: () => showMobileAbout(
                context,
                const MobileDocuments(),
                renderer: report,
              ),
              child: const Text('열기'),
            ),
          ),
        ),
      );
      await tester.tap(find.text('열기'));
      await tester.pumpAndSettle();
      expect(find.textContaining('CPU 렌더링 · 타일'), findsOneWidget);
      expect(find.textContaining('마지막 GPU 프레임 · Test GL'), findsOneWidget);
      await tester.tap(find.byTooltip('렌더링 정보 복사'));
      await tester.pumpAndSettle();
      expect(jsonDecode(copied!), report);
    },
  );
}
