import 'dart:typed_data';
import 'dart:ui' as ui;

import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_native_reference/rhwp_native_flutter.dart';

import 'native_document_view_test.dart' show pumpUntil;
import 'native_multipage_view_test.dart' show PagedTransport;

class _MixedPageTransport extends PagedTransport {
  double middleHeight = 260;
  double middleWidth = 300;
  int? holdPage;
  bool holdNextMeasurement = false;
  Map<String, Object?>? _heldSize;
  bool get measurementHeld => _heldSize != null;

  @override
  Future<Map<String, Object?>> hostRequest(
    Map<String, Object?> request, {
    Uint8List? data,
  }) async {
    final reply = await super.hostRequest(request, data: data);
    final command = request['command'] as Map?;
    if (command?['op'] == 'pageSize') {
      final size = completions.firstWhere(
        (result) => result['requestId'] == reply['requestId'],
      );
      final page = command!['page'];
      size['size'] = {
        'width': page == 1 ? middleWidth : 300.0,
        'height': switch (page) {
          1 => middleHeight,
          2 => 160.0,
          _ => 200.0,
        },
      };
      if (holdNextMeasurement || page == holdPage) {
        holdNextMeasurement = false;
        holdPage = null;
        completions.remove(size);
        _heldSize = size;
      }
    }
    return reply;
  }

  void releaseMeasurement() {
    if (_heldSize case final size?) completions.add(size);
    _heldSize = null;
  }
}

Widget _viewport(
  NativeDocument document,
  Size size,
  ValueChanged<NativeDocumentViewport> onReady, {
  GlobalKey? boundary,
  NativePagedViewportController? controller,
}) => MaterialApp(
  home: MediaQuery(
    data: const MediaQueryData(devicePixelRatio: 1),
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

Future<Color> _pixel(WidgetTester tester, GlobalKey boundaryKey) async {
  final boundary =
      boundaryKey.currentContext!.findRenderObject()! as RenderRepaintBoundary;
  return (await tester.runAsync(() async {
    final image = await boundary.toImage(pixelRatio: 1);
    try {
      final rgba = (await image.toByteData(
        format: ui.ImageByteFormat.rawRgba,
      ))!;
      final offset = (464 * image.width + 150) * 4;
      return Color.fromARGB(
        rgba.getUint8(offset + 3),
        rgba.getUint8(offset),
        rgba.getUint8(offset + 1),
        rgba.getUint8(offset + 2),
      );
    } finally {
      image.dispose();
    }
  }))!;
}

void main() {
  for (final changed in [false, true]) {
    testWidgets(
      changed
          ? 'a real page resize moves the next tile only after measurement'
          : 'unchanged page geometry keeps retained tiles still during a revision',
      (tester) async {
        final transport = _MixedPageTransport();
        final document = await NativeDocument.connect(transport);
        final boundary = GlobalKey();
        final opened = document.newDocument();
        await pumpUntil(tester, () => document.info != null);
        await opened;

        NativeDocumentViewport? ready;
        try {
          await tester.pumpWidget(
            _viewport(
              document,
              const Size(300, 540),
              (layout) => ready = layout,
              boundary: boundary,
            ),
          );
          await pumpUntil(
            tester,
            () =>
                ready?.hasExactPageSize(2) == true &&
                transport.regions.any((region) => region['page'] == 2),
          );
          await tester.pump();
          final before = ready!;
          expect(before.geometryFor(2).origin.dy, 492);
          expect(await _pixel(tester, boundary), const Color(0xff323232));

          if (changed) transport.middleHeight = 215;
          transport.holdNextMeasurement = true;
          transport.revision++;
          final info = document.refreshInfo();
          await pumpUntil(tester, () => transport.measurementHeld);
          await info;
          await tester.pump();

          expect(
            await _pixel(tester, boundary),
            const Color(0xff323232),
            reason: 'Retained pixels must stay put while exact sizes are refreshed.',
          );
          expect(
            ready!.geometryFor(2).origin.dy,
            before.geometryFor(2).origin.dy,
          );

          transport.releaseMeasurement();
          final expectedOrigin = changed ? 447.0 : 492.0;
          await pumpUntil(
            tester,
            () =>
                ready?.geometryFor(2).origin.dy == expectedOrigin &&
                transport.regions.any(
                  (region) =>
                      region['page'] == 2 &&
                      (region['target'] as Map)['revision'] == 1,
                ),
          );
          await tester.pump();
          expect(
            await _pixel(tester, boundary),
            changed ? const Color(0xff646464) : const Color(0xff323232),
          );
        } finally {
          transport.releaseMeasurement();
          await tester.pumpWidget(const SizedBox.shrink());
          await tester.pump(const Duration(milliseconds: 50));
          await tester.runAsync(document.dispose);
        }
      },
    );
  }

  testWidgets(
    'discovering a wider page in the background keeps the current page still',
    (tester) async {
      final transport = _MixedPageTransport()
        ..middleWidth = 450
        ..holdPage = 1;
      final document = await NativeDocument.connect(transport);
      final controller = NativePagedViewportController();
      NativeDocumentViewport? ready;
      final opened = document.newDocument();
      await pumpUntil(tester, () => document.info != null);
      await opened;
      try {
        await tester.pumpWidget(
          _viewport(
            document,
            const Size(300, 160),
            (layout) => ready = layout,
            controller: controller,
          ),
        );
        await pumpUntil(
          tester,
          () => transport.measurementHeld && ready != null,
        );
        controller.scrollTo(32);
        await pumpUntil(tester, () => ready?.scrollOffset == 32);
        final before = ready!.geometryFor(0);
        expect(before.origin, const Offset(0, -32));
        expect(before.zoom, 1);

        transport.releaseMeasurement();
        await pumpUntil(tester, () => ready?.hasExactPageSize(1) == true);
        final measured = ready!;
        expect(measured.pages[1].width, 450);
        final after = measured.geometryFor(0);
        expect(after.zoom, before.zoom);
        expect(after.origin, before.origin);
      } finally {
        transport.releaseMeasurement();
        await tester.pumpWidget(const SizedBox.shrink());
        await tester.pump(const Duration(milliseconds: 50));
        await tester.runAsync(document.dispose);
        controller.dispose();
      }
    },
  );
}
