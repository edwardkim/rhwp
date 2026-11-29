import 'dart:ui' show SemanticsAction;

import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_native_reference/rhwp_native_flutter.dart';

import 'native_document_view_test.dart' show pumpUntil;

void main() {
  const owner = String.fromEnvironment('RHWP_OWNER_LIBRARY');
  const native = String.fromEnvironment('RHWP_NATIVE_LIBRARY');
  testWidgets(
    'a released native selection can be extended with a handle and copied',
    (tester) async {
      final semantics = tester.ensureSemantics();
      final document = (await tester.runAsync(() async {
        final transport = await NativeOwnerTransport.connect(
          dispatcherLibrary: owner,
          nativeLibrary: native,
        );
        return NativeDocument.connect(transport);
      }))!;
      Future<void> finish(Future<void> operation) async {
        var done = false;
        final tracked = operation.whenComplete(() {
          done = true;
        });
        await pumpUntil(tester, () => done);
        await tracked;
      }

      final navigation = NativePagedViewportController();
      NativeDocumentViewport? layout;
      NativeEditorController? controller;
      String? copied;
      try {
        await finish(document.newDocument());
        const size = Size(720, 360);
        await tester.pumpWidget(
          MaterialApp(
            theme: ThemeData(platform: TargetPlatform.android),
            home: Center(
              child: SizedBox.fromSize(
                size: size,
                child: NativePagedDocumentView(
                  document: document,
                  touchNavigation: true,
                  controller: navigation,
                  onViewportReady: (geometry) => layout = geometry,
                  onControllerChanged: (editor) => controller = editor,
                  writeClipboard: (text, _) async {
                    copied = text;
                  },
                ),
              ),
            ),
          ),
        );
        await pumpUntil(
          tester,
          () => controller?.ready == true && layout != null,
        );
        const text = '앞 한글 문서를 검증합니다 뒤';
        await finish(
          controller!.setEditingValue(
            const TextEditingValue(
              text: text,
              selection: TextSelection.collapsed(offset: text.length),
            ),
          ),
        );
        final transform = layout!.geometryFor(0);
        final origin = tester.getTopLeft(find.byType(NativeEditorView));
        Future<Offset> location(int scalar) async {
          Map<String, Object?>? result;
          await finish(
            document
                .request('caretRect', {
                  'position': {
                    'section': 0,
                    'paragraph': 0,
                    'scalarOffset': scalar,
                    'cellPath': <Object?>[],
                  },
                })
                .then<void>((reply) => result = reply),
          );
          return origin + transform.caret(result!['caret'] as Map).centerLeft;
        }

        final word = Offset.lerp(await location(2), await location(3), .6)!;
        final initialEnd = await location(4), nextEnd = await location(12);
        final finger = await tester.startGesture(word);
        await tester.pump(kLongPressTimeout);
        final end = find.byKey(const ValueKey('nativeSelectionEndHandle'));
        await pumpUntil(tester, () => end.evaluate().isNotEmpty);
        await finger.up();
        await tester.pump();
        final field = find.bySemanticsLabel('현재 문단 입력');
        expect(
          tester.getSemantics(field).getSemanticsData().textSelection,
          const TextSelection(baseOffset: 2, extentOffset: 4),
        );

        final offsetBeforeDrag = navigation.scrollOffset;
        await tester.drag(end, nextEnd - initialEnd);
        await pumpUntil(
          tester,
          () =>
              controller!.pending == 0 &&
              (document.info!.selection!['focus'] as Map)['scalarOffset'] == 12,
        );
        await tester.pump();
        expect(navigation.scrollOffset, offsetBeforeDrag);
        final node = tester.getSemantics(field);
        expect(
          node.getSemanticsData().textSelection,
          const TextSelection(baseOffset: 2, extentOffset: 12),
        );
        node.owner!.performAction(node.id, SemanticsAction.copy);
        await pumpUntil(
          tester,
          () => copied != null && controller!.pending == 0,
        );
        expect(copied, text.substring(2, 12));
      } finally {
        await tester.pumpWidget(const SizedBox.shrink());
        await tester.pump();
        await finish(document.dispose());
        navigation.dispose();
        semantics.dispose();
      }
    },
    timeout: const Timeout(Duration(seconds: 60)),
    skip: owner.isEmpty || native.isEmpty,
  );
}
