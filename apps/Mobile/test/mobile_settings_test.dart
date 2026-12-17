import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_mobile/main.dart';
import 'package:rhwp_mobile/mobile_documents.dart';
import 'package:rhwp_mobile/mobile_settings.dart';

class _Documents extends MobileDocuments {
  _Documents(this.directory);
  final Directory directory;

  @override
  Future<Directory> dataDirectory() async => directory;

  @override
  Future<({String path, String name})?> takePending() async => null;

  @override
  void watchOpenRequests(void Function()? onAvailable) {}
}

void main() {
  test('preferences survive a restart and consecutive changes retain the last value', () async {
    final directory = await Directory.systemTemp.createTemp('rhwp-settings-');
    addTearDown(() => directory.delete(recursive: true));
    final documents = _Documents(directory);
    final prefs = MobilePreferences(documents);
    await prefs.load();
    expect(prefs.theme, ThemeMode.system);
    expect(prefs.idleSeconds, 1);
    final first = prefs.update(
      theme: ThemeMode.dark,
      recoveryEnabled: false,
      idleSeconds: 15,
    );
    final second = prefs.useFont('A');
    final third = prefs.useFont('B');
    await Future.wait([first, second, third]);
    final reopened = MobilePreferences(documents);
    await reopened.load();
    expect(reopened.theme, ThemeMode.dark);
    expect(reopened.recoveryEnabled, isFalse);
    expect(reopened.idleSeconds, 15);
    expect(reopened.recentFonts, ['B', 'A']);
    await reopened.update(rememberFonts: false);
    await reopened.useFont('A');
    final cleared = MobilePreferences(documents);
    await cleared.load();
    expect(cleared.rememberFonts, isFalse);
    expect(cleared.recentFonts, isEmpty);
  });

  testWidgets(
    'home settings apply the selected palette and disable the recovery interval',
    (tester) async {
      final directory = (await tester.runAsync(
        () => Directory.systemTemp.createTemp('rhwp-theme-'),
      ))!;
      addTearDown(() => directory.delete(recursive: true));
      await tester.pumpWidget(MobileApp(documents: _Documents(directory)));
      await tester.pump();
      await tester.tap(find.byTooltip('파일'));
      await tester.pumpAndSettle();
      await tester.tap(find.text('설정'));
      await tester.pumpAndSettle();
      await tester.tap(find.byType(DropdownButton<ThemeMode>));
      await tester.pumpAndSettle();
      await tester.tap(find.text('어둡게').last);
      await tester.pumpAndSettle();
      expect(
        Theme.of(tester.element(find.text('앱 테마'))).brightness,
        Brightness.dark,
      );
      await tester.tap(find.text('편집이 멈추면 복구 사본 저장'));
      await tester.pumpAndSettle();
      expect(
        tester
            .widget<DropdownButton<int>>(find.byType(DropdownButton<int>))
            .onChanged,
        isNull,
      );
      final prefs = tester
          .widget<MobileSettingsPage>(find.byType(MobileSettingsPage))
          .preferences;
      var saved = false;
      prefs.whenSaved.then((_) => saved = true);
      for (var i = 0; !saved && i < 100; i++) {
        await tester.runAsync(
          () => Future<void>.delayed(const Duration(milliseconds: 5)),
        );
        await tester.pump();
      }
      expect(saved, isTrue);
      await tester.pumpWidget(const SizedBox.shrink());
    },
  );
}
