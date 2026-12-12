import 'dart:convert';

import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import 'mobile_documents.dart';

void registerRhwpLicense() {
  LicenseRegistry.addLicense(() async* {
    final text = await rootBundle.loadString('assets/LICENSE.rhwp.txt');
    yield LicenseEntryWithLineBreaks(['RHWP'], text);
  });
}

class RhwpLogo extends StatelessWidget {
  const RhwpLogo({super.key, required this.size});

  final double size;

  @override
  Widget build(BuildContext context) => Image.asset(
    'assets/rhwp-logo.webp',
    height: size,
    width: size,
    excludeFromSemantics: true,
  );
}

Future<void> showMobileAbout(
  BuildContext context,
  MobileDocuments documents, {
  Map<String, Object?>? renderer,
}) {
  final version = documents.appVersion();
  return Navigator.of(context).push<void>(
    MaterialPageRoute(
      builder: (context) => Scaffold(
        appBar: AppBar(title: const Text('앱 정보')),
        body: SafeArea(
          child: ListView(
            padding: const EdgeInsets.all(24),
            children: [
              const Center(child: RhwpLogo(size: 96)),
              const SizedBox(height: 16),
              Text(
                'RHWP',
                style: Theme.of(context).textTheme.headlineMedium,
                textAlign: TextAlign.center,
              ),
              const SizedBox(height: 8),
              const Text('HWP·HWPX 문서 편집기', textAlign: TextAlign.center),
              const SizedBox(height: 24),
              if (renderer != null)
                _DocumentRenderer(report: renderer, documents: documents),
              FutureBuilder<String?>(
                future: version,
                builder: (context, snapshot) => Column(
                  children: [
                    if (snapshot.hasData)
                      ListTile(
                        title: const Text('버전'),
                        subtitle: Text(snapshot.data!),
                      ),
                    const ListTile(
                      title: Text('라이선스'),
                      subtitle: Text('MIT · © 2025–2026 Edward Kim'),
                    ),
                    ListTile(
                      title: const Text('오픈 소스 라이선스'),
                      trailing: const Icon(Icons.chevron_right),
                      onTap: () => showLicensePage(
                        context: context,
                        applicationName: 'RHWP',
                        applicationVersion: snapshot.data,
                        applicationIcon: const RhwpLogo(size: 48),
                      ),
                    ),
                  ],
                ),
              ),
            ],
          ),
        ),
      ),
    ),
  );
}

class _DocumentRenderer extends StatelessWidget {
  const _DocumentRenderer({required this.report, required this.documents});

  final Map<String, Object?> report;
  final MobileDocuments documents;

  @override
  Widget build(BuildContext context) {
    final frame = report['lastGpuFrame'] as Map?;
    final gpuSurface =
        report['output'] == 'gpuTexture' || report['output'] == 'metalView';
    final label = switch (report['output']) {
      'gpuTexture' when frame?['softwareRenderer'] == true =>
        'OpenGL ES · 소프트웨어 드라이버',
      'gpuTexture' => 'GPU 텍스처 · OpenGL ES',
      'cpuSurface' => 'CPU 렌더링 · Android Surface',
      'metalView' => 'GPU 렌더링 · Metal',
      'cpuTiles' => 'CPU 렌더링 · 타일',
      _ => '문서 표시 실패',
    };
    final reason = report['reason'];
    final driver = frame?['metalDevice'] ?? frame?['glRenderer'];
    return ListTile(
      title: const Text('문서 렌더링'),
      subtitle: Text(
        [
          label,
          if (!gpuSurface && report['phase'] == 'initializing') 'GPU 초기화 중',
          if (!gpuSurface && report['phase'] == 'pending') 'GPU 프레임 대기 중',
          if (frame?['simulator'] == true) 'iOS 시뮬레이터',
          if (driver != null) gpuSurface ? '$driver' : '마지막 GPU 프레임 · $driver',
          if (report['width'] != null)
            '${report['width']} × ${report['height']} px · DPR ${report['dpr']}',
          if (reason != null) '$reason',
        ].join('\n'),
      ),
      trailing: IconButton(
        tooltip: '렌더링 정보 복사',
        icon: const Icon(Icons.copy_outlined),
        onPressed: () async {
          try {
            await documents.writeClipboard(
              const JsonEncoder.withIndent('  ').convert(report),
              null,
            );
          } catch (_) {
            if (context.mounted) {
              ScaffoldMessenger.of(context).showSnackBar(
                const SnackBar(content: Text('렌더링 정보를 복사할 수 없습니다.')),
              );
            }
            return;
          }
          if (context.mounted) {
            ScaffoldMessenger.of(context)
                .showSnackBar(const SnackBar(content: Text('렌더링 정보를 복사했습니다.')));
          }
        },
      ),
    );
  }
}
