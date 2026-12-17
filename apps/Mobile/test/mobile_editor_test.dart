import 'dart:async';
import 'dart:convert';
import 'dart:io';
import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart' show LogicalKeyboardKey;
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_mobile/main.dart';
import 'package:rhwp_mobile/mobile_documents.dart';
import 'package:rhwp_mobile/mobile_tablet_toolbar.dart';
import 'package:rhwp_native_reference/rhwp_native_flutter.dart';

const _owner = String.fromEnvironment('RHWP_OWNER_LIBRARY');
const _native = String.fromEnvironment('RHWP_NATIVE_LIBRARY');
const _requiresNative = _owner == '' || _native == '';
const _hwpFixture =
    '../../samples/basic/issue2007_nested_cell_pagination_42065.hwp';
const _hwpxFixture =
    '../../samples/issue5599_oracle/3191107_leave_request_form.hwpx';

Future<NativeWorkerTransport> _connect() => NativeOwnerTransport.connect(
  dispatcherLibrary: _owner,
  nativeLibrary: _native,
);

class _DocumentTraffic implements NativeWorkerTransport {
  _DocumentTraffic(this.owner);

  final NativeWorkerTransport owner;
  final pageSizes = <int>[];
  final renders = <int>[];
  int infoRequests = 0;
  int cancelledSaves = 0;

  @override
  Map<String, Object?> get capabilities => owner.capabilities;

  @override
  Future<int> createWorker() => owner.createWorker();

  @override
  Future<Map<String, Object?>> hostRequest(
    Map<String, Object?> request, {
    Uint8List? data,
  }) {
    final command = request['command'];
    if (command is Map) {
      if (command['op'] == 'info') infoRequests++;
      if (command['op'] == 'cancelSave') cancelledSaves++;
      final page = command['page'];
      if (page is int) {
        switch (command['op']) {
          case 'pageSize':
            pageSizes.add(page);
          case 'renderRegion':
          case 'renderTiledRegion':
            renders.add(page);
        }
      }
    }
    return owner.hostRequest(request, data: data);
  }

  @override
  Future<Map<String, Object?>?> pollWorker(int worker) =>
      owner.pollWorker(worker);

  @override
  Future<Uint8List> copyAndReleaseBuffer(int buffer, int byteLength) =>
      owner.copyAndReleaseBuffer(buffer, byteLength);

  @override
  Future<void> releaseBuffer(int buffer) => owner.releaseBuffer(buffer);

  @override
  Future<void> close() => owner.close();
}

class _Documents extends MobileDocuments {
  _Documents(this.directory);

  final Directory directory;
  bool acceptSave = false;
  List<Uint8List> exports = [];
  ({String path, String name})? picked;
  ({String path, String name})? pending;
  void Function()? available;
  final printConfirmation = Completer<bool>();
  ({String path, String name, int pageCount})? printRequest;

  @override
  Future<Directory> dataDirectory() async => directory;

  @override
  Future<({String path, String name})?> pick() async {
    final file = picked;
    picked = null;
    return file;
  }

  @override
  Future<({String path, String name})?> takePending() async {
    final file = pending;
    pending = null;
    return file;
  }

  @override
  void watchOpenRequests(void Function()? onAvailable) =>
      available = onAvailable;

  @override
  Future<bool> export(String path, String name) async {
    exports.add(await File(path).readAsBytes());
    return acceptSave;
  }

  @override
  Future<bool> printPdf(String path, String name, int pageCount) {
    printRequest = (path: path, name: name, pageCount: pageCount);
    return printConfirmation.future;
  }
}

Future<void> _pumpUntil(WidgetTester tester, bool Function() ready) async {
  final timer = Stopwatch()..start();
  while (!ready() && timer.elapsed < const Duration(seconds: 45)) {
    await tester.pump(const Duration(milliseconds: 8));
    await tester.runAsync(
      () => Future<void>.delayed(const Duration(milliseconds: 5)),
    );
  }
  expect(
    ready(),
    isTrue,
    reason: tester
        .widgetList<Text>(find.byType(Text))
        .map((widget) => widget.data)
        .join('\n'),
  );
}

Future<T> _documentResult<T>(WidgetTester tester, Future<T> operation) async {
  var done = false;
  final result = operation.whenComplete(() => done = true);
  await _pumpUntil(tester, () => done);
  return result;
}

// The editing caret keeps painting while a menu transition runs.
Future<void> _pumpObjectMenu(WidgetTester tester) async {
  await tester.pump();
  await tester.pump(const Duration(milliseconds: 350));
}

Finder get _phoneEditMenu => find
    .byWidgetPredicate(
      (widget) =>
          widget is PopupMenuButton && widget.tooltip == '편집' && widget.enabled,
    )
    .hitTestable();

Finder get _objectInspector =>
    find.byKey(const ValueKey<String>('mobileObjectInspector'));

Future<void> _openPhoneObjectProperties(WidgetTester tester) async {
  await _pumpUntil(tester, () => _phoneEditMenu.evaluate().isNotEmpty);
  await tester.tap(_phoneEditMenu);
  await _pumpObjectMenu(tester);
  final properties = find.text('개체 속성');
  expect(properties, findsOneWidget);
  await tester.ensureVisible(properties);
  await tester.tap(properties);
}

Future<void> _withObjectApp(
  WidgetTester tester, {
  required bool picture,
  required Future<void> Function(NativeDocument, Map<String, Object?>) exercise,
}) async {
  tester.view.devicePixelRatio = 1;
  tester.view.physicalSize = picture
      ? const Size(420, 920)
      : const Size(1180, 900);
  addTearDown(tester.view.resetDevicePixelRatio);
  addTearDown(tester.view.resetPhysicalSize);
  final directory = (await tester.runAsync(
    () => Directory.systemTemp.createTemp('rhwp-object-entry-'),
  ))!;
  final file = File('${directory.path}/objects.hwpx');
  NativeDocument? opened;
  try {
    final target = (await tester.runAsync(() async {
      final doc = await NativeDocument.connect(await _connect());
      try {
        final initial = await doc.newDocument();
        final setup = await doc.request('pageSetup', {'page': 0}, initial);
        final start = (setup['pageSetup'] as Map)['startPosition'] as Map;
        await doc.request('beginEdit', {
          'selection': {'anchor': start, 'focus': start},
        });
        await doc.request('pasteText', {
          'text': '본문에서 누른 위치와 그림은 별개입니다. 본문 끝에 커서를 놓습니다.',
        });
        await doc.request('executeCommand', {
          'command': {'command': 'splitParagraph'},
        });
        Map<String, Object?> target;
        if (picture) {
          final focus = (await doc.refreshInfo()).selection!['focus'] as Map;
          target = {
            'section': focus['section'],
            'paragraph': focus['paragraph'],
            'control': 0,
          };
          const png =
              'iVBORw0KGgoAAAANSUhEUgAAAAQAAAACCAIAAADwyuo0AAAAEklEQVR42mN86KbMAANMDEgAAB/8AU6Xru/FAAAAAElFTkSuQmCC';
          await doc.insertPicture(base64Decode(png), doc.info!);
          await doc.request('executeCommand', {
            'command': {
              'command': 'resizePictureObject',
              'picture': target,
              'width': 18000,
              'height': 9000,
            },
          });
        } else {
          await doc.request('executeCommand', {
            'command': {'command': 'createTable', 'rows': 2, 'columns': 2},
          });
          target = Map<String, Object?>.from(
            (await doc.refreshInfo()).selection!['focus'] as Map,
          );
        }
        final prepared = await doc.prepareSave('hwpx');
        await doc.cancelSave(prepared);
        await file.writeAsBytes(prepared.bytes);
        return target;
      } finally {
        await doc.dispose();
      }
    }))!;
    final documents = _Documents(directory)
      ..pending = (path: file.path, name: 'objects.hwpx');
    await tester.pumpWidget(MobileApp(documents: documents, connect: _connect));
    final view = find.byType(NativeEditorView);
    await _pumpUntil(
      tester,
      () =>
          view.evaluate().isNotEmpty &&
          tester.widget<NativeEditorView>(view).pageViewports?.containsKey(0) ==
              true,
    );
    opened = tester.widget<NativeEditorView>(view).document;
    await _pumpUntil(
      tester,
      () => find
          .byWidgetPredicate(
            (widget) =>
                widget is PopupMenuButton &&
                widget.tooltip == '파일' &&
                widget.enabled,
          )
          .evaluate()
          .isNotEmpty,
    );
    await exercise(opened, target);
  } finally {
    await tester.pumpWidget(const SizedBox.shrink());
    if (opened != null) {
      var disposed = false;
      opened.dispose().then<void>((_) {
        disposed = true;
      });
      await _pumpUntil(tester, () => disposed);
    }
    await tester.runAsync(() => directory.delete(recursive: true));
  }
}

void main() {
  testWidgets(
    'phone object properties target the tapped picture and restore its original size',
    (tester) async {
      await _withObjectApp(
        tester,
        picture: true,
        exercise: (doc, target) async {
          Future<Map> pictureProperties(NativeDocument document) async {
            final reply = await document.request('pictureObject', {
              'page': 0,
              'address': target,
            });
            return reply['picture'] as Map;
          }

          final picture = await _documentResult(tester, pictureProperties(doc));
          final props = picture['properties'] as Map;
          expect(props['width'], isNot(props['originalWidth']));
          final initial = doc.info!.revision;
          final editor = find.byType(NativeEditorView);
          NativePageViewport getPage() =>
              tester.widget<NativeEditorView>(editor).pageViewports![0]!;
          Offset pictureCenter() =>
              tester.getTopLeft(editor) +
              getPage().rectangle(picture['bounds'] as Map).center;
          await tester.tapAt(pictureCenter());
          await _openPhoneObjectProperties(tester);
          await _pumpUntil(
            tester,
            () => find.text('그림 속성').evaluate().isNotEmpty,
          );
          expect(find.byType(AlertDialog), findsOneWidget);
          expect(_objectInspector, findsNothing);
          expect(
            find.textContaining(
              props['treatAsChar'] == true ? '글자처럼 취급' : '떠 있는 그림',
            ),
            findsOneWidget,
          );
          await tester.tap(find.text('취소'));
          await _pumpObjectMenu(tester);
          expect(doc.info!.revision, initial);

          final caret = await _documentResult(
            tester,
            doc.request('caretRect', {
              'position': {
                'section': 0,
                'paragraph': 0,
                'scalarOffset': 28,
                'cellPath': [],
              },
            }),
          );
          await _pumpUntil(
            tester,
            () =>
                find.text('그림 속성').evaluate().isEmpty &&
                _phoneEditMenu.evaluate().isNotEmpty,
          );
          final page = getPage();
          final body = page.caret(caret['caret'] as Map).center;
          final nativeBody = page.toNative(body);
          final bodyHit = await _documentResult(
            tester,
            doc.request('pictureObjectAt', {
              'page': 0,
              'x': nativeBody.dx,
              'y': nativeBody.dy,
            }),
          );
          expect(bodyHit['picture'], isNull);
          await tester.tapAt(tester.getTopLeft(editor) + body);
          await _openPhoneObjectProperties(tester);
          await _pumpUntil(
            tester,
            () => find.textContaining('표 셀을 눌러 주세요').evaluate().isNotEmpty,
          );
          expect(find.text('그림 속성'), findsNothing);
          expect(doc.info!.revision, initial);
          await _pumpUntil(tester, () => _phoneEditMenu.evaluate().isNotEmpty);
          await _pumpObjectMenu(tester);

          await tester.tapAt(pictureCenter());
          await _openPhoneObjectProperties(tester);
          await _pumpUntil(
            tester,
            () => find.text('그림 속성').evaluate().isNotEmpty,
          );
          await _pumpObjectMenu(tester);
          await tester.tap(find.text('원본 크기로'));
          await tester.pump();
          await tester.tap(find.text('적용'));
          await _pumpUntil(tester, () => doc.info!.revision > initial);
          final restored = await _documentResult(tester, () async {
            final saved = await doc.prepareSave('hwpx');
            await doc.cancelSave(saved);
            await doc.openBytes(saved.bytes);
            return (await pictureProperties(doc))['properties'] as Map;
          }());
          expect(restored['width'], props['originalWidth']);
          expect(restored['height'], props['originalHeight']);
        },
      );
    },
    skip: _requiresNative,
  );

  testWidgets('tablet table properties and resize stay beside the document', (
    tester,
  ) async {
    await _withObjectApp(
      tester,
      picture: false,
      exercise: (doc, position) async {
        final editor = find.byType(NativeEditorView);
        final toolbar = find.byType(MobileTabletToolbar);
        Finder inInspector(Finder matching) =>
            find.descendant(of: _objectInspector, matching: matching);

        void expectInlineInspector() {
          expect(_objectInspector, findsOneWidget);
          expect(find.byType(AlertDialog), findsNothing);
          expect(find.byType(SimpleDialog), findsNothing);
          expect(editor, findsOneWidget);
          expect(tester.widget<NativeEditorView>(editor).document, same(doc));
          final canvas = tester.getRect(editor);
          final inspector = tester.getRect(_objectInspector);
          expect(canvas.width, greaterThan(0));
          expect(inspector.width, greaterThan(0));
          expect(canvas.right, lessThanOrEqualTo(inspector.left + 1));
        }

        Future<void> openTableProperties() async {
          final caret = await _documentResult(
            tester,
            doc.request('caretRect', {'position': position}),
          );
          await _pumpUntil(
            tester,
            () =>
                tester.widget<NativeEditorView>(editor).pageViewports?[0] !=
                null,
          );
          final page = tester
              .widget<NativeEditorView>(editor)
              .pageViewports![0]!;
          await tester.tapAt(
            tester.getTopLeft(editor) +
                page.caret(caret['caret'] as Map).center,
          );
          await tester.tap(
            find.descendant(of: toolbar, matching: find.text('편집')),
          );
          await _pumpObjectMenu(tester);
          final command = find.byTooltip('개체 속성');
          expect(command, findsOneWidget);
          await tester.tap(command);
          await _pumpUntil(
            tester,
            () => inInspector(find.text('표 속성')).evaluate().isNotEmpty,
          );
          expectInlineInspector();
        }

        await openTableProperties();
        expect(inInspector(find.textContaining('2행 × 2열')), findsOneWidget);
        await tester.binding.handlePopRoute();
        await _pumpUntil(tester, () => _objectInspector.evaluate().isEmpty);
        expect(tester.widget<NativeEditorView>(editor).document, same(doc));

        await openTableProperties();
        final resize = inInspector(find.text('표 크기 조절'));
        await tester.ensureVisible(resize);
        await tester.tap(resize);
        final width = inInspector(
          find.widgetWithText(TextFormField, '너비 (mm)'),
        );
        await _pumpUntil(tester, () => width.evaluate().isNotEmpty);
        expectInlineInspector();
        expect(
          inInspector(find.widgetWithText(TextFormField, '높이 (mm)')),
          findsOneWidget,
        );
        final beforeClose = doc.info!.revision;
        await tester.enterText(width, '25');
        await tester.tap(inInspector(find.byTooltip('속성 패널 닫기')));
        await _pumpUntil(tester, () => _objectInspector.evaluate().isEmpty);
        expect(editor, findsOneWidget);
        expect(doc.info!.revision, beforeClose);

        await openTableProperties();
        final textCaret = await _documentResult(tester, () async {
          final page = await doc.request('pageSetup', {'page': 0});
          final start = (page['pageSetup'] as Map)['startPosition'];
          return (await doc.request('caretRect', {'position': start}))['caret']
              as Map;
        }());
        final dockedPage = tester
            .widget<NativeEditorView>(editor)
            .pageViewports![0]!;
        await tester.tapAt(
          tester.getTopLeft(editor) + dockedPage.caret(textCaret).center,
        );
        await _pumpUntil(tester, () => _objectInspector.evaluate().isEmpty);
        expect(doc.info!.revision, beforeClose);

        await openTableProperties();
        final spacingOption = inInspector(find.text('셀 간격, 여백 및 쪽 나눔'));
        await tester.ensureVisible(spacingOption);
        await tester.tap(spacingOption);
        final spacingField = inInspector(
          find.widgetWithText(TextFormField, '셀 간격 (mm)'),
        );
        await _pumpUntil(tester, () => spacingField.evaluate().isNotEmpty);
        expectInlineInspector();
        await tester.enterText(spacingField, '1.25');
        final before = doc.info!.revision;
        final apply = inInspector(find.text('적용'));
        await tester.ensureVisible(apply);
        await tester.tap(apply);
        await _pumpUntil(tester, () => doc.info!.revision > before);
        final spacing = await _documentResult(tester, () async {
          final saved = await doc.prepareSave('hwpx');
          await doc.cancelSave(saved);
          await doc.openBytes(saved.bytes);
          final reply = await doc.request('tableObject', {
            'page': 0,
            'position': position,
          });
          return ((reply['table'] as Map)['properties'] as Map)['cellSpacing'];
        }());
        expect(spacing, (1.25 * 7200 / 25.4).round());
      },
    );
  }, skip: _requiresNative);
  testWidgets('home title and document actions stay centered after resize', (
    tester,
  ) async {
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.resetDevicePixelRatio);
    addTearDown(tester.view.resetPhysicalSize);
    for (final size in [const Size(390, 844), const Size(1180, 820)]) {
      tester.view.physicalSize = size;
      await tester.pumpWidget(const MobileApp());
      await tester.pump();
      final center = tester.getRect(find.byType(Scaffold)).center.dx;
      for (final widget in [
        find.text('RHWP'),
        find.widgetWithText(FilledButton, '문서 열기'),
        find.widgetWithText(TextButton, '내 문서'),
      ]) {
        expect(tester.getCenter(widget).dx, closeTo(center, 1));
      }
    }
  });

  test('private library saves in place, detects changes and keeps provider copies separate', () async {
    final directory = await Directory.systemTemp.createTemp(
      'rhwp-mobile-files-',
    );
    addTearDown(() => directory.delete(recursive: true));
    final documents = _Documents(directory);
    final document = await NativeDocument.connect(await _connect());
    addTearDown(document.dispose);
    await document.newDocument();
    final initial = await document.prepareSave('hwpx');
    final sourceBytes = Uint8List.fromList(initial.bytes);
    await document.cancelSave(initial);

    final source = await File('${directory.path}/provider.hwpx')
        .writeAsBytes(sourceBytes);
    final files = NativeFileStore(document);
    await files.openPath(source.path);
    final editor = NativeEditorController(document);
    addTearDown(editor.dispose);
    var active = editor;
    await editor.initialize();
    await editor.setEditingValue(
      const TextEditingValue(
        text: '저장할 한글',
        selection: TextSelection.collapsed(offset: 6),
      ),
    );
    final checkpoint = document.info!;
    var decision = NativeUnsavedDecision.cancel;
    final lifecycle = NativeDocumentLifecycle(
      files: files,
      document: document,
      settleInput: () => active.focusLost(),
      confirmUnsaved: (_) async => decision,
      saveCheckpoint: (observed) => documents.saveToLibrary(
        files: files,
        checkpoint: observed,
        name: '편집본.hwpx',
        format: 'hwpx',
        approveLoss: (_) async => false,
      ),
    );
    addTearDown(lifecycle.dispose);

    final recovery = await files.writeRecovery(
      directory.path,
      lossless: true,
      requireSettled: true,
      privatePublication: true,
    );
    expect(recovery, isNotNull);
    final pdf = await document.exportPdf(firstPage: 0, pageCount: 1);
    expect(String.fromCharCodes(pdf.take(5)), '%PDF-');
    expect(document.info!.isDirty, isTrue);

    Future<bool> exportCopy() => exportMobileDocument(
      document: document,
      checkpoint: checkpoint,
      documents: documents,
      name: '사본.hwpx',
      format: 'hwpx',
      approveLoss: (_) async => false,
    );
    expect(await exportCopy(), isFalse);
    documents.acceptSave = true;
    expect(await exportCopy(), isTrue);
    expect(document.info!.documentId, checkpoint.documentId);
    expect(document.info!.isDirty, isTrue);
    expect(documents.exports, hasLength(2));
    expect(await lifecycle.newDocument(), isFalse);
    expect(await File(recovery!).exists(), isTrue);
    expect(
      await directory
          .list()
          .where(
            (entry) =>
                entry is Directory && entry.path.contains('rhwp-export-'),
          )
          .isEmpty,
      isTrue,
    );

    final library = await Directory('${directory.path}/rhwp-documents')
        .create();
    final existing = await File('${library.path}/편집본.hwpx')
        .writeAsBytes(sourceBytes);
    expect(await lifecycle.save(), isTrue);
    final target = File('${library.path}/편집본 (2).hwpx');
    expect(files.sourcePath, target.path);
    expect(document.info!.isDirty, isFalse);
    final firstSave = await target.readAsBytes();
    expect(await source.readAsBytes(), orderedEquals(sourceBytes));

    await editor.setEditingValue(
      const TextEditingValue(
        text: '다시 저장할 한글',
        selection: TextSelection.collapsed(offset: 9),
      ),
    );
    expect(await lifecycle.save(), isTrue);
    expect(files.sourcePath, target.path);
    expect(await target.readAsBytes(), isNot(orderedEquals(firstSave)));
    expect(await existing.readAsBytes(), orderedEquals(sourceBytes));
    expect((await documents.listLibrary()).map((file) => file.path), [
      target.path,
      existing.path,
    ]);

    expect(await lifecycle.openPath(target.path), isTrue);
    final reopened = NativeEditorController(document);
    addTearDown(reopened.dispose);
    await reopened.initialize();
    active = reopened;
    expect(reopened.value.text, '다시 저장할 한글');
    await reopened.setEditingValue(
      const TextEditingValue(
        text: '외부 변경 검사',
        selection: TextSelection.collapsed(offset: 8),
      ),
    );
    await target.writeAsBytes(sourceBytes);
    await expectLater(lifecycle.save(), throwsA(isA<NativeFileChanged>()));
    expect(await target.readAsBytes(), orderedEquals(sourceBytes));
    expect(document.info!.isDirty, isTrue);

    decision = NativeUnsavedDecision.discard;
    expect(await lifecycle.openPath(recovery, recovery: true), isTrue);
    final restored = NativeEditorController(document);
    addTearDown(restored.dispose);
    await restored.initialize();
    expect(restored.value.text, '저장할 한글');
    expect(document.info!.isDirty, isTrue);
    expect(files.sourcePath, isNull);
  }, skip: _requiresNative);

  testWidgets(
    'mobile picker, library, external activation and tablet toolbar share the editor',
    (tester) async {
      tester.view.physicalSize = const Size(390, 844);
      tester.view.devicePixelRatio = 1;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);
      final directory = (await tester.runAsync(
        () => Directory.systemTemp.createTemp('rhwp-mobile-editor-'),
      ))!;
      final documents = _Documents(directory);
      NativeDocument? document;
      bool fileOpenComplete() =>
          find.byType(LinearProgressIndicator).evaluate().isEmpty;
      try {
        const pickedName = '선택한 문서.hwp';
        final picked = (await tester.runAsync(
          () => File(_hwpFixture).copy('${directory.path}/picked.hwp'),
        ))!;
        documents.picked = (path: picked.path, name: pickedName);
        await tester.pumpWidget(
          MobileApp(connect: _connect, documents: documents),
        );
        final openDocument = find.widgetWithText(FilledButton, '문서 열기');
        await _pumpUntil(
          tester,
          () => tester.widget<FilledButton>(openDocument).onPressed != null,
        );
        expect(find.textContaining('샘플'), findsNothing);
        expect(find.byType(MobileTabletToolbar), findsNothing);

        await tester.tap(openDocument);
        final view = find.byType(NativePagedDocumentView);
        await _pumpUntil(tester, () => view.evaluate().isNotEmpty);
        document = tester.widget<NativePagedDocumentView>(view).document;
        final ready = find.byKey(const ValueKey('nativeViewportReady'));
        await _pumpUntil(
          tester,
          () => ready.evaluate().isNotEmpty && fileOpenComplete(),
        );
        expect(find.text('$pickedName · 1 / 17'), findsOneWidget);
        expect(find.byType(MobileTabletToolbar), findsNothing);
        expect(await tester.runAsync(picked.exists), isFalse);
        final first = document.info!.documentId;
        expect(document.info!.isDirty, isFalse);

        final previous = document;
        final saved = (await tester.runAsync(() async {
          final library = await Directory('${directory.path}/rhwp-documents')
              .create();
          return File(_hwpxFixture).copy('${library.path}/저장한 문서.hwpx');
        }))!;
        await tester.tap(find.byTooltip('파일'));
        await tester.pumpAndSettle();
        await tester.tap(find.text('내 문서'));
        final libraryFile = find.text('저장한 문서.hwpx');
        await _pumpUntil(tester, () => libraryFile.evaluate().isNotEmpty);
        await tester.pump(const Duration(milliseconds: 300));
        await tester.tap(libraryFile);
        await _pumpUntil(
          tester,
          () =>
              ready.evaluate().isNotEmpty &&
              fileOpenComplete() &&
              previous.info!.documentId != first &&
              find.text('저장한 문서.hwpx · 1 / 1').evaluate().isNotEmpty,
        );
        final libraryDocumentId = previous.info!.documentId;
        expect(await tester.runAsync(saved.exists), isTrue);

        final staged = (await tester.runAsync(
          () => File(_hwpxFixture).copy('${directory.path}/external.hwpx'),
        ))!;
        documents.pending = (path: staged.path, name: '파일 앱에서 연 문서.hwpx');
        documents.available!.call();
        await _pumpUntil(
          tester,
          () =>
              ready.evaluate().isNotEmpty &&
              fileOpenComplete() &&
              previous.info!.documentId != libraryDocumentId &&
              find.text('파일 앱에서 연 문서.hwpx · 1 / 1').evaluate().isNotEmpty,
        );
        expect(previous.info!.isDirty, isFalse);
        expect(await tester.runAsync(staged.exists), isFalse);

        await tester.tap(find.byTooltip('찾기 및 바꾸기'));
        final query = find.widgetWithText(TextField, '찾을 내용');
        await _pumpUntil(tester, () => query.evaluate().isNotEmpty);
        await tester.pump(const Duration(milliseconds: 300));
        await tester.enterText(query, '생년월일');
        await tester.tap(find.text('찾기'));
        await _pumpUntil(
          tester,
          () => find.textContaining('1 / 2').evaluate().isNotEmpty,
        );

        await tester.tapAt(const Offset(18, 40));
        await _pumpUntil(tester, () => query.evaluate().isEmpty);
        await tester.tap(find.byTooltip('파일'));
        await tester.pumpAndSettle();
        await tester.tap(find.text('인쇄'));
        await _pumpUntil(
          tester,
          () => find.text('인쇄할 쪽').evaluate().isNotEmpty,
        );
        await tester.pump(const Duration(milliseconds: 300));
        await tester.tap(find.text('적용'));
        await _pumpUntil(tester, () => documents.printRequest != null);
        expect(find.byType(LinearProgressIndicator), findsOneWidget);
        final printRequest = documents.printRequest!;
        expect(printRequest.name, '파일 앱에서 연 문서.pdf');
        expect(printRequest.pageCount, 1);
        final pdf = File(printRequest.path);
        final bytes = await tester.runAsync(pdf.readAsBytes);
        expect(String.fromCharCodes(bytes!.take(5)), '%PDF-');

        final printingDocumentId = previous.info!.documentId;
        final queued = (await tester.runAsync(
          () => saved.copy('${directory.path}/queued.hwpx'),
        ))!;
        documents.pending = (path: queued.path, name: '인쇄 중 전달된 문서.hwpx');
        documents.available!.call();
        await tester.pump(const Duration(milliseconds: 300));
        expect(previous.info!.documentId, printingDocumentId);
        expect(documents.pending, isNotNull);
        documents.printConfirmation.complete(false);
        await _pumpUntil(
          tester,
          () =>
              ready.evaluate().isNotEmpty &&
              fileOpenComplete() &&
              previous.info!.documentId != printingDocumentId &&
              find.text('인쇄 중 전달된 문서.hwpx · 1 / 1').evaluate().isNotEmpty,
        );
        expect(previous.info!.isDirty, isFalse);
        expect(await tester.runAsync(queued.exists), isFalse);
        expect(await tester.runAsync(pdf.exists), isFalse);

        final sameDocumentId = previous.info!.documentId;
        tester.view.physicalSize = const Size(800, 1080);
        await _pumpUntil(
          tester,
          () => find.byType(MobileTabletToolbar).evaluate().isNotEmpty,
        );
        final tabletFind = find.byKey(MobileToolbarAction.find.key);
        expect(tabletFind, findsOneWidget);
        expect(tester.widget<IconButton>(tabletFind).onPressed, isNotNull);
        expect(
          tester.widget<NativePagedDocumentView>(view).document,
          same(previous),
        );
        expect(previous.info!.documentId, sameDocumentId);
        expect(tester.getSize(find.byType(MobileTabletToolbar)).height, 48);

        // The View group reaches the same Native page setup as the edit menu.
        await tester.tap(find.text('보기'));
        await tester.pump();
        final pageSetup = find.byKey(MobileToolbarAction.pageSetup.key);
        expect(pageSetup, findsOneWidget);
        await tester.tap(pageSetup);
        await _pumpUntil(
          tester,
          () => find.byType(AlertDialog).evaluate().isNotEmpty,
        );
        expect(find.text('폭 (mm)'), findsOneWidget);
        await tester.tap(find.text('취소'));
        await _pumpUntil(tester, fileOpenComplete);

        // A fresh app can reopen the picker copy after the provider grant and
        // the original staged file are gone.
        await tester.tap(find.byTooltip('파일'));
        await tester.pumpAndSettle();
        await tester.tap(find.text('문서 닫기'));
        await _pumpUntil(
          tester,
          () => find.text('최근 문서').evaluate().isNotEmpty && fileOpenComplete(),
        );
        await tester.pumpWidget(const SizedBox.shrink());
        await tester.pumpWidget(
          MobileApp(connect: _connect, documents: documents),
        );
        final recent = find.widgetWithText(ListTile, pickedName);
        await _pumpUntil(tester, () => recent.evaluate().isNotEmpty);
        await tester.ensureVisible(recent);
        await tester.tap(recent);
        await _pumpUntil(
          tester,
          () => find.text('1 / 17').evaluate().isNotEmpty && fileOpenComplete(),
        );
        document = tester.widget<NativePagedDocumentView>(view).document;
        expect(document.info!.isDirty, isFalse);
      } finally {
        if (!documents.printConfirmation.isCompleted) {
          documents.printConfirmation.complete(false);
        }
        await tester.pumpWidget(const SizedBox.shrink());
        await tester.pump();
        final closing = document?.dispose();
        if (closing != null) {
          var disposed = false;
          unawaited(closing.then((_) => disposed = true));
          await _pumpUntil(tester, () => disposed);
        }
        await tester.runAsync(() => directory.delete(recursive: true));
      }
    },
    skip: _requiresNative,
  );
  testWidgets(
    'settled typing keeps tablet controls, platform state and idle recovery quiet',
    (tester) async {
      tester.view.physicalSize = const Size(900, 1000);
      tester.view.devicePixelRatio = 1;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);
      final directory = (await tester.runAsync(
        () => Directory.systemTemp.createTemp('rhwp-mobile-feedback-'),
      ))!;
      final traffic = _DocumentTraffic((await tester.runAsync(_connect))!);
      NativeDocument? opened;
      try {
        await tester.pumpWidget(
          MobileApp(
            connect: () async => traffic,
            documents: _Documents(directory),
          ),
        );
        final open = find.widgetWithText(FilledButton, '문서 열기');
        await _pumpUntil(
          tester,
          () => tester.widget<FilledButton>(open).onPressed != null,
        );
        await tester.tap(find.byTooltip('파일'));
        await tester.pumpAndSettle();
        await tester.tap(find.text('새 문서'));
        final ready = find.byKey(const ValueKey('nativeViewportReady'));
        await _pumpUntil(tester, () => ready.evaluate().isNotEmpty);
        final document = tester
            .widget<NativePagedDocumentView>(
              find.byType(NativePagedDocumentView),
            )
            .document;
        opened = document;
        final editorView = find.byType(NativeEditorView);
        await tester.tapAt(
          tester.getTopLeft(editorView) + const Offset(90, 100),
        );
        await _pumpUntil(tester, () => tester.testTextInput.isVisible);

        var text = '';
        final toolbar = find.byType(MobileTabletToolbar);
        final expectedRebuilds = document.info!.isDirty ? 0 : 1;
        final builds = <MobileTabletToolbar>{tester.widget(toolbar)};
        final initialInputs = tester.testTextInput.log.length;
        for (final letter in '성능확인테스트입니다'.split('')) {
          text += letter;
          final revision = document.info!.revision;
          tester.testTextInput.updateEditingValue(
            TextEditingValue(
              text: text,
              selection: TextSelection.collapsed(offset: text.length),
            ),
          );
          await _pumpUntil(tester, () => document.info!.revision > revision);
          for (var frame = 0; frame < 6; frame++) {
            await tester.pump(const Duration(milliseconds: 8));
            await tester.runAsync(
              () => Future<void>.delayed(const Duration(milliseconds: 2)),
            );
          }
          builds.add(tester.widget(toolbar));
        }
        final echoed = tester.testTextInput.log
            .skip(initialInputs)
            .where((event) => event.method == 'TextInput.setEditingState')
            .length;
        Future<void> elapseRecoveryInterval() async {
          await tester.pump(const Duration(seconds: 1));
          for (var frame = 0; frame < 16; frame++) {
            await tester.pump(const Duration(milliseconds: 8));
            await tester.runAsync(
              () => Future<void>.delayed(const Duration(milliseconds: 3)),
            );
          }
        }

        await elapseRecoveryInterval();
        await _pumpUntil(tester, () => traffic.cancelledSaves > 0);
        // A settled editor or a reopened tool may observe the same revision.
        var refreshed = false;
        unawaited(document.refreshInfo().then((_) => refreshed = true));
        await _pumpUntil(tester, () => refreshed);
        final first = traffic.infoRequests;
        for (var second = 0; second < 4; second++) {
          await elapseRecoveryInterval();
        }
        final idle = traffic.infoRequests - first;
        final recoveries = (await tester.runAsync(
          () =>
              NativeFileStore.recoveryFiles('${directory.path}/rhwp-recovery')
                  .toList(),
        ))!;
        expect(recoveries, hasLength(1));
        final measurements = (builds.length - 1, echoed, idle);
        expect(measurements, (
          expectedRebuilds,
          0,
          0,
        ), reason: 'toolbar replacements, IME echoes, idle info requests');

        final beforeMove = tester.testTextInput.log.length;
        await tester.sendKeyEvent(LogicalKeyboardKey.arrowLeft);
        await _pumpUntil(
          tester,
          () => tester.testTextInput.log
              .skip(beforeMove)
              .any(
                (event) =>
                    event.method == 'TextInput.setEditingState' &&
                    event.arguments['text'] == text &&
                    event.arguments['selectionExtent'] == text.length - 1,
              ),
        );
      } finally {
        await tester.pumpWidget(const SizedBox.shrink());
        await tester.pump(const Duration(milliseconds: 500));
        final closing = opened?.dispose();
        if (closing != null) {
          var disposed = false;
          unawaited(closing.then((_) => disposed = true));
          await _pumpUntil(tester, () => disposed);
        }
        await tester.runAsync(() => directory.delete(recursive: true));
      }
    },
    skip: _requiresNative,
  );
  for (final size in [const Size(390, 640), const Size(800, 1000)]) {
    testWidgets(
      'scrolling updates pages and retracts the document bars at ${size.width}dp',
      (tester) async {
        tester.view.physicalSize = size;
        tester.view.devicePixelRatio = 1;
        addTearDown(tester.view.resetPhysicalSize);
        addTearDown(tester.view.resetDevicePixelRatio);
        final directory = (await tester.runAsync(
          () => Directory.systemTemp.createTemp('rhwp-scroll-chrome-'),
        ))!;
        NativeDocument? doc;
        try {
          final file = (await tester.runAsync(
            () => File(_hwpFixture).copy('${directory.path}/scrolled.hwp'),
          ))!;
          final documents = _Documents(directory)
            ..pending = (path: file.path, name: '스크롤.hwp');
          await tester.pumpWidget(
            MobileApp(connect: _connect, documents: documents),
          );
          final ready = find.byKey(const ValueKey('nativeViewportReady'));
          await _pumpUntil(tester, () => ready.evaluate().isNotEmpty);
          final viewport = find.byType(NativePagedDocumentView);
          final view = tester.widget<NativePagedDocumentView>(viewport);
          doc = view.document;
          final controller = view.controller!;
          final expanded = tester.getRect(viewport);
          final reveal = find.byTooltip('상단 도구 표시').hitTestable();
          final fileMenu = find.byTooltip('파일').hitTestable();
          expect(fileMenu, findsOneWidget);

          controller.jumpToPage(1);
          await _pumpUntil(
            tester,
            () => tester.widget<Text>(ready).data!.contains('2 / 17'),
          );
          expect(fileMenu, findsOneWidget);
          controller.jumpToPage(0);
          await _pumpUntil(
            tester,
            () => tester.widget<Text>(ready).data!.contains('1 / 17'),
          );

          final finger = await tester.startGesture(tester.getCenter(viewport));
          await finger.moveBy(const Offset(0, -64));
          await tester.pump();
          await finger.moveBy(const Offset(0, -64));
          await tester.pump();
          await tester.pump(const Duration(milliseconds: 240));
          expect(reveal, findsOneWidget);
          expect(fileMenu, findsNothing);
          final reading = tester.getRect(viewport);
          expect(reading.top, lessThan(expanded.top));
          expect(reading.bottom, closeTo(expanded.bottom, .01));
          for (var i = 0; i < 30 && controller.currentPage < 1; i++) {
            await finger.moveBy(const Offset(0, -64));
            await tester.pump(const Duration(milliseconds: 16));
          }
          await tester.pump();
          expect(controller.currentPage, greaterThan(0));
          expect(
            tester.widget<Text>(ready).data,
            '${controller.currentPage + 1} / 17',
          );
          await finger.moveBy(const Offset(0, 80));
          await tester.pump();
          await tester.pump(const Duration(milliseconds: 240));
          expect(fileMenu, findsOneWidget);
          expect(reveal, findsNothing);
          await finger.moveBy(const Offset(0, -80));
          await tester.pump();
          await tester.pump(const Duration(milliseconds: 240));
          await finger.up();
          await tester.tap(reveal);
          await tester.pump();
          await tester.pump(const Duration(milliseconds: 240));
          expect(fileMenu, findsOneWidget);
          expect(tester.getRect(viewport), expanded);

          // The system keyboard changes layout without scrolling the document.
          tester.view.viewInsets = const FakeViewPadding(bottom: 160);
          await tester.pump();
          expect(fileMenu, findsOneWidget);
          tester.view.resetViewInsets();
          await tester.pump();
          final nextDrag = await tester.startGesture(
            tester.getCenter(viewport),
          );
          await nextDrag.moveBy(const Offset(0, -70));
          await tester.pump();
          await nextDrag.moveBy(const Offset(0, -70));
          await tester.pump();
          await nextDrag.up();
          await tester.pump(const Duration(milliseconds: 240));
          expect(reveal, findsOneWidget);

          final nextFile = (await tester.runAsync(
            () => File(_hwpxFixture).copy('${directory.path}/replacement.hwpx'),
          ))!;
          documents.pending = (path: nextFile.path, name: '새로 연 문서.hwpx');
          documents.available!.call();
          await _pumpUntil(
            tester,
            () =>
                ready.evaluate().isNotEmpty &&
                (tester.widget<Text>(ready).data?.contains('1 / 1') ?? false),
          );
          await tester.pump(const Duration(milliseconds: 240));
          expect(fileMenu, findsOneWidget);
          expect(reveal, findsNothing);
        } finally {
          await tester.pumpWidget(const SizedBox.shrink());
          await tester.pump();
          final closing = doc?.dispose();
          if (closing != null) {
            var disposed = false;
            unawaited(closing.then((_) => disposed = true));
            await _pumpUntil(tester, () => disposed);
          }
          await tester.runAsync(() => directory.delete(recursive: true));
        }
      },
      skip: _requiresNative,
    );
  }
  testWidgets(
    '383-page document stays continuous and measures only nearby pages',
    (tester) async {
      tester.view.physicalSize = const Size(390, 640);
      tester.view.devicePixelRatio = 1;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);
      final directory = (await tester.runAsync(
        () => Directory.systemTemp.createTemp('rhwp-mobile-long-'),
      ))!;
      late _DocumentTraffic traffic;
      NativeDocument? document;
      try {
        final longPath = '${directory.path}${Platform.pathSeparator}long.hwpx';
        final fixture = (await tester.runAsync(
          () => Process.run('python3', [
            'tool/prepare_smoke_fixtures.py',
            '--long-document',
            longPath,
          ]),
        ))!;
        expect(fixture.exitCode, 0, reason: '${fixture.stderr}');
        final documents = _Documents(directory)
          ..pending = (path: longPath, name: '긴 문서.hwpx');
        await tester.pumpWidget(
          MobileApp(
            connect: () async => traffic = _DocumentTraffic(await _connect()),
            documents: documents,
          ),
        );
        final viewport = find.byType(NativePagedDocumentView);
        await _pumpUntil(tester, () => viewport.evaluate().isNotEmpty);
        final view = tester.widget<NativePagedDocumentView>(viewport);
        document = view.document;
        final ready = find.byKey(const ValueKey('nativeViewportReady'));
        await _pumpUntil(tester, () => ready.evaluate().isNotEmpty);
        expect(document.info!.pageCount, 383);
        expect(traffic.renders, contains(0));
        expect(traffic.pageSizes, everyElement(lessThanOrEqualTo(3)));
        expect(traffic.pageSizes.length, lessThanOrEqualTo(8));

        final originalViewport = tester.getRect(viewport);
        final progress = find.byType(LinearProgressIndicator);
        await tester.tap(ready);
        await tester.pump();
        expect(progress, findsNothing);
        final pageField = find.widgetWithText(TextFormField, '쪽 번호 (1~383)');
        await _pumpUntil(tester, () => pageField.evaluate().isNotEmpty);
        await tester.pump(const Duration(milliseconds: 300));
        expect(progress, findsNothing);
        expect(tester.getRect(viewport), originalViewport);
        await tester.tap(find.text('취소'));
        await _pumpUntil(tester, () => pageField.evaluate().isEmpty);
        expect(find.text('긴 문서.hwpx · 1 / 383'), findsOneWidget);
        await tester.tap(ready);
        await _pumpUntil(tester, () => pageField.evaluate().isNotEmpty);
        await tester.pump(const Duration(milliseconds: 300));
        await tester.enterText(pageField, '383');
        await tester.tap(find.text('적용'));
        await _pumpUntil(
          tester,
          () =>
              traffic.renders.contains(382) &&
              find.text('긴 문서.hwpx · 383 / 383').evaluate().isNotEmpty,
        );
        expect(traffic.pageSizes, contains(382));

        await tester.drag(viewport, const Offset(0, 320));
        await _pumpUntil(
          tester,
          () =>
              traffic.renders.contains(381) &&
              find.text('긴 문서.hwpx · 382 / 383').evaluate().isNotEmpty,
        );
        expect(
          tester.widget<NativePagedDocumentView>(viewport).document,
          same(document),
        );
        expect(traffic.pageSizes.length, lessThanOrEqualTo(16));
      } finally {
        await tester.pumpWidget(const SizedBox.shrink());
        await tester.pump();
        final closing = document?.dispose();
        if (closing != null) {
          var disposed = false;
          unawaited(closing.then((_) => disposed = true));
          await _pumpUntil(tester, () => disposed);
        }
        await tester.runAsync(() => directory.delete(recursive: true));
      }
    },
    skip: _requiresNative,
  );
}
