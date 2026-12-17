import 'dart:convert';
import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import 'mobile_documents.dart';

class MobilePreferences extends ChangeNotifier {
  MobilePreferences(this._documents);

  final MobileDocuments _documents;
  static const delays = [1, 5, 15, 30, 60];
  ThemeMode theme = ThemeMode.system;
  bool recoveryEnabled = true;
  int idleSeconds = 1;
  bool rememberFonts = true;
  List<String> recentFonts = const [];
  Future<void> _pending = Future.value();
  Future<void> get whenSaved => _pending;
  bool _changed = false;
  bool _disposed = false;

  Future<File> _file() async {
    final base = await _documents.dataDirectory();
    return File('${base.path}/preferences.json');
  }

  Future<void> load() async {
    try {
      final values = jsonDecode(await (await _file()).readAsString());
      if (values is! Map || _changed || _disposed) return;
      theme =
          ThemeMode.values
              .where((mode) => mode.name == values['theme'])
              .firstOrNull ??
          ThemeMode.system;
      recoveryEnabled = values['recovery'] != false;
      final delay = values['idleSeconds'];
      idleSeconds = delay is int && delays.contains(delay) ? delay : 1;
      rememberFonts = values['rememberFonts'] != false;
      final fonts = values['recentFonts'];
      recentFonts = rememberFonts && fonts is List
          ? fonts
                .whereType<String>()
                .where((name) => name.isNotEmpty)
                .toSet()
                .take(8)
                .toList()
          : const [];
      notifyListeners();
    } on FileSystemException {
      // A newly installed app starts with the defaults.
    } on FormatException {
      // Use the defaults if an old preference file cannot be read.
    } on MissingPluginException {
      // The portable host has no app data directory.
    } on PlatformException {
      // The app can still open documents with the default settings.
    }
  }

  Future<void> update({
    ThemeMode? theme,
    bool? recoveryEnabled,
    int? idleSeconds,
    bool? rememberFonts,
    List<String>? recentFonts,
  }) {
    _changed = true;
    this.theme = theme ?? this.theme;
    this.recoveryEnabled = recoveryEnabled ?? this.recoveryEnabled;
    this.idleSeconds = idleSeconds ?? this.idleSeconds;
    this.rememberFonts = rememberFonts ?? this.rememberFonts;
    this.recentFonts = this.rememberFonts
        ? recentFonts ?? this.recentFonts
        : const [];
    notifyListeners();
    final json = jsonEncode({
      'theme': this.theme.name,
      'recovery': this.recoveryEnabled,
      'idleSeconds': this.idleSeconds,
      'rememberFonts': this.rememberFonts,
      'recentFonts': this.recentFonts,
    });
    final write = _pending.then((_) async {
      final file = await _file();
      await file.parent.create(recursive: true);
      final temporary = File('${file.path}.tmp');
      await temporary.writeAsString(json, flush: true);
      await temporary.rename(file.path);
    });
    _pending = write.catchError((Object _) {});
    return write;
  }

  Future<void> useFont(String font) async {
    if (!rememberFonts || recentFonts.firstOrNull == font) return;
    await update(
      recentFonts: [
        font,
        ...recentFonts.where((name) => name != font),
      ].take(8).toList(),
    );
  }

  @override
  void dispose() {
    _disposed = true;
    super.dispose();
  }
}

class MobileSettingsPage extends StatelessWidget {
  const MobileSettingsPage({super.key, required this.preferences});

  final MobilePreferences preferences;

  @override
  Widget build(BuildContext context) => Scaffold(
    appBar: AppBar(title: const Text('설정')),
    body: SafeArea(
      child: ListenableBuilder(
        listenable: preferences,
        builder: (context, _) {
          Future<void> save(Future<void> result) async {
            try {
              await result;
            } catch (error) {
              if (context.mounted) {
                ScaffoldMessenger.of(context).showSnackBar(
                  SnackBar(content: Text('설정을 저장할 수 없습니다. $error')),
                );
              }
            }
          }

          Widget heading(String text) => Padding(
            padding: const EdgeInsets.fromLTRB(16, 20, 16, 4),
            child: Semantics(
              header: true,
              child: Text(text, style: Theme.of(context).textTheme.titleMedium),
            ),
          );

          final modifier = Theme.of(context).platform == TargetPlatform.iOS
              ? '⌘'
              : 'Ctrl';
          return ListView(
            children: [
              heading('일반'),
              ListTile(
                title: const Text('앱 테마'),
                trailing: DropdownButton<ThemeMode>(
                  value: preferences.theme,
                  items: const [
                    DropdownMenuItem(
                      value: ThemeMode.system,
                      child: Text('시스템 설정 따름'),
                    ),
                    DropdownMenuItem(value: ThemeMode.light, child: Text('밝게')),
                    DropdownMenuItem(value: ThemeMode.dark, child: Text('어둡게')),
                  ],
                  onChanged: (value) => save(preferences.update(theme: value)),
                ),
              ),
              heading('파일'),
              SwitchListTile(
                title: const Text('편집이 멈추면 복구 사본 저장'),
                value: preferences.recoveryEnabled,
                onChanged: (value) =>
                    save(preferences.update(recoveryEnabled: value)),
              ),
              ListTile(
                title: const Text('복구 저장 대기 시간'),
                trailing: DropdownButton<int>(
                  value: preferences.idleSeconds,
                  items: [
                    for (final seconds in MobilePreferences.delays)
                      DropdownMenuItem(
                        value: seconds,
                        child: Text('$seconds초'),
                      ),
                  ],
                  onChanged: preferences.recoveryEnabled
                      ? (value) => save(preferences.update(idleSeconds: value))
                      : null,
                ),
              ),
              heading('글꼴'),
              SwitchListTile(
                title: const Text('최근에 사용한 글꼴 표시'),
                subtitle: const Text('글자 서식의 글꼴 목록 맨 위에 표시합니다.'),
                value: preferences.rememberFonts,
                onChanged: (value) =>
                    save(preferences.update(rememberFonts: value)),
              ),
              if (preferences.recentFonts.isNotEmpty)
                ListTile(
                  title: Text(preferences.recentFonts.join(', ')),
                  trailing: IconButton(
                    tooltip: '최근 글꼴 지우기',
                    icon: const Icon(Icons.clear),
                    onPressed: () =>
                        save(preferences.update(recentFonts: const [])),
                  ),
                ),
              heading('단축키'),
              for (final item in {
                '전체 선택': '$modifier + A',
                '복사 / 잘라내기 / 붙여넣기': '$modifier + C / X / V',
                '실행 취소': '$modifier + Z',
                '다시 실행': '$modifier + Shift + Z',
                '선택 영역 확장': 'Shift + 방향키',
              }.entries)
                ListTile(title: Text(item.key), subtitle: Text(item.value)),
            ],
          );
        },
      ),
    ),
  );
}
