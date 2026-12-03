import 'dart:async';

import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_native_reference/src/native_document.dart';
import 'package:rhwp_native_reference/src/native_ffi.dart';

import 'native_multipage_view_test.dart' show PagedTransport;
import 'support/fake_transport.dart' show waitFor;

class _TileTransport extends PagedTransport
    implements NativeRasterTileTransport {
  @override
  bool supportsNativeRasterTiles = true;
  final stored = <Map<String, int>>[];
  final releasedTiles = <int>[];
  Completer<int>? storeGate;

  @override
  Future<int> storeRasterTile(
    int buffer,
    int byteLength, {
    required int width,
    required int height,
    required int stride,
  }) async {
    stored.add({
      'buffer': buffer,
      'length': byteLength,
      'width': width,
      'height': height,
      'stride': stride,
    });
    try {
      return storeGate == null ? 800 : await storeGate!.future;
    } finally {
      released.add(buffer);
      buffers.remove(buffer);
    }
  }

  @override
  void releaseRasterTile(int tile) => releasedTiles.add(tile);
}

Future<NativeDocument> open(PagedTransport transport) async {
  final document = await NativeDocument.connect(transport);
  await document.newDocument();
  return document;
}

Future<NativeRasterFrame?> render(
  NativeDocument document, {
  bool native = true,
}) => document.renderRegion(
  page: 0,
  x: 13,
  y: 17,
  width: 3,
  height: 2,
  scale: 2,
  nativeRaster: native,
);

void main() {
  test(
    'Native raster transfer returns geometry and an id without Dart pixels',
    () async {
      final transport = _TileTransport();
      final document = await open(transport);
      try {
        final frame = (await render(document))!;
        expect(frame.nativeTileId, 800);
        expect(frame.pixels, isEmpty);
        expect([frame.width, frame.height, frame.stride], [6, 4, 24]);
        expect([frame.originX, frame.originY, frame.scale], [26, 34, 2]);
        expect(transport.copied, isEmpty);
        expect(transport.stored.single, {
          'buffer': transport.released.single,
          'length': 96,
          'width': 6,
          'height': 4,
          'stride': 24,
        });
        expect(transport.buffers, isEmpty);
        expect(transport.releasedTiles, isEmpty);
        frame.releaseNativeTile!();
        frame.releaseNativeTile!();
        expect(transport.releasedTiles, [800]);
      } finally {
        await document.dispose();
      }
    },
  );

  for (final (native, supported) in [(false, true), (true, false)]) {
    test(
      'CPU fallback preserves pixels for requested=$native supported=$supported',
      () async {
        final transport = _TileTransport()
          ..supportsNativeRasterTiles = supported;
        final document = await open(transport);
        try {
          final frame = (await render(document, native: native))!;
          expect(frame.nativeTileId, isNull);
          expect(frame.releaseNativeTile, isNull);
          expect(frame.pixels, hasLength(96));
          expect(transport.copied, hasLength(1));
          expect(transport.released, transport.copied);
          expect(transport.stored, isEmpty);
        } finally {
          await document.dispose();
        }
      },
    );
  }

  test(
    'an older transport without native tile support keeps the CPU path',
    () async {
      final transport = PagedTransport();
      final document = await open(transport);
      try {
        final frame = (await render(document))!;
        expect(frame.nativeTileId, isNull);
        expect(frame.pixels, hasLength(96));
        expect(transport.copied, hasLength(1));
        expect(transport.released, transport.copied);
      } finally {
        await document.dispose();
      }
    },
  );

  test(
    'a changed view releases a native tile whose transfer finished late',
    () async {
      final transport = _TileTransport()..storeGate = Completer<int>();
      final document = await open(transport);
      try {
        final rendering = render(document);
        await waitFor(() => transport.stored.isNotEmpty);
        document.beginView();
        transport.storeGate!.complete(800);
        expect(await rendering, isNull);
        expect(transport.copied, isEmpty);
        expect(transport.released, hasLength(1));
        expect(transport.releasedTiles, [800]);
      } finally {
        await document.dispose();
      }
    },
  );

  test(
    'document close releases a late native tile without publishing a frame',
    () async {
      final transport = _TileTransport()..storeGate = Completer<int>();
      final document = await open(transport);
      final rendering = render(document)
          .then<Object?>((frame) => frame, onError: (Object error) => error);
      await waitFor(() => transport.stored.isNotEmpty);
      await document.dispose();
      expect(await rendering, isA<NativeDisposedException>());
      transport.storeGate!.complete(800);
      await waitFor(() => transport.releasedTiles.isNotEmpty);
      expect(transport.copied, isEmpty);
      expect(transport.released, hasLength(1));
      expect(transport.releasedTiles, [800]);
      expect(transport.closes, 1);
    },
  );

  test(
    'failed transfer consumes its buffer once and allows a CPU retry',
    () async {
      final transport = _TileTransport()..storeGate = Completer<int>();
      final document = await open(transport);
      try {
        final rendering = render(document);
        final failed = expectLater(
          rendering,
          throwsA(isA<NativeCallException>()),
        );
        await waitFor(() => transport.stored.isNotEmpty);
        transport.storeGate!.completeError(
          const NativeCallException('tileStore', 'No tile memory.'),
        );
        await failed;
        expect(transport.released, hasLength(1));
        expect(transport.releasedTiles, isEmpty);
        expect(transport.buffers, isEmpty);
        final retry = (await render(document, native: false))!;
        expect(retry.pixels, hasLength(96));
        expect(retry.nativeTileId, isNull);
        expect(transport.released, hasLength(2));
        expect(transport.copied, hasLength(1));
      } finally {
        await document.dispose();
      }
    },
  );
}
