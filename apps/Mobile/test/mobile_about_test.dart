import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_mobile/main.dart';
import 'package:rhwp_mobile/mobile_about.dart';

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
    expect(find.text('MIT · © 2025–2026 Edward Kim'), findsOneWidget);
    await tester.tap(find.text('오픈 소스 라이선스'));
    await tester.pumpAndSettle();
    expect(find.byType(LicensePage), findsOneWidget);
  });
}
