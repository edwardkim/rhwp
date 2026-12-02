import 'dart:typed_data';
import 'dart:ui' as ui;

import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_native_reference/rhwp_native_flutter.dart';

import 'native_document_view_test.dart' show pumpUntil;
import 'native_multipage_view_test.dart' show PagedTransport;

const _oldInk = Color(0xffb82459);
const _editedInk = Color(0xff194cbb);
const _laterEditInk = Color(0xff65337e);
const _replacementInk = Color(0xff117e53);
const _secondPageDetail = Color(0xff86233b);
const _previewInk = Color(0xffbea6a6);

class _QualityTransport extends PagedTransport {
  _QualityTransport({this.retina = false});

  final bool retina;
  final _renderForBuffer = <int, Map<String, Object?>>{};
  final copiedRegions = <Map<String, Object?>>[];
  (int, int)? holdStamp;
  int? _firstDocumentId;

  @override
  Future<Map<String, Object?>> hostRequest(
    Map<String, Object?> request, {
    Uint8List? data,
  }) async {
    final command = request['command'];
    if (command is Map && command['op'] == 'pageSize') {
      commands.add('pageSize');
      final id = ++serial;
      completions.add({
        'ok': true,
        'requestId': id,
        'kind': 'pageSize',
        'size': {'width': 520.0, 'height': 300.0},
      });
      return {'ok': true, 'requestId': id};
    }
    if (command is Map && command['op'] == 'replace') {
      commands.add('replace');
      final id = ++serial;
      revision++;
      completions.add({
        'ok': true,
        'requestId': id,
        'kind': 'edited',
        'outcome': {'revision': revision},
      });
      return {'ok': true, 'requestId': id};
    }
    if (command is Map && command['op'] == 'new') revision = 0;
    final reply = await super.hostRequest(request, data: data);
    _firstDocumentId ??= documentId;
    if (command is Map &&
        const {'renderRegion', 'renderTiledRegion'}.contains(command['op'])) {
      final id = reply['requestId']! as int;
      _renderForBuffer[id + 100] = Map<String, Object?>.from(command);
    }
    return reply;
  }

  @override
  Future<Uint8List> copyAndReleaseBuffer(int buffer, int byteLength) async {
    final region = _renderForBuffer.remove(buffer)!;
    final target = region['target']! as Map;
    final stamp = (target['documentId'] as int, target['revision'] as int);
    if (stamp == holdStamp) {
      holdStamp = null;
      gateNextBuffer = true;
    }
    final bytes = await super.copyAndReleaseBuffer(buffer, byteLength);
    final color = _color(region, stamp).toARGB32();
    for (var i = 0; i < bytes.length; i += 4) {
      bytes[i] = (color >> 16) & 255;
      bytes[i + 1] = (color >> 8) & 255;
      bytes[i + 2] = color & 255;
    }
    copiedRegions.add(region);
    return bytes;
  }

  Color _color(Map<String, Object?> region, (int, int) stamp) {
    if (stamp.$1 != _firstDocumentId) return _replacementInk;
    if (stamp.$2 > 1) return _laterEditInk;
    if (stamp.$2 > 0) return _editedInk;
    if (retina) {
      if (region['scale'] != 3.0) return _previewInk;
      if (region['page'] != 0) return _secondPageDetail;
    }
    return _oldInk;
  }

  @override
  Future<void> releaseBuffer(int buffer) async {
    _renderForBuffer.remove(buffer);
    await super.releaseBuffer(buffer);
  }
}

Widget _viewport(
  GlobalKey boundary,
  NativeDocument document,
  NativePagedViewportController controller, {
  required Size size,
  double dpr = 1,
  ValueChanged<NativeDocumentViewport>? onReady,
}) => MaterialApp(
  home: MediaQuery(
    data: MediaQueryData(devicePixelRatio: dpr),
    child: Center(
      child: SizedBox.fromSize(
        size: size,
        child: RepaintBoundary(
          key: boundary,
          child: NativePagedDocumentView(
            document: document,
            controller: controller,
            editable: false,
            touchNavigation: true,
            onViewportReady: onReady,
          ),
        ),
      ),
    ),
  ),
);

Future<List<Color>> _pixels(
  WidgetTester tester,
  GlobalKey boundaryKey,
  List<(int, int)> points,
) async {
  final boundary =
      boundaryKey.currentContext!.findRenderObject()! as RenderRepaintBoundary;
  return (await tester.runAsync(() async {
    final image = await boundary.toImage();
    try {
      final pixels = (await image.toByteData(
        format: ui.ImageByteFormat.rawRgba,
      ))!;
      return [
        for (final (x, y) in points)
          Color.fromARGB(
            pixels.getUint8((y * image.width + x) * 4 + 3),
            pixels.getUint8((y * image.width + x) * 4),
            pixels.getUint8((y * image.width + x) * 4 + 1),
            pixels.getUint8((y * image.width + x) * 4 + 2),
          ),
      ];
    } finally {
      image.dispose();
    }
  }))!;
}

Future<void> _expectPaint(
  WidgetTester tester,
  GlobalKey boundary,
  List<(int, int)> points,
  List<Color> expected,
) async {
  List<Color>? sampled;
  for (var frame = 0; frame < 24; frame++) {
    await tester.pump(const Duration(milliseconds: 8));
    final current = await _pixels(tester, boundary, points);
    if (expected.indexed.every((entry) => current[entry.$1] == entry.$2)) {
      return;
    }
    sampled = current;
  }
  expect(sampled, expected);
}

Rect _physicalRect(Rect region, double scale) => Rect.fromLTRB(
  (region.left * scale).floorToDouble(),
  (region.top * scale).floorToDouble(),
  (region.right * scale).ceilToDouble(),
  (region.bottom * scale).ceilToDouble(),
);

Rect _physicalRequest(Map<String, Object?> request) {
  final region = request['region']! as Map;
  return _physicalRect(
    Rect.fromLTWH(
      region['x']! as double,
      region['y']! as double,
      region['width']! as double,
      region['height']! as double,
    ),
    request['scale']! as double,
  );
}

bool _covers(Rect required, Iterable<Rect> tiles) {
  var uncovered = ui.Path()..addRect(required);
  for (final tile in tiles) {
    uncovered = ui.Path.combine(
      ui.PathOperation.difference,
      uncovered,
      ui.Path()..addRect(tile),
    );
  }
  return uncovered.getBounds().isEmpty;
}

Future<NativeDocument> _open(
  WidgetTester tester,
  _QualityTransport transport,
) async {
  final document = await NativeDocument.connect(transport);
  final opening = document.newDocument();
  await pumpUntil(tester, () => document.info != null);
  await opening;
  return document;
}

Future<void> _close(
  WidgetTester tester,
  _QualityTransport transport,
  NativeDocument document,
  NativePagedViewportController controller,
) async {
  for (final gate in transport.bufferGates) {
    if (!gate.isCompleted) gate.complete();
  }
  await tester.pumpWidget(const SizedBox.shrink());
  await tester.pump();
  await document.dispose();
  controller.dispose();
}

void main() {
  testWidgets('refreshes multiple visible edit tiles between display frames', (
    tester,
  ) async {
    const scale = 3.0;
    final transport = _QualityTransport()..pages = 1;
    final document = await _open(tester, transport);
    final controller = NativePagedViewportController();
    final boundary = GlobalKey();

    try {
      await tester.pumpWidget(
        _viewport(
          boundary,
          document,
          controller,
          size: const Size(520, 300),
          dpr: scale,
        ),
      );
      Iterable<Rect> detailTiles(int revision) => transport.copiedRegions
          .where(
            (r) =>
                (r['target'] as Map)['revision'] == revision &&
                r['scale'] == scale,
          )
          .map(_physicalRequest);
      await pumpUntil(tester, () => detailTiles(0).length == 8);
      await _expectPaint(tester, boundary, [(500, 280)], [_oldInk]);

      // Gate the first replacement tile. After releasing it, let worker
      // completions and image decodes run without pumping a display frame.
      transport.holdStamp = (document.info!.documentId, 1);
      final edit = document.request('replace', {'text': '가'});
      await pumpUntil(tester, () => transport.bufferGates.isNotEmpty);
      await edit;
      transport.bufferGates.single.complete();
      const limit = 4 * 1024 * 1024;
      int bytes(Iterable<Rect> tiles) => tiles.fold(
        0,
        (sum, tile) => sum + (tile.width * tile.height * 4).toInt(),
      );
      for (var i = 0; i < 200 && bytes(detailTiles(1)) < limit; ++i) {
        await tester.idle();
        await tester.runAsync(
          () => Future<void>.delayed(const Duration(milliseconds: 2)),
        );
      }
      // Give the last decode and any next worker request a chance to finish.
      for (var i = 0; i < 10; ++i) {
        await tester.idle();
        await tester.runAsync(
          () => Future<void>.delayed(const Duration(milliseconds: 2)),
        );
      }
      final batch = detailTiles(1).toList();
      expect(batch.length, inInclusiveRange(3, 7));
      expect(bytes(batch), greaterThanOrEqualTo(limit));
      expect(bytes(batch.take(batch.length - 1)), lessThan(limit));
      expect(await _pixels(tester, boundary, [(10, 10), (500, 280)]), [
        _oldInk,
        _oldInk,
      ]);

      // Another revision arrives before the old display list is replaced.
      // Completing its tile refresh and unmounting cannot expose older ink.
      final nextEdit = document.request('replace', {'text': '가나'});
      await pumpUntil(tester, () => detailTiles(2).length == 8);
      await nextEdit;
      await _expectPaint(
        tester,
        boundary,
        [(10, 10), (500, 280)],
        [_laterEditInk, _laterEditInk],
      );
    } finally {
      await _close(tester, transport, document, controller);
    }
  });

  testWidgets('both visible pages paint full DPR 3 detail in bounded tiles', (
    tester,
  ) async {
    const dpr = 3.0;
    final transport = _QualityTransport(retina: true);
    final document = await _open(tester, transport);
    final controller = NativePagedViewportController();
    final boundary = GlobalKey();
    NativeDocumentViewport? ready;

    try {
      await tester.pumpWidget(
        _viewport(
          boundary,
          document,
          controller,
          size: const Size(520, 460),
          dpr: dpr,
          onReady: (layout) => ready = layout,
        ),
      );
      await pumpUntil(tester, () => ready?.visiblePages.containsKey(1) == true);
      final layout = ready!;
      expect(layout.visiblePages.keys, [0, 1]);
      final deviceScale = layout.scale * dpr;
      expect(deviceScale, dpr);

      Iterable<Rect> detailFor(int page) => transport.copiedRegions
          .where(
            (request) =>
                request['page'] == page && request['scale'] == deviceScale,
          )
          .map(_physicalRequest);

      await pumpUntil(
        tester,
        () => layout.visiblePages.keys.every(
          (page) => _covers(
            _physicalRect(layout.regionFor(page), deviceScale),
            detailFor(page),
          ),
        ),
      );
      for (final page in layout.visiblePages.keys) {
        final detail = detailFor(page).toList();
        expect(detail, hasLength(greaterThanOrEqualTo(2)));
        for (final tile in detail) {
          expect(tile.width, greaterThan(0));
          expect(tile.height, greaterThan(0));
          expect(tile.width, lessThanOrEqualTo(512));
          expect(tile.height, lessThanOrEqualTo(512));
          expect(
            tile,
            isNot(_physicalRect(layout.regionFor(page), deviceScale)),
          );
        }
      }
      await _expectPaint(
        tester,
        boundary,
        [(20, 20), (500, 280), (20, 340), (500, 440)],
        [_oldInk, _oldInk, _secondPageDetail, _secondPageDetail],
      );

      // The first tile row is now above the screen, but the lower portion of
      // page zero still draws from the same cached tiles.
      controller.scrollTo(190);
      await tester.pump();
      final canvas = TestRecordingCanvas();
      final paints = tester.widgetList<CustomPaint>(
        find.descendant(
          of: find.byKey(boundary),
          matching: find.byType(CustomPaint),
        ),
      );
      final clip = Offset.zero & layout.viewport;
      for (final paint in paints) {
        paint.painter?.paint(canvas, layout.viewport);
      }
      final destinations = canvas.invocations
          .map((call) => call.invocation)
          .where((call) => call.memberName == #drawImageRect)
          .map((call) => call.positionalArguments[2] as Rect);
      expect(destinations, isNotEmpty);
      expect(destinations.every(clip.overlaps), isTrue);
      expect(
        destinations.any((rect) => rect.top < 0 && rect.bottom > 0),
        isTrue,
      );
      await _expectPaint(tester, boundary, [(20, 20)], [_oldInk]);
    } finally {
      await _close(tester, transport, document, controller);
    }
  });

  testWidgets(
    'touch release starts inertia and the next pointer down stops it',
    (tester) async {
      final transport = _QualityTransport()..pages = 20;
      final document = await _open(tester, transport);
      final controller = NativePagedViewportController();
      final boundary = GlobalKey();
      var ready = false;
      try {
        await tester.pumpWidget(
          _viewport(
            boundary,
            document,
            controller,
            size: const Size(320, 320),
            onReady: (_) => ready = true,
          ),
        );
        await pumpUntil(tester, () => ready);
        final pane = find.byKey(boundary);
        await tester.fling(pane, const Offset(0, -125), 1200);
        final atRelease = controller.scrollOffset;
        expect(atRelease, greaterThan(0));
        await tester.pump();
        await tester.pump(const Duration(milliseconds: 90));
        expect(controller.scrollOffset, greaterThan(atRelease + 20));

        final stop = await tester.startGesture(
          tester.getCenter(pane),
          kind: PointerDeviceKind.touch,
        );
        await tester.pump();
        final stopped = controller.scrollOffset;
        await tester.pump(const Duration(milliseconds: 160));
        expect(controller.scrollOffset, closeTo(stopped, .01));
        await stop.up();
        await tester.pump(const Duration(milliseconds: 120));
        expect(controller.scrollOffset, closeTo(stopped, .01));
      } finally {
        await _close(tester, transport, document, controller);
      }
    },
  );

  testWidgets('same-document edits retain pixels and replacement clears them', (
    tester,
  ) async {
    final transport = _QualityTransport()..pages = 1;
    final document = await _open(tester, transport);
    final controller = NativePagedViewportController();
    final boundary = GlobalKey();
    const points = [(100, 90)];
    try {
      await tester.pumpWidget(
        _viewport(boundary, document, controller, size: const Size(340, 260)),
      );
      await _expectPaint(tester, boundary, points, [_oldInk]);

      final id = document.info!.documentId;
      final editRevision = document.info!.revision + 1;
      transport.holdStamp = (id, editRevision);
      final edit = document.request('replace', {'text': '한글'});
      await pumpUntil(
        tester,
        () =>
            document.info!.revision == editRevision &&
            transport.bufferGates.length == 1,
      );
      await edit;
      await tester.pump();
      expect(await _pixels(tester, boundary, points), [_oldInk]);

      transport.bufferGates.single.complete();
      await _expectPaint(tester, boundary, points, [_editedInk]);

      transport.holdStamp = (id + 1, 0);
      final replacing = document.newDocument();
      await pumpUntil(
        tester,
        () =>
            document.info!.documentId != id &&
            transport.bufferGates.length == 2,
      );
      await replacing;
      await tester.pump();
      expect(await _pixels(tester, boundary, points), [isNot(_editedInk)]);
      transport.bufferGates.last.complete();
      await _expectPaint(tester, boundary, points, [_replacementInk]);
    } finally {
      await _close(tester, transport, document, controller);
    }
  });
}
