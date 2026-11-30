import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_native_reference/rhwp_native_flutter.dart';

import 'native_caret_follow_test.dart'
    show SelectionCaretTransport, openDocument;
import 'native_document_view_test.dart' show pumpUntil;

class _TileTransport extends SelectionCaretTransport
    implements NativeRasterTileTransport {
  var _tile = 0;
  final liveTiles = <int>{};
  final releasedTiles = <int>[];
  int stores = 0;

  @override
  bool get supportsNativeRasterTiles => true;

  @override
  Future<int> storeRasterTile(
    int buffer,
    int byteLength, {
    required int width,
    required int height,
    required int stride,
  }) async {
    expect(buffers.remove(buffer), hasLength(byteLength));
    expect(stride, width * 4);
    expect(byteLength, stride * height);
    released.add(buffer);
    ++stores;
    liveTiles.add(++_tile);
    return _tile;
  }

  @override
  void releaseRasterTile(int tile) {
    expect(liveTiles.remove(tile), isTrue);
    releasedTiles.add(tile);
  }
}

void main() {
  const channel = MethodChannel('rhwp/native_raster');
  TestWidgetsFlutterBinding.ensureInitialized();

  for (final fail in [false, true]) {
    testWidgets(
      fail
          ? 'a failed Android scene falls back to CPU without losing native tile ownership'
          : 'Android scenes present native tile IDs without copying Dart pixels',
      (tester) async {
        debugDefaultTargetPlatformOverride = TargetPlatform.android;
        final transport = _TileTransport();
        final document = await openDocument(tester, transport);
        final viewport = NativePagedViewportController();
        final scenes = <Map<Object?, Object?>>[];
        final gate = Completer<void>();
        NativeEditorController? editor;
        var ready = 0, destroyed = 0;
        TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger
            .setMockMethodCallHandler(channel, (call) async {
              final args = (call.arguments! as Map).cast<Object?, Object?>();
              switch (call.method) {
                case 'create':
                  return {'textureId': 0, 'generation': 1, 'available': true};
                case 'present':
                  scenes.add(args);
                  if ((args['tiles']! as List).isNotEmpty) {
                    await gate.future;
                    if (fail) throw PlatformException(code: 'surfaceFailure');
                  }
                  return {
                    'textureId': 0,
                    'generation': args['generation'],
                    'frameId': args['frameId'],
                    'posted': true,
                  };
                case 'destroy':
                  ++destroyed;
                  return null;
              }
              throw StateError('Unexpected channel operation');
            });
        try {
          await tester.pumpWidget(
            MaterialApp(
              home: Center(
                child: SizedBox(
                  width: 300,
                  height: 180,
                  child: NativePagedDocumentView(
                    document: document,
                    controller: viewport,
                    touchNavigation: true,
                    onControllerChanged: (value) => editor = value,
                    onViewportReady: (_) => ++ready,
                  ),
                ),
              ),
            ),
          );
          await pumpUntil(
            tester,
            () => scenes.any((scene) => (scene['tiles']! as List).isNotEmpty),
          );
          expect(transport.stores, greaterThan(0));
          expect(transport.copied, isEmpty);
          expect(ready, 0);
          gate.complete();
          if (fail) {
            await pumpUntil(
              tester,
              () => transport.copied.isNotEmpty && ready > 0,
            );
            expect(find.byType(Texture), findsNothing);
            expect(destroyed, 1);
          } else {
            await pumpUntil(
              tester,
              () => find.byType(Texture).evaluate().isNotEmpty && ready > 0,
            );
            expect(tester.widget<Texture>(find.byType(Texture)).textureId, 0);
            expect(transport.copied, isEmpty);
            final prior = scenes.length;
            viewport.scrollTo(35);
            await pumpUntil(
              tester,
              () => scenes.length > prior && editor?.ready == true,
            );
            final box = tester.getRect(find.byType(NativeEditorView));
            await tester.tapAt(box.topLeft + const Offset(55, 35));
            await pumpUntil(
              tester,
              () => transport.editorRequests.any((r) => r['op'] == 'hitTest'),
            );
            expect(transport.copied, isEmpty);
            final tiles = scenes.expand((s) => s['tiles']! as List).cast<Map>();
            expect(
              tiles.every(
                (tile) => tile['id'] is int && tile.containsKey('clipLeft'),
              ),
              isTrue,
            );
          }
        } finally {
          if (!gate.isCompleted) gate.complete();
          await tester.pumpWidget(const SizedBox.shrink());
          await tester.pump(const Duration(milliseconds: 100));
          await tester.runAsync(document.dispose);
          viewport.dispose();
          TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger
              .setMockMethodCallHandler(channel, null);
          debugDefaultTargetPlatformOverride = null;
        }
        expect(transport.liveTiles, isEmpty);
        expect(tester.takeException(), isNull);
      },
    );
  }
}
