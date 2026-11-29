import 'dart:convert';
import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_mobile/mobile_documents.dart';
import 'package:rhwp_mobile/mobile_object_properties.dart';
import 'package:rhwp_native_reference/rhwp_native.dart';

const _owner = String.fromEnvironment('RHWP_OWNER_LIBRARY');
const _native = String.fromEnvironment('RHWP_NATIVE_LIBRARY');
const _png =
    'iVBORw0KGgoAAAANSUhEUgAAAAQAAAACCAIAAADwyuo0AAAAEklEQVR42mN86KbMAANMDEgAAB/8AU6Xru/FAAAAAElFTkSuQmCC';

class _ImagePicker extends MobileDocuments {
  _ImagePicker(this.file);
  final File file;

  @override
  Future<({String path, String name})?> pickImage() async =>
      (path: file.path, name: '그림.png');
}

Future<void> _waitFor(WidgetTester tester, bool Function() ready) async {
  for (var attempt = 0; attempt < 300 && !ready(); attempt++) {
    await tester.pump(const Duration(milliseconds: 16));
    await tester.runAsync(
      () => Future<void>.delayed(const Duration(milliseconds: 8)),
    );
  }
  expect(ready(), isTrue);
}

Future<void> _beginAtPageStart(NativeDocument document) async {
  final current = await document.refreshInfo();
  final reply = await document.request('pageSetup', {'page': 0}, current);
  final start = (reply['pageSetup'] as Map)['startPosition'] as Map;
  await document.request('beginEdit', {
    'selection': {'anchor': start, 'focus': start},
  }, current);
}

void main() {
  testWidgets('system image copy is inserted, resized and saved by Native', (
    tester,
  ) async {
    final environment = (await tester.runAsync(() async {
      final directory = await Directory.systemTemp.createTemp('rhwp-picture-');
      final image = await File('${directory.path}/picked.png')
          .writeAsBytes(base64Decode(_png));
      final transport = await NativeOwnerTransport.connect(
        dispatcherLibrary: _owner,
        nativeLibrary: _native,
      );
      final document = await NativeDocument.connect(transport);
      await document.newDocument();
      await _beginAtPageStart(document);
      return (directory: directory, image: image, document: document);
    }))!;
    final document = environment.document;
    final documents = _ImagePicker(environment.image);

    var finished = false;
    Object? failure;
    void run(Future<void> operation) {
      finished = false;
      failure = null;
      operation.then<void>(
        (_) {
          finished = true;
        },
        onError: (Object error) {
          failure = error;
          finished = true;
        },
      );
    }

    MobilePicturePoint? point;
    Map? address;
    final initial = document.info!.revision;
    try {
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: Builder(
              builder: (context) => Column(
                children: [
                  TextButton(
                    onPressed: () =>
                        run(insertMobilePicture(context, document, documents)),
                    child: const Text('그림 넣기'),
                  ),
                  TextButton(
                    onPressed: () =>
                        run(editMobilePicture(context, document, point!)),
                    child: const Text('그림 편집'),
                  ),
                ],
              ),
            ),
          ),
        ),
      );
      await tester.tap(find.text('그림 넣기'));
      await _waitFor(tester, () => finished);
      expect(failure, isNull);
      expect(document.info!.revision, greaterThan(initial));
      await tester.runAsync(() async {
        expect(await environment.image.exists(), isFalse);
        final checkpoint = await document.refreshInfo();
        for (var control = 0; control < 8; control++) {
          final reply = await document.request('pictureObject', {
            'page': 0,
            'address': {'section': 0, 'paragraph': 0, 'control': control},
          }, checkpoint);
          final picture = reply['picture'] as Map?;
          if (picture == null) continue;
          final bounds = picture['bounds'] as Map;
          point = MobilePicturePoint(
            0,
            (bounds['x'] as num).toDouble() + (bounds['width'] as num) / 2,
            (bounds['y'] as num).toDouble() + (bounds['height'] as num) / 2,
          );
          address = picture['address'] as Map;
          break;
        }
        expect(point, isNotNull);
      });

      await tester.tap(find.text('그림 편집'));
      await _waitFor(tester, () => find.text('그림 속성').evaluate().isNotEmpty);
      await tester.pumpAndSettle();
      await tester.enterText(find.byType(TextFormField).first, '20');
      await tester.tap(find.text('적용'));
      await _waitFor(tester, () => finished);
      expect(failure, isNull);
      expect(document.info!.revision, greaterThan(initial + 1));
      await tester.runAsync(() async {
        final prepared = await document.prepareSave('hwpx');
        await document.cancelSave(prepared);
        await document.openBytes(prepared.bytes);
        final current = await document.refreshInfo();
        final reply = await document.request('pictureObject', {
          'page': 0,
          'address': address,
        }, current);
        final properties = ((reply['picture'] as Map)['properties'] as Map);
        expect(properties['width'], closeTo(20 * 7200 / 25.4, 1));
        expect(properties['height'], closeTo(10 * 7200 / 25.4, 1));
      });
    } finally {
      await tester.pumpWidget(const SizedBox.shrink());
      var disposed = false;
      document.dispose().then<void>((_) {
        disposed = true;
      });
      await _waitFor(tester, () => disposed);
      await tester.runAsync(() async {
        await environment.directory.delete(recursive: true);
      });
    }
  }, skip: _owner.isEmpty || _native.isEmpty);

  testWidgets('table spacing and repeated header persist in an HWPX file', (
    tester,
  ) async {
    final document = (await tester.runAsync(() async {
      final transport = await NativeOwnerTransport.connect(
        dispatcherLibrary: _owner,
        nativeLibrary: _native,
      );
      final document = await NativeDocument.connect(transport);
      await document.newDocument();
      await _beginAtPageStart(document);
      await document.request('executeCommand', {
        'command': {'command': 'createTable', 'rows': 2, 'columns': 2},
      });
      return document;
    }))!;
    final initial = document.info!;
    final focus = initial.selection!['focus'];
    var finished = false;
    Object? failure;
    try {
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: Builder(
              builder: (context) => TextButton(
                onPressed: () {
                  editMobileTable(context, document, page: 0).then<void>(
                    (_) {
                      finished = true;
                    },
                    onError: (Object error) {
                      failure = error;
                      finished = true;
                    },
                  );
                },
                child: const Text('표 편집'),
              ),
            ),
          ),
        ),
      );
      await tester.tap(find.text('표 편집'));
      final controls = find.text('셀 간격, 여백 및 쪽 나눔');
      await _waitFor(tester, () => controls.evaluate().isNotEmpty || finished);
      expect(failure, isNull);
      await tester.pumpAndSettle();
      await tester.tap(controls);
      await tester.pumpAndSettle();
      final spacing = find.widgetWithText(TextFormField, '셀 간격 (mm)');
      await tester.enterText(spacing, '1.25');
      await tester.tap(find.byType(SwitchListTile));
      await tester.tap(find.text('적용'));
      await _waitFor(tester, () => finished);
      expect(failure, isNull);
      expect(document.info!.revision, greaterThan(initial.revision));
      await tester.runAsync(() async {
        final prepared = await document.prepareSave('hwpx');
        await document.cancelSave(prepared);
        final opened = await document.openBytes(prepared.bytes);
        final reply = await document.request('tableObject', {
          'page': 0,
          'position': focus,
        }, opened);
        final properties = ((reply['table'] as Map)['properties'] as Map);
        expect(properties['cellSpacing'], (1.25 * 7200 / 25.4).round());
        expect(properties['repeatHeader'], isTrue);
      });
    } finally {
      await tester.pumpWidget(const SizedBox.shrink());
      var disposed = false;
      document.dispose().then<void>((_) {
        disposed = true;
      });
      await _waitFor(tester, () => disposed);
    }
  }, skip: _owner.isEmpty || _native.isEmpty);
}
