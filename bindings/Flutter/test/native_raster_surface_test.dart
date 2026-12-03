import 'dart:async';

import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_native_reference/src/native_raster_surface.dart';

const channel = MethodChannel('rhwp/native_raster');
const codec = StandardMethodCodec();
final messenger =
    TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger;

Future<void> lifecycle(
  int id,
  int generation,
  bool available, {
  String? error,
}) async {
  final reply = Completer<void>();
  await messenger.handlePlatformMessage(
    channel.name,
    codec.encodeMethodCall(
      MethodCall('surfaceChanged', {
        'textureId': id,
        'generation': generation,
        'available': available,
        'error': error,
      }),
    ),
    (_) => reply.complete(),
  );
  await reply.future;
}

Future<bool> scene(
  NativeRasterSurface surface, {
  int width = 720,
  int height = 480,
}) => surface.present(
  width: width,
  height: height,
  background: 0xffdddddd,
  pages: const [
    {'left': 12.0, 'top': 8.0, 'right': 708.0, 'bottom': 472.0},
  ],
  tiles: const [
    {
      'id': 42,
      'left': 12.0,
      'top': 8.0,
      'right': 268.0,
      'bottom': 264.0,
      'clipLeft': 12.0,
      'clipTop': 8.0,
      'clipRight': 708.0,
      'clipBottom': 472.0,
    },
  ],
);

Map<String, Object?> posted(
  Map request, {
  int? generation,
  bool posted = true,
}) => {
  'textureId': request['textureId'],
  'frameId': request['frameId'],
  'generation': generation ?? request['generation'],
  'posted': posted,
};

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();
  late List<MethodCall> calls;
  late List<NativeRasterSurface> surfaces;
  late int nextTexture;
  Future<Object?> Function(MethodCall)? override;

  Future<Object?> handle(MethodCall call) async {
    calls.add(call);
    final custom = override;
    if (custom != null) return custom(call);
    final request = call.arguments as Map;
    switch (call.method) {
      case 'create':
        return {'textureId': nextTexture++, 'generation': 1, 'available': true};
      case 'present':
        return posted(request);
      case 'destroy':
        return null;
    }
    throw MissingPluginException(call.method);
  }

  Future<NativeRasterSurface> open({int width = 720, int height = 480}) async {
    final surface = await NativeRasterSurface.create(width, height);
    surfaces.add(surface);
    return surface;
  }

  setUp(() {
    calls = [];
    surfaces = [];
    nextTexture = 0;
    override = null;
    messenger.setMockMethodCallHandler(channel, handle);
  });

  tearDown(() async {
    override = null;
    for (final surface in surfaces) {
      await surface.disposeSurface();
    }
    messenger.setMockMethodCallHandler(channel, null);
  });

  test(
    'the surface sends geometry and native tile IDs without pixel bytes',
    () async {
      final surface = await open();
      expect(surface.textureId, 0);
      expect(surface.width, 720);
      expect(surface.height, 480);
      expect(await scene(surface), isTrue);
      final request = calls.last.arguments as Map;
      expect(request, {
        'textureId': 0,
        'generation': 1,
        'frameId': 1,
        'width': 720,
        'height': 480,
        'background': 0xffdddddd,
        'pages': [
          {'left': 12.0, 'top': 8.0, 'right': 708.0, 'bottom': 472.0},
        ],
        'tiles': [
          {
            'id': 42,
            'left': 12.0,
            'top': 8.0,
            'right': 268.0,
            'bottom': 264.0,
            'clipLeft': 12.0,
            'clipTop': 8.0,
            'clipRight': 708.0,
            'clipBottom': 472.0,
          },
        ],
      });
    },
  );

  test(
    'one channel routes lifecycle changes to the matching live texture',
    () async {
      final first = await open();
      final second = await open();
      var firstChanges = 0, secondChanges = 0;
      first.addListener(() => ++firstChanges);
      second.addListener(() => ++secondChanges);
      await lifecycle(first.textureId, 2, false);
      expect(first.available, isFalse);
      expect(second.available, isTrue);
      expect([firstChanges, secondChanges], [1, 0]);
      await lifecycle(first.textureId, 1, true);
      expect(first.available, isFalse);
      await lifecycle(first.textureId, 2, true);
      await lifecycle(first.textureId, 2, true);
      expect(first.available, isTrue);
      expect([firstChanges, secondChanges], [2, 0]);
    },
  );

  test(
    'a lifecycle event during create wins the older create response',
    () async {
      override = (call) async {
        if (call.method == 'create') {
          await lifecycle(0, 2, false);
          await lifecycle(0, 1, true);
          return {'textureId': 0, 'generation': 1, 'available': true};
        }
        return null;
      };
      final surface = await open();
      expect(surface.generation, 2);
      expect(surface.available, isFalse);
      await lifecycle(0, 3, true);
      expect(surface.generation, 3);
      expect(surface.available, isTrue);
    },
  );

  test(
    'out-of-order scene acknowledgements cannot post an older frame',
    () async {
      final surface = await open();
      final pending = <Completer<Object?>>[];
      final requests = <Map>[];
      override = (call) {
        final completer = Completer<Object?>();
        pending.add(completer);
        requests.add(Map.of(call.arguments as Map));
        return completer.future;
      };
      final first = scene(surface);
      final second = scene(surface);
      await Future<void>.delayed(Duration.zero);
      expect(requests.map((r) => r['frameId']), [1, 2]);
      pending[1].complete(posted(requests[1]));
      expect(await second, isTrue);
      pending[0].complete(posted(requests[0]));
      expect(await first, isFalse);
    },
  );

  test(
    'surface loss invalidates a pending post and old resume notifications',
    () async {
      final surface = await open();
      final pending = Completer<Object?>();
      late Map request;
      override = (call) {
        request = Map.of(call.arguments as Map);
        return pending.future;
      };
      final posting = scene(surface);
      await Future<void>.delayed(Duration.zero);
      await lifecycle(surface.textureId, 2, false);
      pending.complete(posted(request));
      expect(await posting, isFalse);
      final count = calls.length;
      expect(await scene(surface), isFalse);
      expect(calls, hasLength(count));
      await lifecycle(surface.textureId, 1, true);
      expect(surface.available, isFalse);
      await lifecycle(surface.textureId, 3, true);
      override = null;
      expect(await scene(surface), isTrue);
    },
  );

  test('a resume delivered before the resize reply stays available', () async {
    final surface = await open();
    override = (call) async {
      final request = call.arguments as Map;
      await lifecycle(surface.textureId, 2, true);
      return posted(request, generation: 2, posted: false);
    };
    expect(await scene(surface, width: 1080, height: 720), isFalse);
    expect(surface.width, 1080);
    expect(surface.height, 720);
    expect(surface.generation, 2);
    expect(surface.available, isTrue);
    override = null;
    expect(await scene(surface, width: 1080, height: 720), isTrue);
  });

  test(
    'a resize reply waits for its new surface before accepting a post',
    () async {
      final surface = await open();
      override = (call) async =>
          posted(call.arguments as Map, generation: 2, posted: false);
      expect(await scene(surface, width: 1080, height: 720), isFalse);
      expect(surface.generation, 2);
      expect(surface.available, isFalse);
      await lifecycle(surface.textureId, 2, true);
      override = null;
      expect(await scene(surface, width: 1080, height: 720), isTrue);
    },
  );

  test('fatal native errors stay visible and block new scenes', () async {
    final surface = await open();
    await lifecycle(surface.textureId, 2, false, error: 'presentationFailed');
    expect(surface.error, 'presentationFailed');
    expect(surface.available, isFalse);
    await lifecycle(surface.textureId, 2, true);
    expect(surface.available, isFalse);
    final count = calls.length;
    expect(await scene(surface), isFalse);
    expect(calls, hasLength(count));
  });

  test(
    'close ignores a late post and destroys the platform texture once',
    () async {
      final surface = await open();
      var changes = 0;
      surface.addListener(() => ++changes);
      final pending = Completer<Object?>();
      late Map request;
      override = (call) async {
        if (call.method == 'destroy') return null;
        request = Map.of(call.arguments as Map);
        return pending.future;
      };
      final posting = scene(surface);
      await Future<void>.delayed(Duration.zero);
      final close = surface.disposeSurface();
      expect(identical(close, surface.disposeSurface()), isTrue);
      await close;
      await lifecycle(surface.textureId, 4, true);
      pending.complete(posted(request));
      expect(await posting, isFalse);
      expect(surface.isDisposed, isTrue);
      expect(surface.available, isFalse);
      expect(changes, 0);
      expect(calls.where((call) => call.method == 'destroy'), hasLength(1));
    },
  );

  test(
    'plugin failures propagate for CPU fallback but late close errors do not',
    () async {
      final surface = await open();
      override = (_) => throw PlatformException(code: 'presentationFailed');
      await expectLater(scene(surface), throwsA(isA<PlatformException>()));
      final pending = Completer<Object?>();
      override = (call) async {
        if (call.method == 'destroy') return null;
        return pending.future;
      };
      final posting = scene(surface);
      await Future<void>.delayed(Duration.zero);
      await surface.disposeSurface();
      pending.completeError(PlatformException(code: 'closed'));
      expect(await posting, isFalse);
    },
  );

  test('unsupported create and malformed replies preserve fallback', () async {
    override = (_) => throw MissingPluginException();
    await expectLater(open(), throwsA(isA<MissingPluginException>()));
    override = (_) async => {'available': true};
    await expectLater(open(), throwsFormatException);
  });

  test(
    'a malformed creation reply closes its newly allocated texture',
    () async {
      override = (call) async =>
          call.method == 'create' ? {'textureId': 0, 'available': true} : null;
      await expectLater(open(), throwsFormatException);
      final destroy = calls.where((call) => call.method == 'destroy').single;
      expect(destroy.arguments, {'textureId': 0});
    },
  );

  test('32 MiB viewport bounds support high density tablets', () async {
    final surface = await open(width: 2960, height: 1848);
    expect(surface.width, 2960);
    expect(surface.height, 1848);
    final count = calls.length;
    for (final size in [(0, 10), (8193, 1), (4096, 4097)]) {
      await expectLater(
        NativeRasterSurface.create(size.$1, size.$2),
        throwsArgumentError,
      );
      await expectLater(
        scene(surface, width: size.$1, height: size.$2),
        throwsArgumentError,
      );
    }
    expect(calls, hasLength(count));
  });
}
