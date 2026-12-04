import 'dart:convert';
import 'dart:io';

import 'package:crypto/crypto.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_mobile/mobile_cell_formatting.dart';
import 'package:rhwp_mobile/mobile_documents.dart';
import 'package:rhwp_mobile/mobile_object_properties.dart';
import 'package:rhwp_native_reference/rhwp_native.dart';

const _owner = String.fromEnvironment('RHWP_OWNER_LIBRARY');
const _native = String.fromEnvironment('RHWP_NATIVE_LIBRARY');
const _png =
    'iVBORw0KGgoAAAANSUhEUgAAAAQAAAACCAIAAADwyuo0AAAAEklEQVR42mN86KbMAANMDEgAAB/8AU6Xru/FAAAAAElFTkSuQmCC';

class _CellQueryProbe extends Fake implements NativeDocument {
  _CellQueryProbe(this.document);
  final NativeDocument document;
  final queries =
      <
        ({
          Map<String, Object?> fields,
          Map<String, Object?> selection,
          int bytes,
        })
      >[];

  @override
  NativeWorkerTransport get transport => document.transport;
  @override
  Future<Map<String, Object?>> request(
    String operation, [
    Map<String, Object?> fields = const {},
    NativeDocumentInfo? expected,
  ]) async {
    final reply = await document.request(operation, fields, expected);
    if (operation == 'tableCellSelection') {
      queries.add((
        fields: fields,
        selection: reply['selection'] as Map<String, Object?>,
        bytes: utf8.encode(jsonEncode(reply)).length,
      ));
    }
    return reply;
  }
}

class _ImagePicker extends MobileDocuments {
  _ImagePicker(this.file);
  final File file;
  List<int>? exported;
  String? exportedName;

  @override
  Future<Directory> dataDirectory() async => file.parent;

  @override
  Future<bool> export(String path, String name) async {
    expect(File(path).uri.pathSegments.last, name);
    exported = await File(path).readAsBytes();
    exportedName = name;
    return false; // Cancelling a provider destination must preserve the viewer.
  }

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
  final platforms = TargetPlatformVariant({TargetPlatform.android, TargetPlatform.iOS});
  for (final kind in ['shape', 'equation']) {
    testWidgets(
      'edit existing $kind from the page and reopen HWP and HWPX',
      (tester) async {
        final setup = (await tester.runAsync(() async {
          final transport = await NativeOwnerTransport.connect(
            dispatcherLibrary: _owner,
            nativeLibrary: _native,
          );
          final document = await NativeDocument.connect(transport);
          await document.newDocument();
          await _beginAtPageStart(document);
          final start = document.info!.selection!['focus'];
          final caret =
              (await document.request('caretRect', {
                    'position': start,
                  }))['caret']
                  as Map;
          await document.request('executeCommand', {
            'command': kind == 'shape'
                ? {
                    'command': 'insertShape',
                    'shape': 'rectangle',
                    'width': 7200,
                    'height': 3600,
                  }
                : {
                    'command': 'insertEquation',
                    'script': 'x + y',
                    'fontSize': 1200,
                  },
          });
          // Reopen as a viewer before selecting the object. An inline object
          // can make the first paragraph unsuitable as a text-editing caret.
          final saved = await document.prepareSave('hwpx');
          await document.cancelSave(saved);
          final viewer = await document.openBytes(saved.bytes);
          expect(viewer.editing, isFalse);
          final legacy =
              kind == 'shape' &&
              transport.capabilities['editableObjectAt'] != true;
          for (final dy in [4, 0, 8, -4, 16, 24, -8, 32, -16, 48]) {
            for (final dx in [4, 8, 16, 24, 32, 48, 64]) {
              final point = MobilePicturePoint(
                0,
                (caret['x'] as num).toDouble() + dx,
                (caret['y'] as num).toDouble() + dy,
              );
              final response = await document.request(
                legacy ? 'pictureObjectAt' : 'editableObjectAt',
                {
                  'page': 0,
                  'x': point.x,
                  'y': point.y,
                  if (legacy) 'includeShapes': true,
                },
              );
              final hit = response[legacy ? 'shape' : 'object'];
              if (hit is Map && (legacy || hit['kind'] == kind)) {
                return (
                  document: document,
                  point: point,
                  address: hit['address'],
                  legacy: legacy,
                );
              }
            }
          }
          await document.dispose();
          throw StateError(
            'The inserted $kind could not be located next to the initial caret.',
          );
        }))!;
        final document = setup.document;
        Object? failure;
        var done = false;
        var textInputRequests = 0;
        final canEditLegacyText =
            setup.legacy &&
            document.transport.capabilities['shapeTextEditing'] == true;
        try {
          await tester.pumpWidget(
            MaterialApp(
              home: Scaffold(
                body: Builder(
                  builder: (context) => TextButton(
                    onPressed: () async {
                      done = false;
                      failure = null;
                      try {
                        expect(
                          await editMobileObjectAt(
                            context,
                            document,
                            setup.point,
                            checkpoint: document.info!,
                            onEditText: () async {
                              textInputRequests++;
                            },
                          ),
                          isTrue,
                        );
                      } catch (error) {
                        failure = error;
                      } finally {
                        done = true;
                      }
                    },
                    child: const Text('개체 속성'),
                  ),
                ),
              ),
            ),
          );
          await tester.tap(find.text('개체 속성'));
          await _waitFor(
            tester,
            () => done || find.byType(AlertDialog).evaluate().isNotEmpty,
          );
          expect(failure, isNull);
          await tester.pumpAndSettle();
          if (kind == 'shape') {
            await tester.enterText(
              find.widgetWithText(TextFormField, '너비 (mm)'),
              '30',
            );
          } else {
            await tester.enterText(
              find.widgetWithText(TextField, '한글 수식 스크립트'),
              'a over b',
            );
            await tester.enterText(
              find.widgetWithText(TextField, '글자 크기 (pt)'),
              '18',
            );
          }
          await tester.tap(find.text('적용'));
          await _waitFor(tester, () => done);
          expect(failure, isNull);
          if (kind == 'shape') {
            await tester.pumpAndSettle();
            await tester.tap(find.text('개체 속성'));
            await _waitFor(
              tester,
              () => done || find.text('선과 채우기').evaluate().isNotEmpty,
            );
            expect(failure, isNull);
            await tester.pumpAndSettle();
            await tester.tap(find.text('선과 채우기'));
            await tester.pumpAndSettle();
            for (final (label, value) in [
              ('선 색', '#123456'),
              ('선 굵기 (mm)', '0.5'),
              ('바탕색', '#F5EA87'),
            ]) {
              final field = find.widgetWithText(TextFormField, label);
              await tester.ensureVisible(field);
              await tester.enterText(field, value);
            }
            await tester.tap(find.text('적용'));
            await _waitFor(tester, () => done);
            expect(failure, isNull);
          }
          if (canEditLegacyText) {
            await tester.pumpAndSettle();
            await tester.tap(find.text('개체 속성'));
            await _waitFor(
              tester,
              () => done || find.text('글상자 편집').evaluate().isNotEmpty,
            );
            expect(failure, isNull);
            await tester.pumpAndSettle();
            final textAction = find.text('글상자 편집');
            await tester.ensureVisible(textAction);
            await tester.tap(textAction);
            await _waitFor(tester, () => done);
            expect(failure, isNull);
            expect(textInputRequests, 1);
            final focus = document.info!.selection!['focus'] as Map;
            expect(focus['cellPath'], isNotEmpty);
            await tester.runAsync(() async {
              await document.request('replace', {'text': '글상자 입력'});
            });
          }
          if (setup.legacy && kind == 'shape') {
            await tester.pumpAndSettle();
            await tester.tap(find.text('개체 속성'));
            await _waitFor(
              tester,
              () => done || find.text('도형 배치').evaluate().isNotEmpty,
            );
            expect(failure, isNull);
            await tester.pumpAndSettle();
            final action = find.text('도형 배치');
            await tester.ensureVisible(action);
            await tester.tap(action);
            await tester.pumpAndSettle();
            final inline = find.widgetWithText(SwitchListTile, '글자처럼 취급');
            expect(tester.widget<SwitchListTile>(inline).value, isTrue);
            await tester.tap(inline);
            await tester.pumpAndSettle();
            final offset = find.widgetWithText(TextFormField, '가로 위치 (mm)');
            await tester.ensureVisible(offset);
            await tester.enterText(offset, '-2.54');
            await tester.tap(find.text('적용'));
            await _waitFor(tester, () => done);
            expect(failure, isNull);
          }
          await tester.runAsync(() async {
            for (final format in ['hwp', 'hwpx']) {
              final prepared = await document.prepareSave(format);
              await document.cancelSave(prepared);
              await document.openBytes(prepared.bytes);
              final reply = await document.request(
                setup.legacy ? 'shapeObject' : 'editableObjectAt',
                setup.legacy
                    ? {'address': setup.address}
                    : {'page': 0, 'x': setup.point.x, 'y': setup.point.y},
              );
              final object = reply[setup.legacy ? 'shape' : 'object'] as Map;
              if (!setup.legacy) expect(object['kind'], kind, reason: format);
              final props = object['properties'] as Map;
              if (kind == 'shape') {
                expect(
                  props['width'],
                  (30 * 7200 / 25.4).round(),
                  reason: format,
                );
                expect(props['borderColor'], 0x563412, reason: format);
                expect(props['borderWidth'], 142, reason: format);
                expect(props['fillBgColor'], 0x87eaf5, reason: format);
                if (setup.legacy) {
                  expect(props['treatAsChar'], isFalse, reason: format);
                  expect(props['horzOffset'], -720, reason: format);
                }
                if (canEditLegacyText) {
                  expect(object['textStart'], isA<Map>(), reason: format);
                  await _beginAtPageStart(document);
                  await document.request('executeCommand', {
                    'command': {
                      'command': 'editShapeText',
                      'shape': setup.address,
                    },
                  });
                  final context =
                      (await document.request('imeEditContext'))['context']
                          as Map;
                  expect(
                    (context['context'] as Map)['text'],
                    '글상자 입력',
                    reason: format,
                  );
                }
              } else {
                expect(props['script'], 'a over b', reason: format);
                expect(props['fontSize'], 1800, reason: format);
              }
            }
          });
        } finally {
          await tester.pumpWidget(const SizedBox.shrink());
          var disposed = false;
          document.dispose().then<void>((_) {
            disposed = true;
          });
          await _waitFor(tester, () => disposed);
        }
      },
      variant: platforms,
      skip:
          _owner.isEmpty ||
          _native.isEmpty ||
          !const bool.fromEnvironment('RHWP_TEST_EDITABLE_OBJECTS'),
    );
  }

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
    var canTransform = false;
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
                    onPressed: () => run(
                      editMobilePicture(
                        context,
                        document,
                        point!,
                        documents: documents,
                      ),
                    ),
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
          canTransform = (picture['properties'] as Map)['transform'] is Map;
          break;
        }
        expect(point, isNotNull);
      });

      await tester.tap(find.text('그림 편집'));
      await _waitFor(tester, () => find.text('그림 속성').evaluate().isNotEmpty);
      await tester.pumpAndSettle();
      expect(
        find.text('회전·반전·자르기'),
        canTransform ? findsOneWidget : findsNothing,
      );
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
      if (document.transport.capabilities['exportPictureOriginal'] == true) {
        final viewer = document.info!;
        expect(viewer.editing, isFalse);
        final setup = await tester.runAsync(
          () => document.request('pageSetup', {
            'section': address!['section'],
          }, viewer),
        );
        // The paragraph following the inserted inline picture can start an edit.
        expect((setup!['pageSetup'] as Map)['startPosition'], isA<Map>());
        Future<void> choose(String label) async {
          await tester.tap(find.text('그림 편집'));
          await _waitFor(
            tester,
            () => find.text(label).evaluate().isNotEmpty || finished,
          );
          expect(failure, isNull);
          await tester.pumpAndSettle();
          await tester.ensureVisible(find.text(label));
          await tester.tap(find.text(label));
          await _waitFor(tester, () => finished);
          expect(failure, isNull);
          await tester.pumpAndSettle();
        }

        await choose('원본 그림 내보내기');
        expect(documents.exported, base64Decode(_png));
        expect(documents.exportedName, '그림 ${(address!['control'] as int) + 1}.png');
        expect(document.info!.revision, viewer.revision);
        expect(document.info!.editing, isFalse);
        expect(document.info!.isDirty, isFalse);
        if (document.transport.capabilities['picturePlacement'] == true) {
          await tester.tap(find.text('그림 편집'));
          await _waitFor(
            tester,
            () => find.text('배치와 캡션').evaluate().isNotEmpty || finished,
          );
          expect(failure, isNull);
          await tester.pumpAndSettle();
          await tester.ensureVisible(find.text('배치와 캡션'));
          await tester.tap(find.text('배치와 캡션'));
          await tester.pumpAndSettle();
          final inline = find.widgetWithText(SwitchListTile, '글자처럼 취급');
          await tester.ensureVisible(inline);
          expect(tester.widget<SwitchListTile>(inline).value, isTrue);
          await tester.tap(inline);
          await tester.pumpAndSettle();
          final offset = find.widgetWithText(TextFormField, '가로 위치 (mm)');
          await tester.ensureVisible(offset);
          await tester.enterText(offset, '-2.54');
          final caption = find.widgetWithText(TextFormField, '캡션 텍스트');
          await tester.ensureVisible(caption);
          await tester.enterText(caption, '원본 그림 설명');
          await tester.tap(find.text('적용'));
          await _waitFor(tester, () => finished);
          expect(failure, isNull);
          await tester.pumpAndSettle();
          await tester.runAsync(() async {
            Future<Map> pictureProperties(NativeDocument target) async {
              final reply = await target.request('pictureObject', {
                'page': 0,
                'address': address,
              });
              return (reply['picture'] as Map)['properties'] as Map;
            }

            Future<void> expectLayout(
              NativeDocument target,
              String source,
            ) async {
              final properties = await pictureProperties(target);
              final placement = properties['placement'] as Map;
              expect(placement['treatAsChar'], isFalse, reason: source);
              expect(placement['horzOffset'], -720, reason: source);
              expect(
                (properties['caption'] as Map)['text'],
                '원본 그림 설명',
                reason: source,
              );
            }

            await expectLayout(document, '편집 직후');
            for (final format in ['hwp', 'hwpx']) {
              final saved = await document.prepareSave(format);
              await document.cancelSave(saved);
              final reader = await NativeDocument.connect(
                await NativeOwnerTransport.connect(
                  dispatcherLibrary: _owner,
                  nativeLibrary: _native,
                ),
              );
              try {
                await reader.openBytes(saved.bytes);
                await expectLayout(reader, format);
              } finally {
                await reader.dispose();
              }
            }
            await document.request('undo');
            final original = await pictureProperties(document);
            expect((original['caption'] as Map)['text'], isEmpty);
            expect((original['placement'] as Map)['treatAsChar'], isTrue);
            await document.request('redo');
            await expectLayout(document, '다시 실행');
            await document.request('undo');
          });
        }
        final deletion = await tester.runAsync(() async {
          final reply = await document.request('pictureObject', {
            'page': 0,
            'address': address,
          });
          return (reply['picture'] as Map)['canDelete'];
        });
        // Older placement-capable hosts omit per-picture deletion eligibility.
        if (deletion == null &&
            !const bool.fromEnvironment('RHWP_TEST_OBJECT_ACTIONS')) {
          return;
        }
        expect(deletion, isTrue);
        await choose('그림 삭제');
        await tester.runAsync(() async {
          Future<Map?> picture() async =>
              (await document.request('pictureObject', {
                    'page': 0,
                    'address': address,
                  }))['picture']
                  as Map?;
          expect(await picture(), isNull);
          await document.request('undo');
          expect(await picture(), isNotNull);
          await document.request('redo');
          for (final format in ['hwp', 'hwpx']) {
            final copy = await document.prepareSave(format);
            await document.cancelSave(copy);
            await document.openBytes(copy.bytes);
            expect(await picture(), isNull, reason: format);
          }
        });
      } else if (const bool.fromEnvironment('RHWP_TEST_OBJECT_ACTIONS')) {
        fail('Native runtime must support original picture export');
      }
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
  }, variant: platforms, skip: _owner.isEmpty || _native.isEmpty);

  testWidgets(
    'picture transforms apply together and survive Native save and undo',
    (tester) async {
      final setup = (await tester.runAsync(() async {
        final document = await NativeDocument.connect(
          await NativeOwnerTransport.connect(
            dispatcherLibrary: _owner,
            nativeLibrary: _native,
          ),
        );
        await document.newDocument();
        await _beginAtPageStart(document);
        await document.insertPicture(base64Decode(_png), document.info!);
        final save = await document.prepareSave('hwpx');
        await document.cancelSave(save);
        await document.openBytes(save.bytes);
        for (var control = 0; control < 8; control++) {
          final address = {'section': 0, 'paragraph': 0, 'control': control};
          final picture =
              (await document.request('pictureObject', {
                    'page': 0,
                    'address': address,
                  }))['picture']
                  as Map?;
          if (picture == null) continue;
          final bounds = picture['bounds'] as Map;
          return (
            doc: document,
            address: address,
            properties: picture['properties'] as Map,
            point: MobilePicturePoint(
              0,
              (bounds['x'] as num).toDouble() + (bounds['width'] as num) / 2,
              (bounds['y'] as num).toDouble() + (bounds['height'] as num) / 2,
            ),
          );
        }
        await document.dispose();
        throw StateError('No picture in the generated document');
      }))!;
      final doc = setup.doc;
      final menu = find.text('회전·반전·자르기');
      var done = false;
      Object? failure;
      Future<void> openTransform() async {
        await tester.tap(find.text('그림 편집'));
        await _waitFor(tester, () => done || menu.evaluate().isNotEmpty);
        expect(failure, isNull);
        await tester.pumpAndSettle();
        await tester.ensureVisible(menu);
        await tester.tap(menu);
        await tester.pumpAndSettle();
        expect(find.text('그림 회전·반전·자르기'), findsOneWidget);
      }

      Future<void> enter(String label, String text) async {
        final field = find.widgetWithText(TextFormField, label);
        await tester.ensureVisible(field);
        await tester.enterText(field, text);
      }

      Future<Map> readProperties(NativeDocument document) async {
        final reply = await document.request('pictureObject', {
          'page': 0,
          'address': setup.address,
        });
        return (reply['picture'] as Map)['properties'] as Map;
      }

      try {
        final initial = doc.info!;
        expect(initial.editing, isFalse);
        expect(setup.properties['transform'], isA<Map>());
        await tester.pumpWidget(
          MaterialApp(
            home: Scaffold(
              body: Builder(
                builder: (context) => TextButton(
                  onPressed: () {
                    done = false;
                    editMobilePicture(context, doc, setup.point).then<void>(
                      (_) => done = true,
                      onError: (Object error) {
                        failure = error;
                        done = true;
                      },
                    );
                  },
                  child: const Text('그림 편집'),
                ),
              ),
            ),
          ),
        );
        await openTransform();
        await tester.tap(find.text('적용'));
        await _waitFor(tester, () => done);
        await tester.pumpAndSettle();
        expect(failure, isNull);
        expect(doc.info!.revision, initial.revision);
        expect(doc.info!.editing, isFalse);

        await openTransform();
        final tooWide =
            ((setup.properties['cropExtentWidth'] as int) * .6 * 25.4 / 7200)
                .toStringAsFixed(2);
        await enter('왼쪽 자르기 (mm)', tooWide);
        await enter('오른쪽 자르기 (mm)', tooWide);
        await tester.tap(find.text('적용'));
        await tester.pumpAndSettle();
        expect(find.text('자른 뒤에도 그림이 남도록 값을 줄여 주세요.'), findsOneWidget);
        expect(doc.info!.revision, initial.revision);

        await enter('회전 각도 (°)', '90');
        for (final label in ['좌우 반전', '상하 반전']) {
          final flip = find.widgetWithText(SwitchListTile, label);
          await tester.ensureVisible(flip);
          await tester.tap(flip);
          await tester.pump();
        }
        await enter('왼쪽 자르기 (mm)', '0.20');
        await enter('오른쪽 자르기 (mm)', '0');
        await enter('위쪽 자르기 (mm)', '0.10');
        await tester.tap(find.text('적용'));
        await _waitFor(tester, () => done);
        expect(failure, isNull);

        await tester.runAsync(() async {
          final expected = {
            'rotationAngle': 90,
            'horzFlip': true,
            'vertFlip': true,
            'cropLeft': 57,
            'cropTop': 28,
            'cropRight': 0,
            'cropBottom': 0,
          };
          expect((await readProperties(doc))['transform'], expected);
          await doc.request('undo');
          expect(
            (await readProperties(doc))['transform'],
            setup.properties['transform'],
          );
          await doc.request('redo');
          for (final format in ['hwp', 'hwpx']) {
            final saved = await doc.prepareSave(format);
            await doc.cancelSave(saved);
            final reader = await NativeDocument.connect(
              await NativeOwnerTransport.connect(
                dispatcherLibrary: _owner,
                nativeLibrary: _native,
              ),
            );
            try {
              await reader.openBytes(saved.bytes);
              final reopened = await readProperties(reader);
              expect(reopened['transform'], expected, reason: format);
              expect(
                reopened['originalWidth'],
                setup.properties['originalWidth'],
              );
              expect(
                reopened['originalHeight'],
                setup.properties['originalHeight'],
              );
              expect(reopened['treatAsChar'], setup.properties['treatAsChar']);
            } finally {
              await reader.dispose();
            }
          }
        });
      } finally {
        await tester.pumpWidget(const SizedBox.shrink());
        await tester.runAsync(doc.dispose);
      }
    },
    variant: platforms,
    skip:
        _owner.isEmpty ||
        _native.isEmpty ||
        !const bool.fromEnvironment('RHWP_TEST_PICTURE_TRANSFORMS'),
  );

  testWidgets(
    'exporting an inline picture leaves the viewer and document unchanged',
    (tester) async {
      final setup = (await tester.runAsync(() async {
        final transport = await NativeOwnerTransport.connect(
          dispatcherLibrary: _owner,
          nativeLibrary: _native,
        );
        final document = await NativeDocument.connect(transport);
        final fixture = File(
          '../../samples/issue7190/3011411_tac_picture_second_line.hwpx',
        );
        final viewer = await document.openBytes(await fixture.readAsBytes());
        final geometry = await document.request('pageSetup', {
          'section': 0,
        }, viewer);
        final canEdit = (geometry['pageSetup'] as Map)['startPosition'] is Map;
        final picture =
            (await document.request('pictureObject', {
                  'page': 0,
                  'address': {'section': 0, 'paragraph': 0, 'control': 2},
                }, viewer))['picture']
                as Map;
        expect(picture['canResize'], isTrue);
        final bounds = picture['bounds'] as Map;
        final point = MobilePicturePoint(
          0,
          (bounds['x'] as num).toDouble() + (bounds['width'] as num) / 2,
          (bounds['y'] as num).toDouble() + (bounds['height'] as num) / 2,
        );
        final directory = await Directory.systemTemp.createTemp(
          'rhwp-viewer-picture-',
        );
        return (
          document: document,
          viewer: viewer,
          point: point,
          directory: directory,
          canEdit: canEdit,
          canDelete:
              document.transport.capabilities['deleteTableAndPictureObjects'] ==
                  true &&
              picture['canDelete'] == true,
        );
      }))!;
      final documents = _ImagePicker(File('${setup.directory.path}/image.bmp'));
      var finished = false;
      try {
        await tester.pumpWidget(
          MaterialApp(
            home: Scaffold(
              body: Builder(
                builder: (context) => TextButton(
                  onPressed: () async {
                    expect(
                      await editMobileObjectAt(
                        context,
                        setup.document,
                        setup.point,
                        checkpoint: setup.viewer,
                        documents: documents,
                      ),
                      isTrue,
                    );
                    finished = true;
                  },
                  child: const Text('개체 속성'),
                ),
              ),
            ),
          ),
        );
        await tester.tap(find.text('개체 속성'));
        await _waitFor(tester, () => find.text('그림 속성').evaluate().isNotEmpty);
        await tester.pumpAndSettle();
        expect(
          find.text('그림 삭제'),
          setup.canEdit && setup.canDelete ? findsOneWidget : findsNothing,
        );
        expect(find.text('적용'), setup.canEdit ? findsOneWidget : findsNothing);
        expect(
          tester.widgetList<TextFormField>(find.byType(TextFormField)).length,
          2,
        );
        expect(
          tester
              .widgetList<TextField>(find.byType(TextField))
              .every((field) => field.readOnly),
          !setup.canEdit,
        );
        final hasExport =
            setup.document.transport.capabilities['exportPictureOriginal'] ==
            true;
        if (const bool.fromEnvironment('RHWP_TEST_OBJECT_ACTIONS')) {
          expect(hasExport, isTrue);
        }
        final action = find.text(hasExport ? '원본 그림 내보내기' : '닫기');
        await tester.ensureVisible(action);
        await tester.tap(action);
        await _waitFor(tester, () => finished);
        if (hasExport) {
          expect(documents.exportedName, '그림 3.bmp');
          // SHA-256 of BinData/image1.bmp in the original HWPX archive.
          expect(
            sha256.convert(documents.exported!).toString(),
            'baf32c14b27c2dfd28e30811c81addc5a59ead01fc1325b795485e72d52ea7bc',
          );
        }
        expect(setup.document.info!.revision, setup.viewer.revision);
        expect(setup.document.info!.editing, isFalse);
        expect(setup.document.info!.isDirty, isFalse);
      } finally {
        await tester.pumpWidget(const SizedBox.shrink());
        await tester.runAsync(setup.document.dispose);
        await tester.runAsync(() => setup.directory.delete(recursive: true));
      }
    },
    variant: platforms,
    skip: _owner.isEmpty || _native.isEmpty,
  );

  testWidgets(
    'table properties apply only the chosen cell block and keep a cancelled viewer unchanged',
    (tester) async {
      final setup = (await tester.runAsync(() async {
        final transport = await NativeOwnerTransport.connect(
          dispatcherLibrary: _owner,
          nativeLibrary: _native,
        );
        final document = await NativeDocument.connect(transport);
        final fixture = File(
          '../../samples/semanticist21-20261123/merged-grid-source.hwpx',
        );
        await document.openBytes(await fixture.readAsBytes());
        final focus = <String, Object?>{
          'section': 0,
          'paragraph': 0,
          'scalarOffset': 0,
          'cellPath': [
            {'control': 2, 'cell': 0, 'paragraph': 0},
          ],
        };
        return (doc: document, focus: focus);
      }))!;
      final doc = setup.doc;
      final initial = doc.info!;
      final rules = find.text('셀 테두리와 배경');
      var done = false;
      Object? error;
      try {
        await tester.pumpWidget(
          MaterialApp(
            home: Scaffold(
              body: Builder(
                builder: (context) => TextButton(
                  child: const Text('셀 작업'),
                  onPressed: () {
                    done = false;
                    editMobileTableSelection(
                      context,
                      doc,
                      doc.info!,
                      0,
                      setup.focus,
                    ).then<void>(
                      (_) => done = true,
                      onError: (Object e) {
                        error = e;
                        done = true;
                      },
                    );
                  },
                ),
              ),
            ),
          ),
        );
        Future<void> open() async {
          await tester.tap(find.text('셀 작업'));
          await _waitFor(tester, () => done || rules.evaluate().isNotEmpty);
          expect(error, isNull);
          await tester.pumpAndSettle();
          await tester.tap(rules);
          await _waitFor(
            tester,
            () => done || find.text('셀 범위 선택').evaluate().isNotEmpty,
          );
          expect(error, isNull);
          await tester.pumpAndSettle();
        }

        await open();
        await tester.tap(find.text('취소'));
        await _waitFor(tester, () => done);
        expect(doc.info!.revision, initial.revision);
        expect(doc.info!.editing, isFalse);
        await tester.pumpAndSettle();
        await open();
        await tester.enterText(find.widgetWithText(TextField, '끝 열'), '2');
        await tester.tap(find.text('다음'));
        await _waitFor(
          tester,
          () => done || find.text('1행 1열 – 1행 3열 · 2셀').evaluate().isNotEmpty,
        );
        await tester.pumpAndSettle();
        expect(error, isNull);
        await tester.tap(find.byKey(const ValueKey('배경')));
        await tester.pumpAndSettle();
        await tester.tap(find.text('색 채우기').last);
        await tester.pumpAndSettle();
        await tester.enterText(
          find.widgetWithText(TextField, '배경색'),
          '#bbaacc',
        );
        final stroke = find.widgetWithText(TextField, '선 색');
        await tester.ensureVisible(stroke);
        await tester.enterText(stroke, '#6719ab');
        await tester.tap(find.text('적용'));
        await _waitFor(tester, () => done);
        expect(error, isNull);
        await tester.runAsync(() async {
          Future<Map<String, Object?>> values(int row, int col) async {
            final b = (await doc.selectTableCells(
              doc.info!,
              page: 0,
              anchor: setup.focus,
              range: (
                startRow: row,
                startColumn: col,
                endRow: row,
                endColumn: col,
              ),
            ))!;
            return (await b.appearance()).values;
          }

          Future<Object?> colour(int row, int col) async =>
              (await values(row, col))['fillColor'];
          expect(
            ((await values(0, 2))['borderRight'] as Map)['color'],
            '#6719ab',
          );
          expect(
            ((await values(1, 0))['borderRight'] as Map)['color'],
            isNot('#6719ab'),
          );
          expect(await colour(0, 0), '#bbaacc');
          expect(await colour(0, 2), '#bbaacc');
          expect(await colour(0, 1), '#bbaacc');
          expect(await colour(1, 0), isNot('#bbaacc'));
          await doc.request('undo');
          expect(await colour(0, 1), isNot('#bbaacc'));
          await doc.request('redo');
          expect(await colour(0, 1), '#bbaacc');
          for (final f in ['hwp', 'hwpx']) {
            final saved = await doc.prepareSave(f);
            await doc.cancelSave(saved);
            await doc.openBytes(saved.bytes);
            expect(await colour(0, 1), '#bbaacc', reason: f);
            expect(
              ((await values(0, 2))['borderRight'] as Map)['color'],
              '#6719ab',
              reason: f,
            );
          }
        });
      } finally {
        await tester.pumpWidget(const SizedBox.shrink());
        var disposed = false;
        doc.dispose().then<void>((_) => disposed = true);
        await _waitFor(tester, () => disposed);
      }
    },
    variant: platforms,
    skip:
        _owner.isEmpty ||
        _native.isEmpty ||
        !const bool.fromEnvironment('RHWP_TEST_CELL_FORMAT'),
  );

  testWidgets(
    'table properties edit the grid through Native and undo changes',
    (tester) async {
      final setup = (await tester.runAsync(() async {
        final transport = await NativeOwnerTransport.connect(
          dispatcherLibrary: _owner,
          nativeLibrary: _native,
        );
        final doc = await NativeDocument.connect(transport);
        await doc.newDocument();
        await _beginAtPageStart(doc);
        await doc.request('executeCommand', {
          'command': {'command': 'createTable', 'rows': 2, 'columns': 2},
        });
        final anchor = doc.info!.selection!['focus'] as Map<String, Object?>;
        final snapshot = await doc.prepareSave('hwpx');
        await doc.cancelSave(snapshot);
        await doc.openBytes(snapshot.bytes);
        return (doc: doc, anchor: anchor);
      }))!;
      final doc = setup.doc;
      var finished = false;
      Object? failure;

      Future<void> openStructureActions({bool selectTwoCells = false}) async {
        await tester.tap(find.text('셀 작업'));
        final structure = find.text('표 구조 편집');
        await _waitFor(
          tester,
          () => finished || structure.evaluate().isNotEmpty,
        );
        expect(failure, isNull);
        await tester.pumpAndSettle();
        expect(find.text('표 속성'), findsOneWidget);
        await tester.ensureVisible(structure);
        await tester.tap(structure);
        await _waitFor(
          tester,
          () => finished || find.text('셀 범위 선택').evaluate().isNotEmpty,
        );
        expect(failure, isNull);
        await tester.pumpAndSettle();
        if (selectTwoCells) {
          await tester.enterText(find.widgetWithText(TextField, '끝 열'), '2');
        }
        await tester.tap(find.text('다음'));
        await _waitFor(
          tester,
          () => finished || structure.evaluate().isNotEmpty,
        );
        expect(failure, isNull);
        await tester.pumpAndSettle();
      }

      Future<void> choose(String label) async {
        final action = find.text(label);
        await tester.ensureVisible(action);
        await tester.tap(action);
        await _waitFor(tester, () => finished);
        expect(failure, isNull);
        await tester.pumpAndSettle();
      }

      Future<void> expectGrid(int rows, int columns, int cells) async {
        await tester.runAsync(() async {
          final selected = await doc.selectTableCells(
            doc.info!,
            page: 0,
            anchor: setup.anchor,
            all: true,
          );
          expect(selected, isNotNull);
          expect(
            (selected!.rows, selected.columns, selected.count),
            (rows, columns, cells),
          );
        });
      }

      try {
        expect(doc.transport.capabilities['tableGridEditing'], isTrue);
        final initial = doc.info!;
        expect(initial.editing, isFalse);
        await tester.pumpWidget(
          MaterialApp(
            home: Scaffold(
              body: Builder(
                builder: (context) => TextButton(
                  child: const Text('셀 작업'),
                  onPressed: () {
                    finished = false;
                    editMobileTableSelection(
                      context,
                      doc,
                      doc.info!,
                      0,
                      setup.anchor,
                    ).then<void>(
                      (_) => finished = true,
                      onError: (Object error) {
                        failure = error;
                        finished = true;
                      },
                    );
                  },
                ),
              ),
            ),
          ),
        );

        await openStructureActions();
        await tester.tap(find.text('취소'));
        await _waitFor(tester, () => finished);
        await tester.pumpAndSettle();
        expect(doc.info!.revision, initial.revision);
        expect(doc.info!.editing, isFalse);
        await expectGrid(2, 2, 4);

        for (final (label, rows, columns) in [
          ('위에 행 삽입', 3, 2),
          ('열 삭제', 2, 1),
        ]) {
          await openStructureActions();
          await choose(label);
          await expectGrid(rows, columns, rows * columns);

          await tester.runAsync(() => doc.request('undo'));
          await expectGrid(2, 2, 4);
        }

        await openStructureActions(selectTwoCells: true);
        await choose('셀 병합');
        await expectGrid(2, 2, 3);
        await openStructureActions();
        await choose('셀 병합 해제');
        await expectGrid(2, 2, 4);
        await tester.runAsync(() => doc.request('undo'));
        await expectGrid(2, 2, 3);
        await tester.runAsync(() => doc.request('undo'));
        await expectGrid(2, 2, 4);

        await openStructureActions();
        final split = find.text('셀 나누기');
        await tester.ensureVisible(split);
        await tester.tap(split);
        await tester.pumpAndSettle();
        expect(
          tester
              .widget<TextFormField>(
                find.widgetWithText(TextFormField, '행 수'),
              )
              .initialValue,
          '1',
        );
        expect(
          tester
              .widget<TextFormField>(
                find.widgetWithText(TextFormField, '열 수'),
              )
              .initialValue,
          '2',
        );
        await choose('나누기');
        await expectGrid(2, 3, 5);
        await tester.runAsync(() => doc.request('undo'));
        await expectGrid(2, 2, 4);

        await tester.runAsync(() async {
          await doc.request('redo');
          final snapshot = await doc.prepareSave('hwpx');
          await doc.cancelSave(snapshot);
          await doc.openBytes(snapshot.bytes);
        });
        await expectGrid(2, 3, 5);
      } finally {
        await tester.pumpWidget(const SizedBox.shrink());
        await tester.runAsync(doc.dispose);
      }
    },
    variant: platforms,
    skip:
        _owner.isEmpty ||
        _native.isEmpty ||
        !const bool.fromEnvironment('RHWP_TEST_TABLE_GRID'),
  );

  testWidgets(
    'table properties format only two individually selected Native cells',
    (tester) async {
      final setup = (await tester.runAsync(() async {
        final transport = await NativeOwnerTransport.connect(
          dispatcherLibrary: _owner,
          nativeLibrary: _native,
        );
        final doc = await NativeDocument.connect(transport);
        await doc.newDocument();
        await _beginAtPageStart(doc);
        await doc.request('executeCommand', {
          'command': {'command': 'createTable', 'rows': 2, 'columns': 2},
        });
        final anchor = doc.info!.selection!['focus'] as Map<String, Object?>;
        return (doc: doc, anchor: anchor);
      }))!;
      final doc = setup.doc;
      const colour = '#bbaacc';
      var finished = false;
      Object? failure;

      Future<List<Object?>> readCellColours() async {
        final colours = <Object?>[];
        for (final (row, col) in [(0, 0), (0, 1), (1, 0), (1, 1)]) {
          final block = (await doc.selectTableCells(
            doc.info!,
            page: 0,
            anchor: setup.anchor,
            range: (
              startRow: row,
              startColumn: col,
              endRow: row,
              endColumn: col,
            ),
          ))!;
          colours.add((await block.appearance()).values['fillColor']);
        }
        return colours;
      }

      try {
        expect(doc.supportsExplicitCellSelection, isTrue);
        final original = (await tester.runAsync(readCellColours))!;
        expect(original, everyElement(isNot(colour)));
        await tester.pumpWidget(
          MaterialApp(
            home: Scaffold(
              body: Builder(
                builder: (context) => TextButton(
                  child: const Text('셀 작업'),
                  onPressed: () {
                    editMobileTableSelection(
                      context,
                      doc,
                      doc.info!,
                      0,
                      setup.anchor,
                    ).then<void>(
                      (_) => finished = true,
                      onError: (Object error) {
                        failure = error;
                        finished = true;
                      },
                    );
                  },
                ),
              ),
            ),
          ),
        );

        await tester.tap(find.text('셀 작업'));
        final format = find.text('셀 테두리와 배경');
        await _waitFor(tester, () => finished || format.evaluate().isNotEmpty);
        expect(failure, isNull);
        await tester.pumpAndSettle();
        await tester.ensureVisible(format);
        await tester.tap(format);
        final mode = find.widgetWithText(FilterChip, '개별 셀 선택');
        await _waitFor(tester, () => finished || mode.evaluate().isNotEmpty);
        expect(failure, isNull);
        await tester.pumpAndSettle();
        expect(find.text('셀 범위 선택'), findsOneWidget);
        await tester.ensureVisible(mode);
        await tester.tap(mode);
        await tester.pumpAndSettle();

        final next = find.widgetWithText(FilledButton, '다음');
        expect(tester.widget<FilledButton>(next).onPressed, isNull);
        for (final coordinate in ['1', '2']) {
          final row = find.widgetWithText(TextField, '행');
          final column = find.widgetWithText(TextField, '열');
          await tester.ensureVisible(row);
          await tester.enterText(row, coordinate);
          await tester.ensureVisible(column);
          await tester.enterText(column, coordinate);
          final toggle = find.text('셀 선택 전환');
          await tester.ensureVisible(toggle);
          await tester.tap(toggle);
          await tester.pump();
          await _waitFor(
            tester,
            () => find.text('개별 셀 $coordinate개').evaluate().isNotEmpty,
          );
        }

        final layout = (await tester.runAsync(() async {
          final whole = (await doc.selectTableCells(
            doc.info!, page: 0, anchor: setup.anchor, all: true,
          ))!;
          final last = (await doc.selectTableCells(
            doc.info!,
            page: 0,
            anchor: setup.anchor,
            range: (startRow: 1, startColumn: 1, endRow: 1, endColumn: 1),
          ))!;
          Rect rect(NativeCellBounds bounds) =>
              Rect.fromLTWH(bounds.x, bounds.y, bounds.width, bounds.height);
          return (
            table: whole.bounds.map(rect).reduce((a, b) => a.expandToInclude(b)),
            last: rect(last.bounds.single).center,
          );
        }))!;
        final preview = find.byKey(const ValueKey('table-cell-preview'));
        await tester.ensureVisible(preview);
        final viewport = tester.getRect(preview);
        final dimensions =
            applyBoxFit(BoxFit.contain, layout.table.size, viewport.size).destination;
        final fitted = Alignment.center.inscribe(dimensions, viewport);
        final corner = fitted.topLeft +
            (layout.last - layout.table.topLeft) *
                (fitted.width / layout.table.width);
        for (final count in [1, 2]) {
          await tester.tapAt(corner);
          await _waitFor(
            tester,
            () => find.text('개별 셀 $count개').evaluate().isNotEmpty,
          );
        }

        await tester.ensureVisible(next);
        await tester.tap(next);
        final background = find.byKey(const ValueKey('배경'));
        await _waitFor(
          tester,
          () => finished || background.evaluate().isNotEmpty,
        );
        expect(failure, isNull);
        await tester.pumpAndSettle();
        await tester.tap(background);
        await tester.pumpAndSettle();
        await tester.tap(find.text('색 채우기').last);
        await tester.pumpAndSettle();
        await tester.enterText(find.widgetWithText(TextField, '배경색'), colour);
        await tester.tap(find.text('적용'));
        await _waitFor(tester, () => finished);
        expect(failure, isNull);
        await tester.runAsync(() async {
          expect(await readCellColours(), [
            colour,
            original[1],
            original[2],
            colour,
          ]);
          await doc.request('undo');
          expect(await readCellColours(), original);
        });
      } finally {
        await tester.pumpWidget(const SizedBox.shrink());
        await tester.runAsync(doc.dispose);
      }
    },
    variant: platforms,
    skip:
        _owner.isEmpty ||
        _native.isEmpty ||
        !const bool.fromEnvironment('RHWP_TEST_EXPLICIT_CELLS'),
  );

  for (final size in [2, 32]) {
    testWidgets(
      'confirm a ${size}x$size coordinate range without fetching unused outlines',
      (tester) async {
        final document = (await tester.runAsync(() async {
          final transport = await NativeOwnerTransport.connect(
            dispatcherLibrary: _owner,
            nativeLibrary: _native,
          );
          final doc = await NativeDocument.connect(transport);
          await doc.newDocument();
          await _beginAtPageStart(doc);
          await doc.request('executeCommand', {
            'command': {
              'command': 'createTable',
              'rows': size,
              'columns': size,
            },
          });
          return doc;
        }))!;
        final initial = document.info!;
        final anchor = initial.selection!['focus'] as Map<String, Object?>;
        final probe = _CellQueryProbe(document);
        final compact =
            document.transport.capabilities['tableCellSelectionSummary'] ==
            true;
        if (const bool.fromEnvironment('RHWP_TEST_CELL_SUMMARY')) {
          expect(compact, isTrue);
        }
        var finished = false;
        Object? failure;
        try {
          await tester.pumpWidget(
            MaterialApp(
              home: Builder(
                builder: (context) => TextButton(
                  child: const Text('범위'),
                  onPressed: () =>
                      editMobileCellBlock(
                        context,
                        probe,
                        initial,
                        0,
                        anchor,
                      ).then<void>(
                        (_) => finished = true,
                        onError: (Object e) {
                          failure = e;
                          finished = true;
                        },
                      ),
                ),
              ),
            ),
          );
          await tester.tap(find.text('범위'));
          await _waitFor(
            tester,
            () => finished || find.text('셀 범위 선택').evaluate().isNotEmpty,
          );
          expect(failure, isNull);
          await tester.pumpAndSettle();
          expect(probe.queries.first.fields, isNot(contains('summaryOnly')));
          expect(probe.queries.first.selection['bounds'], isNotEmpty);
          if (size == 2) {
            final preview = probe.queries.last;
            expect(preview.fields['all'], isTrue);
            expect(preview.fields, isNot(contains('summaryOnly')));
            expect(preview.selection['bounds'], hasLength(4));
            await tester.enterText(
              find.widgetWithText(TextField, '끝 행'),
              '$size',
            );
            await tester.enterText(
              find.widgetWithText(TextField, '끝 열'),
              '$size',
            );
          } else {
            expect(probe.queries, hasLength(1));
            await tester.tap(find.text('표 전체 선택'));
            await _waitFor(
              tester,
              () => find
                  .text('1행 1열 – $size행 $size열 · ${size * size}셀')
                  .evaluate()
                  .isNotEmpty,
            );
          }
          await tester.tap(find.text('다음'));
          await _waitFor(
            tester,
            () =>
                finished ||
                find.byKey(const ValueKey('배경')).evaluate().isNotEmpty,
          );
          expect(failure, isNull);
          await tester.pumpAndSettle();
          final requested = probe.queries.last;
          expect(requested.fields.containsKey('summaryOnly'), compact);
          if (compact) expect(requested.fields['summaryOnly'], isTrue);
          expect(requested.selection['selectedCellCount'], size * size);
          await tester.runAsync(
            () => probe.selectTableCells(
              initial,
              page: 0,
              anchor: anchor,
              range: (
                startRow: 0,
                startColumn: 0,
                endRow: size - 1,
                endColumn: size - 1,
              ),
            ),
          );
          final full = probe.queries.last;
          for (final key in [
            'anchor',
            'focus',
            'gridRange',
            'selectedCellCount',
          ]) {
            expect(requested.selection[key], full.selection[key], reason: key);
          }
          expect(full.selection['bounds'], isNotEmpty);
          if (compact) {
            expect(requested.selection['bounds'], isEmpty);
            expect(requested.selection['cellIndices'], isEmpty);
            if (size == 32) expect(requested.bytes * 10, lessThan(full.bytes));
          } else {
            expect(requested.selection['bounds'], full.selection['bounds']);
          }
          await tester.tap(find.text('취소'));
          await _waitFor(tester, () => finished);
          expect(document.info!.revision, initial.revision);
        } finally {
          await tester.pumpWidget(const SizedBox.shrink());
          await tester.runAsync(document.dispose);
        }
      },
      variant: platforms,
      skip:
          _owner.isEmpty ||
          _native.isEmpty ||
          !const bool.fromEnvironment('RHWP_TEST_CELL_FORMAT'),
    );
  }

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
      await document.request('replace', {'text': '표'});
      return document;
    }))!;
    final initial = document.info!;
    final focus = Map<String, Object?>.from(initial.selection!['focus'] as Map);
    final word = {'anchor': {...focus, 'scalarOffset': 0}, 'focus': focus};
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
      if (document.transport.capabilities['deleteTableAndPictureObjects'] ==
          true) {
        await tester.runAsync(() async {
          expect(focus['scalarOffset'], 1);
          await document.request('beginEdit', {'selection': word});
        });
        finished = false;
        await tester.tap(find.text('표 편집'));
        await _waitFor(
          tester,
          () => finished || find.text('표 삭제').evaluate().isNotEmpty,
        );
        expect(failure, isNull);
        await tester.pumpAndSettle();
        await tester.tap(find.text('표 삭제'));
        await _waitFor(tester, () => finished);
        expect(failure, isNull);
        await tester.runAsync(() async {
          expect(
            (document.info!.selection!['focus'] as Map)['cellPath'],
            isEmpty,
          );
          await document.request('undo');
          expect(document.info!.selection, word);
          final table =
              (await document.request('tableObject', {
                    'page': 0,
                    'position': focus,
                  }))['table']
                  as Map;
          expect(table['rowCount'], 2);
          expect((table['properties'] as Map)['repeatHeader'], isTrue);
          await document.request('redo');
          for (final format in ['hwp', 'hwpx']) {
            final copy = await document.prepareSave(format);
            await document.cancelSave(copy);
            final reopened = await document.openBytes(copy.bytes);
            final setup =
                (await document.request('pageSetup', {
                      'page': 0,
                    }, reopened))['pageSetup']
                    as Map;
            expect(
              (setup['startPosition'] as Map)['cellPath'],
              isEmpty,
              reason: format,
            );
          }
        });
      } else if (const bool.fromEnvironment('RHWP_TEST_OBJECT_ACTIONS')) {
        fail('Native runtime must support table deletion');
      }
    } finally {
      await tester.pumpWidget(const SizedBox.shrink());
      var disposed = false;
      document.dispose().then<void>((_) {
        disposed = true;
      });
      await _waitFor(tester, () => disposed);
    }
  }, variant: platforms, skip: _owner.isEmpty || _native.isEmpty);
}
