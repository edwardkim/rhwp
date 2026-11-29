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
    'assets/rhwp-logo.png',
    height: size,
    width: size,
    excludeFromSemantics: true,
  );
}

Future<void> showMobileAbout(BuildContext context, MobileDocuments documents) {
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
