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

Future<void> _drainRasterWork(WidgetTester tester) async {
  for (var frame = 0; frame < 25; ++frame) {
    await tester.pump(const Duration(milliseconds: 10));
    await tester.runAsync(
      () => Future<void>.delayed(const Duration(milliseconds: 1)),
    );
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

  testWidgets(
    'a replacement document presents after an old Surface post completes',
    (tester) async {
      debugDefaultTargetPlatformOverride = TargetPlatform.android;
      final oldTransport = _TileTransport(), newTransport = _TileTransport();
      final oldDocument = await openDocument(tester, oldTransport);
      final newDocument = await openDocument(tester, newTransport);
      final viewport = NativePagedViewportController();
      final scenes = <Map<Object?, Object?>>[];
      final created = <int>[], destroyed = <int>[];
      final ready = <NativeDocument>[];
      final oldPost = Completer<void>();
      TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger
          .setMockMethodCallHandler(channel, (call) async {
            final args = (call.arguments! as Map).cast<Object?, Object?>();
            switch (call.method) {
              case 'create':
                final id = created.length;
                created.add(id);
                return {'textureId': id, 'generation': 1, 'available': true};
              case 'present':
                scenes.add(args);
                if (args['textureId'] == 0 &&
                    (args['tiles']! as List).isNotEmpty) {
                  await oldPost.future;
                }
                return {
                  'textureId': args['textureId'],
                  'generation': args['generation'],
                  'frameId': args['frameId'],
                  'posted': true,
                };
              case 'destroy':
                destroyed.add(args['textureId']! as int);
                return null;
            }
            throw StateError('Unexpected channel operation');
          });
      Widget view(NativeDocument document) => MaterialApp(
        home: Center(
          child: SizedBox(
            width: 300,
            height: 180,
            child: NativePagedDocumentView(
              document: document,
              controller: viewport,
              touchNavigation: true,
              onViewportReady: (_) => ready.add(document),
            ),
          ),
        ),
      );
      try {
        expect(oldDocument.info!.documentId, newDocument.info!.documentId);
        await tester.pumpWidget(view(oldDocument));
        await pumpUntil(
          tester,
          () => scenes.any((scene) => (scene['tiles']! as List).isNotEmpty),
        );
        await _drainRasterWork(tester);
        final oldStores = oldTransport.stores;
        final heldTiles = (scenes.last['tiles']! as List)
            .cast<Map>()
            .map((tile) => tile['id']! as int)
            .toSet();
        expect(heldTiles, isNotEmpty);
        await tester.pumpWidget(view(newDocument));
        await pumpUntil(
          tester,
          () => created.length == 2 && newTransport.stores >= oldStores,
        );
        // Finish the new document's raster work before releasing the old post;
        // its completion must schedule the new Surface without another edit.
        await _drainRasterWork(tester);
        expect(destroyed, [0]);
        expect(scenes.where((scene) => scene['textureId'] == 1), isEmpty);
        expect(heldTiles.every(oldTransport.liveTiles.contains), isTrue);
        expect(ready, isEmpty);
        oldPost.complete();
        await _drainRasterWork(tester);
        expect(
          scenes.where((scene) => scene['textureId'] == 1),
          isNotEmpty,
          reason: 'The new Surface must post after the old post completes.',
        );
        await pumpUntil(tester, () => ready.contains(newDocument));
        expect(ready, everyElement(same(newDocument)));
        expect(tester.widget<Texture>(find.byType(Texture)).textureId, 1);
        expect(
          scenes.where(
            (scene) =>
                scene['textureId'] == 1 && (scene['tiles']! as List).isNotEmpty,
          ),
          isNotEmpty,
        );
        expect(oldTransport.liveTiles, isEmpty);
        expect(oldTransport.copied, isEmpty);
        expect(newTransport.copied, isEmpty);
      } finally {
        if (!oldPost.isCompleted) oldPost.complete();
        await tester.pumpWidget(const SizedBox.shrink());
        await tester.pump(const Duration(milliseconds: 100));
        await tester.runAsync(oldDocument.dispose);
        await tester.runAsync(newDocument.dispose);
        viewport.dispose();
        TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger
            .setMockMethodCallHandler(channel, null);
        debugDefaultTargetPlatformOverride = null;
      }
      expect(oldTransport.liveTiles, isEmpty);
      expect(newTransport.liveTiles, isEmpty);
      expect(destroyed, [0, 1]);
      expect(tester.takeException(), isNull);
    },
  );

  testWidgets('zoomed drag submits only tiles that intersect the surface', (
    tester,
  ) async {
    debugDefaultTargetPlatformOverride = TargetPlatform.android;
    final transport = _TileTransport()..pages = 1;
    final document = await openDocument(tester, transport);
    final viewport = NativePagedViewportController();
    final scenes = <Map>[];
    final messenger =
        TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger;
    messenger.setMockMethodCallHandler(channel, (call) async {
      final args = call.arguments! as Map;
      switch (call.method) {
        case 'create':
          return {'textureId': 0, 'generation': 1, 'available': true};
        case 'present':
          scenes.add(args);
          return {
            'textureId': 0,
            'generation': args['generation'],
            'frameId': args['frameId'],
            'posted': true,
          };
        case 'destroy':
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
                editable: false,
                touchNavigation: true,
              ),
            ),
          ),
        ),
      );
      await pumpUntil(tester, () => transport.stores > 0);
      viewport.setZoom(4);
      // Populate several disjoint columns of the same page.
      for (final x in [0.0, 240.0, 480.0, 720.0, 0.0]) {
        viewport.scrollTo(0, horizontal: x);
        await _drainRasterWork(tester);
      }
      final firstTiles = {
        for (final tile in scenes.last['tiles'] as List) tile['id'],
      };
      final stores = transport.stores;
      final gesture = await tester.startGesture(
        tester.getCenter(find.byType(NativePagedDocumentView)),
      );
      await gesture.moveBy(const Offset(-30, 0));
      await tester.pump();
      final startX = viewport.horizontalOffset;
      int submitted = 0, visible = 0, bytes = 0;
      final exposed = <Object?>{};
      for (final dx in [-96.0, -96.0, -96.0, 96.0, 96.0, 96.0]) {
        final previous = scenes.length;
        await gesture.moveBy(Offset(dx, 0));
        await pumpUntil(tester, () => scenes.length > previous);
        final scene = scenes.last;
        final clip = Rect.fromLTRB(
          0,
          0,
          (scene['width'] as int).toDouble(),
          (scene['height'] as int).toDouble(),
        );
        bytes += const StandardMethodCodec()
            .encodeMethodCall(MethodCall('present', scene))
            .lengthInBytes;
        for (final tile in scene['tiles'] as List) {
          submitted++;
          final bounds = Rect.fromLTRB(
            tile['left'] as double,
            tile['top'] as double,
            tile['right'] as double,
            tile['bottom'] as double,
          );
          if (clip.overlaps(bounds)) {
            visible++;
            exposed.add(tile['id']);
          }
        }
      }
      await gesture.up();
      debugPrint(
        'zoomed drag: $submitted submitted, $visible visible, $bytes bytes',
      );
      expect(submitted, visible);
      expect(viewport.horizontalOffset, closeTo(startX, 0.01));
      expect(firstTiles, isNotEmpty);
      expect(exposed.difference(firstTiles), isNotEmpty);
      expect(
        (scenes.last['tiles'] as List).map((tile) => tile['id']),
        containsAll(firstTiles),
      );
      expect(transport.stores, stores);
    } finally {
      await tester.pumpWidget(const SizedBox.shrink());
      await tester.pump(const Duration(milliseconds: 100));
      await tester.runAsync(document.dispose);
      viewport.dispose();
      messenger.setMockMethodCallHandler(channel, null);
      debugDefaultTargetPlatformOverride = null;
    }
    expect(transport.liveTiles, isEmpty);
  });

  testWidgets('read-only mode retains the Android Surface and cached tiles', (
    tester,
  ) async {
    debugDefaultTargetPlatformOverride = TargetPlatform.android;
    final transport = _TileTransport();
    final document = await openDocument(tester, transport);
    final viewport = NativePagedViewportController();
    final scenes = <Map<Object?, Object?>>[];
    var created = 0, destroyed = 0, ready = 0;
    TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger
        .setMockMethodCallHandler(channel, (call) async {
          final args = (call.arguments! as Map).cast<Object?, Object?>();
          switch (call.method) {
            case 'create':
              return {
                'textureId': created++,
                'generation': 1,
                'available': true,
              };
            case 'present':
              scenes.add(args);
              return {
                'textureId': args['textureId'],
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
    Widget view({required bool editable, double height = 180}) => MaterialApp(
      home: Center(
        child: SizedBox(
          width: 300,
          height: height,
          child: NativePagedDocumentView(
            document: document,
            controller: viewport,
            editable: editable,
            touchNavigation: true,
            onViewportReady: (_) => ++ready,
          ),
        ),
      ),
    );
    try {
      await tester.pumpWidget(view(editable: true));
      await pumpUntil(tester, () => ready > 0);
      await _drainRasterWork(tester);
      final cached = Set<int>.of(transport.liveTiles);
      final stores = transport.stores;
      expect(cached, isNotEmpty);
      await tester.pumpWidget(view(editable: false));
      await _drainRasterWork(tester);
      expect(created, 1);
      expect(destroyed, 0);
      expect(tester.widget<Texture>(find.byType(Texture)).textureId, 0);
      expect(transport.liveTiles, cached);
      expect(transport.stores, stores);
      tester.view.viewInsets = const FakeViewPadding(bottom: 80);
      await tester.pumpWidget(view(editable: true, height: 100));
      await _drainRasterWork(tester);
      expect(tester.getSize(find.byType(NativeEditorView)).height, 100);
      expect(tester.getSize(find.byType(Texture)).height, 180);
      expect(
        scenes.last['height'],
        (180 * tester.view.devicePixelRatio).ceil(),
      );
      tester.view.resetViewInsets();
      await tester.pumpWidget(view(editable: true));
      await _drainRasterWork(tester);
      final prior = scenes.length;
      viewport.scrollTo(35);
      await pumpUntil(tester, () => scenes.length > prior);
      expect(scenes.last['textureId'], 0);
      expect(scenes.last['tiles']! as List, isNotEmpty);
      expect(created, 1);
      expect(destroyed, 0);
      expect(transport.copied, isEmpty);
    } finally {
      tester.view.resetViewInsets();
      await tester.pumpWidget(const SizedBox.shrink());
      await tester.pump(const Duration(milliseconds: 100));
      await tester.runAsync(document.dispose);
      viewport.dispose();
      TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger
          .setMockMethodCallHandler(channel, null);
      debugDefaultTargetPlatformOverride = null;
    }
    expect(transport.liveTiles, isEmpty);
    expect(destroyed, 1);
    expect(tester.takeException(), isNull);
  });
}
