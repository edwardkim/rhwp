// 관계형: 실제 Native CPU 영역과 Flutter viewport pixels의 동일성 검사.
// 주석 갱신: 2026-11-08T09:10:21+09:00; 신설 파일이므로 직전 파일 commit 없음.
// 2026-11-08 실행: 공개 radial-corner-print-contract.hwpx 6쪽 중 2쪽,
// DPR 1의 300x200 viewport RGBA 240,000 bytes가 direct Native CPU와 완전히 일치했다.
// 한컴 독립 절대 좌표/golden을 고정하지 않으며 이 검사는 Hancom raw 측정이 아니다.
// 동일 입력의 기존 Native/fresh WASM 전6쪽 raw100% 자료는
// mydocs/pr/assets/seo-rii-20261107/visual/radial-native.tsv 및 radial-wasm.tsv의 통합 이력이다.
// 이 브랜치에서 전쪽 Visual Sweep을 새로 실행한 결과로 간주하지 않는다.
// 근거: bindings/Flutter/README.md의 다중 페이지 CPU 참조 viewport(P105).
import 'dart:io';
import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_native_reference/rhwp_native_flutter.dart';

Future<void> pumpUntil(WidgetTester tester, bool Function() ready) async {
  for (var i = 0; i < 1000 && !ready(); ++i) {
    await tester.pump(const Duration(milliseconds: 10));
    await tester.runAsync(
      () => Future<void>.delayed(const Duration(milliseconds: 5)),
    );
  }
  expect(ready(), isTrue);
}

const _ownerLibrary = String.fromEnvironment('RHWP_OWNER_LIBRARY');
const _nativeLibrary = String.fromEnvironment('RHWP_NATIVE_LIBRARY');
const _fixture = String.fromEnvironment(
  'RHWP_MULTIPAGE_DOCUMENT',
  defaultValue:
      '../../tests/fixtures/gradient/radial-corner-print-contract.hwpx',
);

class _RasterTraffic implements NativeWorkerTransport {
  _RasterTraffic(this.owner);

  final NativeWorkerTransport owner;
  final commands = <String>[];
  int transferredBytes = 0;
  int renders = 0;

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
    if (command is Map && command['op'] is String) {
      final operation = command['op'] as String;
      commands.add(operation);
      if (const {'renderRegion', 'renderTiledRegion'}.contains(operation)) {
        renders++;
      }
    }
    return owner.hostRequest(request, data: data);
  }

  @override
  Future<Map<String, Object?>?> pollWorker(int worker) =>
      owner.pollWorker(worker);

  @override
  Future<Uint8List> copyAndReleaseBuffer(int buffer, int byteLength) async {
    final bytes = await owner.copyAndReleaseBuffer(buffer, byteLength);
    transferredBytes += bytes.length;
    return bytes;
  }

  @override
  Future<void> releaseBuffer(int buffer) => owner.releaseBuffer(buffer);

  @override
  Future<void> close() => owner.close();
}

void main() {
  test(
    'real Native Hangul input publishes the caret after four blocking commands',
    () async {
      final traffic = _RasterTraffic(
        await NativeOwnerTransport.connect(
          dispatcherLibrary: _ownerLibrary,
          nativeLibrary: _nativeLibrary,
        ),
      );
      final document = await NativeDocument.connect(traffic);
      addTearDown(document.dispose);
      await document.newDocument();
      final editor = NativeEditorController(document);
      addTearDown(editor.dispose);
      await editor.initialize();
      traffic.commands.clear();

      await editor.setEditingValue(
        const TextEditingValue(
          text: '한',
          selection: TextSelection.collapsed(offset: 1),
          composing: TextRange(start: 0, end: 1),
        ),
      );
      expect(traffic.commands, [
        'applyImeEdit',
        'info',
        'imeEditContext',
        'caretRect',
      ]);
      expect(document.info!.compositionId, isNotNull);
      expect(editor.value.text, '한');
      expect(editor.caret, isNotNull);
    },
    skip: _ownerLibrary.isEmpty || _nativeLibrary.isEmpty,
  );

  test(
    'queued Hangul keeps all edits, reads one caret and ignores a settled echo',
    () async {
      final traffic = _RasterTraffic(
        await NativeOwnerTransport.connect(
          dispatcherLibrary: _ownerLibrary,
          nativeLibrary: _nativeLibrary,
        ),
      );
      final document = await NativeDocument.connect(traffic);
      addTearDown(document.dispose);
      await document.newDocument();
      final editor = NativeEditorController(document);
      addTearDown(editor.dispose);
      await editor.initialize();
      traffic.commands.clear();

      await Future.wait([
        for (final text in ['ㅎ', '하', '한'])
          editor.setEditingValue(
            TextEditingValue(
              text: text,
              composing: const TextRange(start: 0, end: 1),
              selection: const TextSelection.collapsed(offset: 1),
            ),
          ),
        editor.setEditingValue(
          const TextEditingValue(
            text: '한',
            selection: TextSelection.collapsed(offset: 1),
          ),
        ),
      ]);
      expect(
        traffic.commands.where((op) => op == 'applyImeEdit'),
        hasLength(4),
      );
      expect(
        traffic.commands.where((op) => op == 'imeEditContext'),
        hasLength(4),
      );
      expect(traffic.commands.where((op) => op == 'caretRect'), hasLength(1));
      expect(editor.caret, isNotNull);
      expect(document.info!.compositionId, isNull);
      final revision = document.info!.revision;
      final invalidations = document.rasterInvalidationGeneration;
      traffic.commands.clear();
      await editor.setEditingValue(editor.value);
      expect(traffic.commands, isEmpty);
      expect(document.info!.revision, revision);
      expect(document.rasterInvalidationGeneration, invalidations);

      // A native selection operation queued outside the controller makes the
      // platform echo stale even before the new info snapshot is published.
      final value = editor.value;
      final start = {
        ...document.info!.selection!['focus']! as Map,
        'scalarOffset': 0,
      };
      final moving = document.request('setSelection', {
        'selection': {'anchor': start, 'focus': start},
      });
      final rejected = expectLater(
        editor.setEditingValue(value),
        throwsA(anyOf(isA<FormatException>(), isA<NativeCallException>())),
      );
      await moving;
      await rejected;
      expect(document.info!.revision, revision);
      expect(editor.value.selection.extentOffset, 0);
      await editor.command('undo');
      expect(editor.value.text, isEmpty);
      expect(document.info!.details['canUndo'], isFalse);
    },
    skip: _ownerLibrary.isEmpty || _nativeLibrary.isEmpty,
  );

  test(
    'word selection uses the Native Hangul range without invalidating pixels',
    () async {
      final transport = await NativeOwnerTransport.connect(
        dispatcherLibrary: _ownerLibrary,
        nativeLibrary: _nativeLibrary,
      );
      final document = await NativeDocument.connect(transport);
      addTearDown(document.dispose);
      await document.newDocument();
      final editor = NativeEditorController(document);
      addTearDown(editor.dispose);
      await editor.initialize();
      await editor.setEditingValue(
        const TextEditingValue(
          text: '한글 문서',
          selection: TextSelection.collapsed(offset: 1),
        ),
      );

      final point = editor.caret!;
      final revision = document.info!.revision;
      final invalidation = document.rasterInvalidationGeneration;
      await editor.selectWordAt(
        point['page']! as int,
        (point['x']! as num).toDouble(),
        (point['y']! as num) + (point['height']! as num) * .5,
      );
      expect(
        editor.value.selection,
        const TextSelection(baseOffset: 0, extentOffset: 2),
      );
      expect(document.info!.revision, revision);
      expect(document.rasterInvalidationGeneration, invalidation);
      expect(editor.rectangles, isNotEmpty);

      await editor.setEditingValue(
        const TextEditingValue(
          text: '새 문서',
          selection: TextSelection.collapsed(offset: 1),
        ),
      );
      expect(editor.value.text, '새 문서');
    },
    skip: _ownerLibrary.isEmpty || _nativeLibrary.isEmpty,
  );

  test(
    'foreground input skips a speculative Retina-sized Native raster copy',
    () async {
      final traffic = _RasterTraffic(
        await NativeOwnerTransport.connect(
          dispatcherLibrary: _ownerLibrary,
          nativeLibrary: _nativeLibrary,
        ),
      );
      final document = await NativeDocument.connect(traffic);
      addTearDown(document.dispose);
      await document.newDocument();
      Future<NativeRasterFrame?> raster(bool interruptible) =>
          document.renderRegion(
            page: 0,
            x: 0,
            y: 0,
            width: 380,
            height: 500,
            scale: 2,
            interruptible: interruptible,
          );
      final displayed = await raster(false);
      final displayedBytes = displayed!.pixels.length;
      expect(displayedBytes, 3040000);
      expect(traffic.transferredBytes, displayedBytes);

      final speculative = raster(true);
      final hit = document.request('hitTest', {
        'page': 0,
        'x': 150.0,
        'y': 150.0,
      });
      expect(await speculative, isNull);
      expect((await hit)['kind'], 'hit');
      expect(traffic.renders, 2);
      expect(traffic.transferredBytes, displayedBytes);
      expect(document.isCurrent(displayed.stamp), isTrue);

      final strip = await document.renderRegion(
        page: 0,
        x: 37,
        y: 64,
        width: 160,
        height: 16,
        scale: 2,
        tiled: false,
      );
      expect(traffic.commands.last, 'renderRegion');
      expect((strip!.width, strip.height), (320, 32));
      expect((strip.originX, strip.originY), (74, 128));
      expect(document.isCurrent(strip.stamp), isTrue);
    },
    skip: _ownerLibrary.isEmpty || _nativeLibrary.isEmpty,
  );

  testWidgets(
    'actual six-page Native fixture scrolls and matches direct CPU pixels',
    (tester) async {
      final document = await tester.runAsync(() async {
        final transport = await NativeOwnerTransport.connect(
          dispatcherLibrary: _ownerLibrary,
          nativeLibrary: _nativeLibrary,
        );
        final document = await NativeDocument.connect(transport);
        await document.openBytes(await File(_fixture).readAsBytes());
        return document;
      });
      expect(document!.info!.pageCount, 6);
      final controller = NativePagedViewportController();
      final boundaryKey = GlobalKey();
      NativeDocumentViewport? visible;
      try {
        await tester.pumpWidget(
          MaterialApp(
            home: MediaQuery(
              data: const MediaQueryData(devicePixelRatio: 1),
              child: Center(
                child: SizedBox(
                  width: 300,
                  height: 200,
                  child: RepaintBoundary(
                    key: boundaryKey,
                    child: NativePagedDocumentView(
                      document: document,
                      controller: controller,
                      editable: false,
                      onViewportReady: (layout) => visible = layout,
                    ),
                  ),
                ),
              ),
            ),
          ),
        );
        await pumpUntil(tester, () => visible != null);
        controller.jumpToPage(1);
        visible = null;
        await pumpUntil(
          tester,
          () => visible?.visiblePages.containsKey(1) == true,
        );
        await tester.pump();
        final layout = visible!;
        final boundary =
            boundaryKey.currentContext!.findRenderObject()!
                as RenderRepaintBoundary;
        final image = await tester.runAsync(
          () => boundary.toImage(pixelRatio: 1),
        );
        final captured = await tester.runAsync(() => image!.toByteData());
        image!.dispose();
        expect(captured, isNotNull);
        final page = layout.visiblePages.keys.single;
        expect(page, 1);
        final region = layout.regionFor(page);
        final reference = await tester.runAsync(
          () => document.renderRegion(
            page: page,
            x: region.left,
            y: region.top,
            width: region.width,
            height: region.height,
            scale: layout.scale,
          ),
        );
        final actual = captured!.buffer.asUint8List();
        final frame = reference!;
        final source = layout.visiblePages[page]!.origin;
        expect(source, Offset.zero);
        expect(frame.width, greaterThanOrEqualTo(300));
        expect(frame.height, greaterThanOrEqualTo(200));
        for (var y = 0; y < 200; y++) {
          expect(
            actual.sublist(y * 300 * 4, (y + 1) * 300 * 4),
            frame.pixels.sublist(y * frame.stride, y * frame.stride + 300 * 4),
            reason: 'visible row $y',
          );
        }
      } finally {
        await tester.pumpWidget(const SizedBox());
        await tester.pump();
        await tester.runAsync(document.dispose);
        controller.dispose();
      }
    },
    skip: _ownerLibrary.isEmpty || _nativeLibrary.isEmpty,
  );
}
