import 'dart:typed_data';
import 'dart:ui' as ui;

import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_native_reference/rhwp_native_flutter.dart';

import 'native_document_view_test.dart' show pumpUntil;
import 'native_multipage_view_test.dart' show PagedTransport;

const _viewportSize = Size(300, 200);
const _pageSize = NativePageSize(300, 200);
const _pageColor = Color(0xffc8285a);
const _stripeColor = Color(0xff19b897);
const _followingPageColor = Color(0xff3f55d1);

class _TouchTransport extends PagedTransport {
  _TouchTransport({this.firstPageColor = _pageColor});

  final Color firstPageColor;
  final _regionsForBuffers = <int, Map<String, Object?>>{};

  @override
  Future<Map<String, Object?>> hostRequest(
    Map<String, Object?> request, {
    Uint8List? data,
  }) async {
    final reply = await super.hostRequest(request, data: data);
    final command = request['command'];
    if (command is Map &&
        const {'renderRegion', 'renderTiledRegion'}.contains(command['op'])) {
      final id = reply['requestId']! as int;
      _regionsForBuffers[id + 100] = Map<String, Object?>.from(command);
    }
    return reply;
  }

  @override
  Future<Uint8List> copyAndReleaseBuffer(int buffer, int byteLength) async {
    final pixels = await super.copyAndReleaseBuffer(buffer, byteLength);
    final command = _regionsForBuffers.remove(buffer)!;
    final region = command['region']! as Map;
    final scale = command['scale']! as double;
    final x0 = region['x']! as double;
    final left = (x0 * scale).floor();
    final width = ((x0 + (region['width']! as double)) * scale).ceil() - left;
    for (var i = 0; i < pixels.length; i += 4) {
      final x = (left + (i ~/ 4) % width) / scale;
      final color = command['page'] == 0
          ? (90 <= x && x < 115 ? _stripeColor : firstPageColor)
          : _followingPageColor;
      pixels[i] = (color.toARGB32() >> 16) & 255;
      pixels[i + 1] = (color.toARGB32() >> 8) & 255;
      pixels[i + 2] = color.toARGB32() & 255;
    }
    return pixels;
  }

  @override
  Future<void> releaseBuffer(int buffer) async {
    _regionsForBuffers.remove(buffer);
    await super.releaseBuffer(buffer);
  }
}

Widget _touchViewport(
  GlobalKey boundary,
  NativeDocument document,
  NativePagedViewportController controller,
  ValueChanged<NativeDocumentViewport> onReady,
) => MaterialApp(
  home: MediaQuery(
    data: const MediaQueryData(devicePixelRatio: 1),
    child: Center(
      child: SizedBox.fromSize(
        size: _viewportSize,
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
  GlobalKey key,
  List<(int, int)> samples,
) async {
  final boundary =
      key.currentContext!.findRenderObject()! as RenderRepaintBoundary;
  return (await tester.runAsync(() async {
    final image = await boundary.toImage(pixelRatio: 1);
    try {
      final data = (await image.toByteData(
        format: ui.ImageByteFormat.rawRgba,
      ))!;
      return [
        for (final (x, y) in samples)
          Color.fromARGB(
            data.getUint8((y * image.width + x) * 4 + 3),
            data.getUint8((y * image.width + x) * 4),
            data.getUint8((y * image.width + x) * 4 + 1),
            data.getUint8((y * image.width + x) * 4 + 2),
          ),
      ];
    } finally {
      image.dispose();
    }
  }))!;
}

void main() {
  testWidgets('touch pan and pinch move the last raster while Native is busy', (
    tester,
  ) async {
    final transport = _TouchTransport();
    final document = await NativeDocument.connect(transport);
    final controller = NativePagedViewportController();
    final boundary = GlobalKey();
    NativeDocumentViewport? ready;
    final opened = document.newDocument();
    await pumpUntil(tester, () => document.info != null);
    await opened;
    final revision = document.info!.revision;

    try {
      await tester.pumpWidget(
        _touchViewport(
          boundary,
          document,
          controller,
          (layout) => ready = layout,
        ),
      );
      await pumpUntil(tester, () => ready?.pages[0].height == _pageSize.height);
      await tester.pump();
      expect(await _pixels(tester, boundary, [(150, 190)]), [_pageColor]);

      transport.gateNextBuffer = true;
      controller.scrollTo(24);
      await pumpUntil(tester, () => transport.bufferGates.isNotEmpty);
      final renderCount = transport.regions.length;
      final heldPan = transport.copied.last;
      final center = tester.getCenter(find.byKey(boundary));
      final drag = await tester.startGesture(
        center,
        kind: PointerDeviceKind.touch,
      );
      for (var step = 0; step < 5; step++) {
        await drag.moveBy(const Offset(0, -16));
        await tester.pump(const Duration(milliseconds: 16));
        expect(await _pixels(tester, boundary, [(150, 24)]), [_pageColor]);
      }
      expect(controller.scrollOffset, greaterThan(20));
      expect(transport.regions, hasLength(renderCount));
      final gap = (_pageSize.height - controller.scrollOffset + 6).floor();
      final panned = await _pixels(tester, boundary, [(150, 24), (150, gap)]);
      expect(panned.first, _pageColor);
      expect(panned.last, isNot(_pageColor));
      await drag.up();
      transport.bufferGates.single.complete();
      await pumpUntil(
        tester,
        () =>
            transport.released.contains(heldPan) &&
            ready?.scrollOffset == controller.scrollOffset &&
            ready!.visiblePages.containsKey(1),
      );
      await tester.pump();
      expect(transport.regions.length - renderCount, lessThanOrEqualTo(4));
      // The neighbor can enter the layout before its first pixels reach paint.
      var afterPan = await _pixels(tester, boundary, [(150, 190)]);
      for (
        var frame = 0;
        frame < 50 && afterPan.single != _followingPageColor;
        frame++
      ) {
        await tester.pump(const Duration(milliseconds: 8));
        afterPan = await _pixels(tester, boundary, [(150, 190)]);
      }
      expect(afterPan, [_followingPageColor]);

      controller.scrollTo(0);
      await pumpUntil(tester, () => ready?.scrollOffset == 0);
      await tester.pump();
      expect(await _pixels(tester, boundary, [(100, 15)]), [_stripeColor]);

      transport.gateNextBuffer = true;
      controller.setZoom(1.15);
      await pumpUntil(tester, () => transport.bufferGates.length == 2);
      final beforePinch = transport.regions.length;
      final heldPinch = transport.copied.last;
      final pinchStart = controller.zoom;
      final left = await tester.startGesture(center.translate(-40, 0));
      final right = await tester.startGesture(center.translate(40, 0));
      for (var step = 0; step < 4; step++) {
        await left.moveBy(const Offset(-6, 0));
        await right.moveBy(const Offset(6, 0));
        await tester.pump(const Duration(milliseconds: 16));
      }
      expect(controller.zoom, greaterThan(pinchStart * 1.15));
      expect(transport.regions, hasLength(beforePinch));
      final zoomed = NativeDocumentViewport(
        pages: List.filled(transport.pages, _pageSize),
        viewport: _viewportSize,
        scrollOffset: controller.scrollOffset,
        horizontalOffset: controller.horizontalOffset,
        zoom: controller.zoom,
      );
      final geometry = zoomed.visiblePages[0]!;
      final stripeX = (geometry.origin.dx + 101 * geometry.zoom).round();
      final stripeY = (geometry.origin.dy + 100 * geometry.zoom).round();
      expect((stripeX - 101 * pinchStart).abs(), greaterThan(4));
      final pinched = await _pixels(tester, boundary, [(stripeX, stripeY)]);
      expect(pinched, [_stripeColor]);
      await left.up();
      await right.up();
      transport.bufferGates.last.complete();
      await pumpUntil(
        tester,
        () =>
            transport.released.contains(heldPinch) &&
            ready?.zoom == controller.zoom,
      );
      expect(document.info!.revision, revision);
      expect(transport.regions.length - beforePinch, lessThanOrEqualTo(3));
    } finally {
      for (final gate in transport.bufferGates) {
        if (!gate.isCompleted) gate.complete();
      }
      await tester.pumpWidget(const SizedBox.shrink());
      await tester.pump();
      await document.dispose();
      controller.dispose();
    }
  });

  testWidgets('a delayed touch raster cannot survive a document replacement', (
    tester,
  ) async {
    final firstTransport = _TouchTransport();
    final secondTransport = _TouchTransport(firstPageColor: _followingPageColor)
      ..gateNextBuffer = true;
    final first = await NativeDocument.connect(firstTransport);
    final second = await NativeDocument.connect(secondTransport);
    final initial = first.newDocument();
    final replacing = second.newDocument();
    await pumpUntil(tester, () => first.info != null && second.info != null);
    await initial;
    await replacing;
    expect(first.info!.documentId, second.info!.documentId);
    final controller = NativePagedViewportController();
    final boundary = GlobalKey();
    var firstReady = false;
    var secondReady = false;

    try {
      await tester.pumpWidget(
        _touchViewport(boundary, first, controller, (_) => firstReady = true),
      );
      await pumpUntil(tester, () => firstReady);
      await tester.pump();
      expect(await _pixels(tester, boundary, [(155, 90)]), [_pageColor]);
      firstTransport.gateNextBuffer = true;
      controller.setZoom(1.15);
      await pumpUntil(tester, () => firstTransport.bufferGates.isNotEmpty);

      await tester.pumpWidget(
        _touchViewport(boundary, second, controller, (_) => secondReady = true),
      );
      await tester.pump();
      expect(await _pixels(tester, boundary, [(155, 90)]), [isNot(_pageColor)]);

      firstTransport.bufferGates.single.complete();
      await pumpUntil(tester, () => secondTransport.bufferGates.isNotEmpty);
      await tester.pump();
      expect(await _pixels(tester, boundary, [(155, 90)]), [isNot(_pageColor)]);

      secondTransport.bufferGates.single.complete();
      await pumpUntil(tester, () => secondReady);
      await tester.pump();
      expect(await _pixels(tester, boundary, [(155, 90)]), [
        _followingPageColor,
      ]);
    } finally {
      for (final gate in [
        ...firstTransport.bufferGates,
        ...secondTransport.bufferGates,
      ]) {
        if (!gate.isCompleted) gate.complete();
      }
      await tester.pumpWidget(const SizedBox.shrink());
      await tester.pump();
      await first.dispose();
      await second.dispose();
      controller.dispose();
    }
  });
}
