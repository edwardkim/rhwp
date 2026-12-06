// Exercise the real IME/caret and viewport widgets with a gated Native worker
// and Android texture producer. Publication receipts do not measure GPU time.
import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_native_reference/rhwp_native_flutter.dart';

import 'native_android_gpu_view_test.dart' show AndroidPlugin, finish;
import 'native_document_view_test.dart' show pumpUntil;
import 'native_texture_multipage_test.dart' show EditingTransport;
import 'support/fake_gpu_presentation.dart';

class _CaretTransport extends EditingTransport {
  bool offscreen = false;
  bool repaginate = false;
  double startY = 790, endY = 848;
  bool holdCaret = false;
  Map<String, Object?>? heldCaret;

  @override
  Map<String, Object?> get info => {
    ...super.info,
    if (repaginate && offscreen) 'pageCount': 2,
  };

  @override
  Future<Map<String, Object?>> hostRequest(
    Map<String, Object?> request, {
    Uint8List? data,
  }) async {
    final command = request['command'] as Map?;
    final op = command?['op'];
    if (op == 'applyImeEdit' || op == 'executeCommand') offscreen = true;
    final reply = await super.hostRequest(request, data: data);
    if (op == 'pageSize' || op == 'caretRect') {
      final result = completions.firstWhere(
        (v) => v['requestId'] == reply['requestId'],
      );
      if (op == 'pageSize') {
        result['size'] = {'width': 1200.0, 'height': 1800.0};
      } else {
        result['caret'] = {
          'page': 0,
          'x': 24,
          'y': offscreen ? endY : startY,
          'height': 16,
        };
        if (holdCaret && offscreen) {
          heldCaret = result;
          completions.remove(result);
        }
      }
    }
    return reply;
  }

  void releaseCaret() {
    holdCaret = false;
    if (heldCaret case final result?) completions.add(result);
    heldCaret = null;
  }
}

void main() {
  for (final mode in [
    'typing',
    'motion',
    'late',
    'interior',
    'repaginate',
    'resize',
    'navigate',
  ]) {
    final edit = mode != 'motion';
    testWidgets('Android GPU caret reveal on a 2800x1481 tablet ($mode)', (
      tester,
    ) async {
      const dpr = 1.8250000476837158;
      tester.view.devicePixelRatio = dpr;
      tester.view.physicalSize = const Size(2800, 1481);
      debugDefaultTargetPlatformOverride = TargetPlatform.android;
      final transport = _CaretTransport()..autoRender = true;
      if (mode == 'interior') {
        transport.startY = 384;
        transport.endY = 384;
      }
      if (mode == 'repaginate') {
        transport.startY = 384;
        transport.repaginate = true;
      }
      final plugin = AndroidPlugin()
        ..frameFreezeSupported = true
        ..install();
      final document = await NativeDocument.connect(transport);
      final opening = document.newDocument();
      await pumpUntil(tester, () => document.info != null);
      await opening;
      final pages = NativePagedViewportController();
      final gpu = NativeTextureController(
        document: document,
        presentation: FakePresentation(),
        platform: NativeTexturePlatform.android,
        pollInterval: const Duration(milliseconds: 10),
      );
      NativeEditorController? editor;
      final userScroll = <double>[];
      try {
        await tester.pumpWidget(
          MaterialApp(
            home: NativePagedDocumentView(
              document: document,
              controller: pages,
              gpuController: gpu,
              touchNavigation: true,
              onControllerChanged: (v) => editor = v,
              onUserScroll: userScroll.add,
            ),
          ),
        );
        await pumpUntil(tester, () => gpu.canDisplay && editor?.ready == true);
        final texture = find.byType(Texture);
        final cover = find.byKey(const ValueKey('rhwp-native-texture-cover'));
        final origin = tester.getTopLeft(texture);
        await tester.tapAt(
          Offset(tester.getCenter(texture).dx, origin.dy + 32),
        );
        await pumpUntil(
          tester,
          () =>
              editor!.pending == 0 &&
              tester.testTextInput.hasAnyClients &&
              gpu.canDisplay,
        );
        expect(plugin.submissions.last['width'], 2800);
        expect(plugin.submissions.last['height'], 1481);
        final id = tester.widget<Texture>(texture).textureId;
        final initial = plugin.submissions.length;
        final captured = transport.capturedPages.length;
        plugin.publish = false;
        if (edit) {
          transport.holdCaret = true;
          tester.testTextInput.updateEditingValue(
            const TextEditingValue(
              text: 'AB',
              selection: TextSelection.collapsed(offset: 2),
            ),
          );
          await pumpUntil(tester, () => transport.heldCaret != null);
          expect(document.info!.revision, 1);
          await tester.pump();
          expect(cover, findsNothing);
          expect(tester.getTopLeft(texture), origin);
          if (mode == 'interior') {
            // A normal in-view keystroke can capture without waiting for
            // the native caret query to resolve.
            expect(gpu.documentSurfaceSize, isNotNull);
          } else if (mode != 'repaginate') {
            expect(gpu.documentSurfaceSize, isNull);
          }
          if (mode == 'late') {
            await tester.pump(const Duration(milliseconds: 180));
            expect(gpu.documentSurfaceSize, isNotNull);
            expect(cover, findsNothing);
          }
          if (mode == 'resize') {
            tester.view.physicalSize = const Size(1481, 2800);
            await tester.pump();
            expect(gpu.documentSurfaceSize!.width, closeTo(1481 / dpr, .01));
            expect(cover, findsOneWidget);
          }
          if (mode == 'navigate') {
            pages.scrollTo(165);
            await tester.pump();
            expect(gpu.documentSurfaceSize, isNotNull);
          }
          if (mode == 'repaginate') {
            expect(document.info!.pageCount, 2);
            await tester.pump(const Duration(milliseconds: 60));
            expect(
              plugin.submissions,
              hasLength(initial),
              reason:
                  'An edit that changes pagination waits for its moved caret.',
            );
          }
          transport.releaseCaret();
        } else {
          await tester.sendKeyEvent(LogicalKeyboardKey.arrowDown);
        }
        if (mode != 'typing' && mode != 'motion' && mode != 'repaginate') {
          plugin.publish = true;
          await pumpUntil(tester, () => editor!.pending == 0 && gpu.canDisplay);
          if (mode == 'navigate') expect(pages.scrollOffset, 165);
          expect(plugin.posted!['revision'], 1);
          expect(editor!.value.text, 'AB');
          expect(tester.widget<Texture>(texture).textureId, id);
          expect(pages.androidRendererStatus!['output'], 'gpuTexture');
          return;
        }
        await pumpUntil(
          tester,
          () =>
              pages.scrollOffset > 0 &&
              plugin.submissions
                  .skip(initial)
                  .any(
                    (frame) =>
                        (frame['placements'] as List).single['originY'] < 0,
                  ),
        );

        await tester.pump();
        expect(cover, findsNothing);
        if (!edit) {
          expect(tester.widget<Texture>(texture).freeze, isTrue);
          expect(
            tester.getTopLeft(texture).dy,
            closeTo(origin.dy - pages.scrollOffset, .01),
          );
        }
        final targets = plugin.submissions
            .skip(initial)
            .where((v) => (v['stamp']! as Map)['revision'] == (edit ? 1 : 0));
        expect(targets, hasLength(1));
        final placements = targets.single['placements']! as List;
        expect(
          placements.single['originY'],
          closeTo(-pages.scrollOffset * dpr, .01),
        );
        expect(userScroll, isEmpty);
        expect(
          transport.commands.where((op) => op.startsWith('render')),
          isEmpty,
        );
        plugin.publish = true;
        await pumpUntil(tester, () => gpu.canDisplay);
        await tester.pump();
        expect(editor!.caret!['y'], transport.endY);
        expect(tester.widget<Texture>(texture).textureId, id);
        expect(tester.widget<Texture>(texture).freeze, isFalse);
        expect(tester.getTopLeft(texture), origin);
        expect(pages.androidRendererStatus!['output'], 'gpuTexture');
        if (mode == 'repaginate') {
          await tester.pump(const Duration(milliseconds: 200));
          expect(targets, hasLength(1));
          expect(transport.capturedPages.length - captured, 1);
        }
        expect(tester.takeException(), isNull);
      } finally {
        transport.releaseCaret();
        await finish(tester, document, gpu, plugin);
        pages.dispose();
        tester.view.resetPhysicalSize();
        tester.view.resetDevicePixelRatio();
      }
    });
  }
}
