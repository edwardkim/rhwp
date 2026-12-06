import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_native_reference/rhwp_native_flutter.dart';

import 'native_document_view_test.dart' show pumpUntil;
import 'native_editor_view_test.dart' show ViewTransport;

class _PagePainter extends CustomPainter {
  int paints = 0;
  @override
  void paint(Canvas canvas, Size size) {
    paints++;
    canvas.drawColor(Colors.white, BlendMode.src);
  }

  @override
  bool shouldRepaint(_PagePainter oldDelegate) => false;
}

void main() {
  testWidgets('caret updates do not repaint stationary document pixels', (
    tester,
  ) async {
    final document = await NativeDocument.connect(ViewTransport());
    final painter = _PagePainter();
    NativeEditorController? editor;
    try {
      final opening = document.newDocument();
      await pumpUntil(tester, () => document.info != null);
      await opening;
      const size = Size(200, 220);
      await tester.pumpWidget(
        MaterialApp(
          home: Center(
            child: SizedBox.fromSize(
              size: size,
              child: NativeEditorView(
                document: document,
                pageViewports: {
                  0: NativePageViewport.fit(
                    const NativePageSize(200, 220),
                    size,
                  ),
                },
                backgroundBuilder: (_) => CustomPaint(painter: painter),
                onControllerChanged: (value) => editor = value,
              ),
            ),
          ),
        ),
      );
      await pumpUntil(tester, () => editor?.ready == true);
      await tester.tapAt(tester.getCenter(find.byType(NativeEditorView)));
      await pumpUntil(tester, () => editor!.pending == 0);
      await tester.pump();
      expect(painter.paints, greaterThan(0));
      final initial = painter.paints;
      for (var i = 0; i < 8; i++) {
        final point = editor!.point(0, 50 + i.toDouble(), 50);
        await pumpUntil(tester, () => editor!.pending == 0);
        await point;
        await tester.pump();
      }
      expect(painter.paints - initial, 0);
    } finally {
      await tester.pumpWidget(const SizedBox.shrink());
      await tester.pump(const Duration(milliseconds: 500));
      await tester.runAsync(document.dispose);
    }
  });
}
