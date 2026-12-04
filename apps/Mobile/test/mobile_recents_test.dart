import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_mobile/mobile_recents.dart';

void main() {
  test(
    'recents retain ten unique documents and remove only import copies',
    () async {
      final directory = await Directory.systemTemp.createTemp(
        'rhwp-recent-test-',
      );
      addTearDown(() => directory.delete(recursive: true));
      final source = await File('${directory.path}/temporary')
          .writeAsString('import');
      final library = await Directory('${directory.path}/rhwp-documents')
          .create();
      final saved = await File('${library.path}/편집본.hwpx')
          .writeAsString('saved');
      final store = MobileRecentDocuments(directory);

      final original = (await store.remember(
        source.path,
        '가져온 문서.hwp',
        staged: true,
      )).single;
      expect(original.imported, isTrue);
      expect(await File(original.path(directory)).readAsString(), 'import');
      await store.remember(saved.path, '편집본.hwpx', staged: false);
      final reopened = await store.remember(
        source.path,
        '가져온 문서.hwp',
        staged: true,
      );
      expect(reopened.map((entry) => entry.name), ['가져온 문서.hwp', '편집본.hwpx']);
      await source.delete();
      final recent = await MobileRecentDocuments(directory).read();
      expect(recent.first.path(directory), original.path(directory));
      await store.remember(
        recent.first.path(directory),
        recent.first.name,
        staged: false,
      );
      await store.remove(recent.last);
      expect(await saved.exists(), isTrue);
      await store.remove(recent.first);
      expect(await File(original.path(directory)).exists(), isFalse);

      for (var index = 0; index < 11; index++) {
        await source.writeAsString('version $index');
        await store.remember(source.path, '문서.hwpx', staged: true);
      }
      final capped = await store.read();
      expect(capped, hasLength(10));
      expect(
        await File(capped.first.path(directory)).readAsString(),
        'version 10',
      );
      expect(
        await Directory('${directory.path}/rhwp-recent').list().length,
        11,
      );
    },
  );
}
