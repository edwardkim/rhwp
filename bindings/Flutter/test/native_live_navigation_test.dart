import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_native_reference/rhwp_native_flutter.dart';

import 'native_document_view_test.dart' show pumpUntil;
import 'native_multipage_view_test.dart' show PagedTransport;

void main() {
  test('page number follows leading paper, gaps, and the document end', () {
    final dimensions = NativePageDimensions(
      pageCount: 3,
      estimate: const NativePageSize(300, 200),
    )..setPage(1, const NativePageSize(300, 200));
    NativeDocumentViewport layout(double y, {double height = 250}) =>
        NativeDocumentViewport.lazy(
          dimensions: dimensions,
          viewport: Size(300, height),
          scrollOffset: y,
        );
    final start = layout(0);
    expect(start.visiblePages.keys, [1]);
    expect(start.currentPage, 0);
    expect(layout(199).currentPage, 0);
    expect(layout(200).currentPage, 1);
    expect(layout(215).currentPage, 1);
    expect(layout(start.maxScrollExtent - 1).currentPage, 1);
    expect(layout(start.maxScrollExtent).currentPage, 2);
    expect(layout(0, height: 700).currentPage, 0);
  });

  testWidgets(
    'page feedback follows touch and inertia before raster delivery',
    (tester) async {
      final transport = PagedTransport()
        ..pages = 12
        ..gateNextBuffer = true;
      final document = await NativeDocument.connect(transport);
      final opened = document.newDocument();
      await pumpUntil(tester, () => document.info != null);
      await opened;
      final pages = NativePagedViewportController();
      final reported = <int>[], motion = <double>[];
      var paints = 0;
      try {
        await tester.pumpWidget(
          MaterialApp(
            home: Center(
              child: SizedBox(
                width: 300,
                height: 180,
                child: NativePagedDocumentView(
                  document: document,
                  controller: pages,
                  editable: false,
                  touchNavigation: true,
                  onCurrentPageChanged: reported.add,
                  onUserScroll: motion.add,
                  onViewportReady: (_) => ++paints,
                ),
              ),
            ),
          ),
        );
        await pumpUntil(tester, () => transport.bufferGates.isNotEmpty);
        final body = find.byType(NativePagedDocumentView);
        final center = tester.getCenter(body);
        final finger = await tester.startGesture(center);
        await finger.moveBy(const Offset(0, -40));
        await tester.pump();
        await finger.moveBy(const Offset(0, -190));
        await tester.pump();
        expect(reported, [0, 1], reason: 'The finger is still down.');
        expect(pages.currentPage, 1);
        expect(paints, 0);
        expect(motion.fold<double>(0, (sum, v) => sum + v), pages.scrollOffset);
        await finger.up();
        await tester.pump();

        motion.clear();
        pages.scrollTo(0);
        await tester.pump();
        expect(reported.last, 0);
        expect(motion, isEmpty);
        await tester.sendEventToBinding(
          PointerScrollEvent(
            position: center,
            scrollDelta: const Offset(0, 90),
          ),
        );
        await tester.pump();
        expect(motion, [90]);
        await tester.sendEventToBinding(
          PointerScrollEvent(
            position: center,
            scrollDelta: const Offset(0, -150),
          ),
        );
        await tester.pump();
        expect(motion, [90, -90]);
        await tester.sendKeyDownEvent(LogicalKeyboardKey.controlLeft);
        await tester.sendEventToBinding(
          PointerScrollEvent(
            position: center,
            scrollDelta: const Offset(0, -20),
          ),
        );
        await tester.sendKeyUpEvent(LogicalKeyboardKey.controlLeft);
        await tester.pump();
        expect(motion, [90, -90]);
        final pad = await tester.createGesture(
          kind: PointerDeviceKind.trackpad,
        );
        await pad.panZoomStart(center);
        await pad.panZoomUpdate(center, pan: const Offset(0, -45));
        await tester.pump();
        await pad.panZoomUpdate(center, pan: const Offset(0, -95));
        await tester.pump();
        expect(pages.scrollOffset, greaterThan(0));
        expect(
          motion.last,
          greaterThan(0),
          reason: 'Two-finger pan hides document chrome.',
        );
        final scrollEvents = motion.length;
        await pad.panZoomUpdate(center, pan: const Offset(0, -95), scale: 1.5);
        await tester.pump();
        expect(pages.zoom, greaterThan(1));
        expect(
          motion.length,
          scrollEvents,
          reason: 'Pinch anchoring does not hide chrome.',
        );
        await pad.panZoomEnd();
        await tester.pump();
        pages.setZoom(1);
        pages.scrollTo(130);
        await tester.pump();
        await tester.flingFrom(center, const Offset(0, -45), 2000);
        final atLift = pages.scrollOffset;
        expect(atLift, lessThan(200));
        final samplesAtLift = motion.length;
        await pumpUntil(tester, () => reported.last > 0);
        expect(motion.length, greaterThan(samplesAtLift));
        expect(pages.scrollOffset, greaterThan(atLift));
        expect(paints, 0);
        expect(reported, [0, 1, 0, 1]);
      } finally {
        for (final gate in transport.bufferGates) {
          if (!gate.isCompleted) gate.complete();
        }
        await tester.pumpWidget(const SizedBox());
        await tester.pump(const Duration(milliseconds: 150));
        await tester.runAsync(document.dispose);
        pages.dispose();
      }
    },
  );
}
