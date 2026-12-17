import 'dart:async';
import 'dart:typed_data';

import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_native_reference/rhwp_native.dart';

import 'support/fake_transport.dart';

class _InputTransport extends FakeTransport {
  Completer<void>? nextRasterAdmission;

  @override
  Future<Map<String, Object?>> hostRequest(
    Map<String, Object?> request, {
    Uint8List? data,
  }) async {
    final command = request['command'] as Map?;
    if (command?['op'] == 'hitTest') {
      commands.add('hitTest');
      final id = ++serial;
      completions.add({'ok': true, 'requestId': id, 'kind': 'hit'});
      return {'ok': true, 'requestId': id};
    }
    final reply = await super.hostRequest(request, data: data);
    if (command?['op'] == 'renderTiledRegion') {
      final admission = nextRasterAdmission;
      nextRasterAdmission = null;
      await admission?.future;
    }
    return reply;
  }
}

class _SelectionTransport extends FakeTransport {
  int? offset = 0;
  int? compositionId;

  @override
  Map<String, Object?> get info {
    final position = {
      'section': 0,
      'paragraph': 0,
      'scalarOffset': offset,
      'cellPath': [],
    };
    return {
      ...super.info,
      'editing': true,
      if (offset != null) 'selection': {'anchor': position, 'focus': position},
      'compositionId': compositionId,
    };
  }

  @override
  Future<Map<String, Object?>> hostRequest(
    Map<String, Object?> request, {
    Uint8List? data,
  }) async {
    final reply = await super.hostRequest(request, data: data);
    if ((request['command'] as Map?)?['op'] == 'executeCommand') {
      completions.add({
        'ok': true,
        'requestId': reply['requestId'],
        'kind': 'command',
        'outcome': {'revision': ++revision},
      });
    }
    return reply;
  }
}

void main() {
  test(
    'new/info/page/render returns owned bytes after native release',
    () async {
      final transport = FakeTransport();
      final document = await NativeDocument.connect(transport);
      addTearDown(document.dispose);
      final opened = await document.newDocument();
      expect((await document.refreshInfo()).documentId, opened.documentId);
      expect((await document.pageSize(0)).width, 4);
      final view = document.beginView();
      final frame = await document.renderRegion(
        page: 0,
        x: 0,
        y: 0,
        width: 4,
        height: 4,
        scale: 1,
        viewGeneration: view,
      );
      expect(frame!.pixels.length, 64);
      expect(transport.released, [42]);
      expect(document.isCurrent(frame.stamp), isTrue);
      expect(transport.commands, [
        'new',
        'info',
        'pageSize',
        'renderTiledRegion',
      ]);
    },
  );

  test(
    'selection-bound commands reject an invalid captured selection',
    () async {
      const command = {'command': 'insertEquation', 'script': 'x'};
      final staleSelection = isA<NativeCallException>().having(
        (error) => error.code,
        'code',
        'staleSelection',
      );
      for (final composing in [false, true]) {
        final transport = _SelectionTransport()
          ..offset = composing ? 0 : null
          ..compositionId = composing ? 1 : null;
        final document = await NativeDocument.connect(transport);
        addTearDown(document.dispose);
        final captured = await document.newDocument();
        if (composing) {
          expect(captured.selection, isNotNull);
          expect(captured.compositionId, 1);
          transport.compositionId = null;
          final settled = await document.refreshInfo();
          expect(settled.compositionId, isNull);
          expect(settled.selection, captured.selection);
          expect(settled.revision, captured.revision);
        } else {
          expect(captured.selection, isNull);
        }

        expect(
          () => document.executeCommandAtSelection(command, captured),
          throwsA(staleSelection),
        );
        expect(transport.commands, isNot(contains('executeCommand')));
      }
    },
  );

  test(
    'queued selection-bound commands check the current caret and composition',
    () async {
      const command = {'command': 'insertEquation', 'script': 'x'};
      for (final change in ['selection', 'composition', 'unchanged']) {
        final transport = _SelectionTransport();
        final document = await NativeDocument.connect(transport);
        addTearDown(document.dispose);
        final captured = await document.newDocument();

        transport.autoComplete = false;
        final refresh = document.refreshInfo();
        await waitFor(() => transport.commands.contains('info'));
        final edit = document.executeCommandAtSelection(command, captured);
        final rejected = change == 'unchanged'
            ? null
            : expectLater(
                edit,
                throwsA(
                  isA<NativeCallException>().having(
                    (error) => error.code,
                    'code',
                    'staleSelection',
                  ),
                ),
              );
        if (change == 'selection') transport.offset = 1;
        if (change == 'composition') transport.compositionId = 1;
        transport.autoComplete = true;
        transport.completions.add({
          'ok': true,
          'requestId': transport.serial,
          'kind': 'info',
          'info': transport.info,
        });
        expect((await refresh).revision, captured.revision);

        if (rejected != null) {
          await rejected;
          expect(transport.commands, isNot(contains('executeCommand')));
        } else {
          await edit;
          expect(transport.commands, contains('executeCommand'));
          expect(document.info!.revision, captured.revision + 1);
        }
      }
    },
  );

  test(
    'viewport cancellation retains FIFO until actual cancelled completion',
    () async {
      final transport = FakeTransport()..autoRender = false;
      final document = await NativeDocument.connect(transport);
      addTearDown(document.dispose);
      await document.newDocument();
      final render = document.renderRegion(
        page: 0,
        x: 0,
        y: 0,
        width: 4,
        height: 4,
        scale: 1,
      );
      await waitFor(() => transport.commands.contains('renderTiledRegion'));
      final renderId = transport.serial;
      document.beginView();
      final info = document.refreshInfo();
      await waitFor(() => transport.commands.contains('cancel'));
      expect(transport.commands.where((value) => value == 'info'), isEmpty);
      transport.completions.add({
        'ok': true,
        'kind': 'cancelled',
        'requestId': renderId,
      });
      expect(await render, isNull);
      await info;
      expect(transport.commands, [
        'new',
        'renderTiledRegion',
        'cancel',
        'info',
      ]);
    },
  );

  test(
    'editing picture placement or caption cancels the displayed raster',
    () async {
      final transport = FakeTransport()..autoRender = false;
      final document = await NativeDocument.connect(transport);
      addTearDown(document.dispose);
      await document.newDocument();
      final render = document.renderRegion(
        page: 0,
        x: 0,
        y: 0,
        width: 4,
        height: 4,
        scale: 1,
      );
      await waitFor(() => transport.commands.contains('renderTiledRegion'));
      final renderId = transport.serial;
      final edit = document.request('executeCommand', {
        'command': {
          'command': 'updatePictureObject',
          'picture': {'section': 0, 'paragraph': 0, 'control': 0},
          'captionText': '새 캡션',
        },
      });
      await waitFor(() => transport.commands.contains('cancel'));
      expect(transport.commands, isNot(contains('executeCommand')));
      transport.completions.add({
        'ok': true,
        'kind': 'cancelled',
        'requestId': renderId,
      });
      expect(await render, isNull);
      await waitFor(() => transport.commands.contains('executeCommand'));
      transport.revision++;
      transport.completions.add({
        'ok': true,
        'kind': 'command',
        'requestId': transport.serial,
        'outcome': {'revision': transport.revision},
      });
      await edit;
      expect(document.info!.revision, transport.revision);
    },
  );

  test(
    'editor input discards queued and admitted speculative rasters',
    () async {
      final admission = Completer<void>();
      final transport = _InputTransport()..nextRasterAdmission = admission;
      final document = await NativeDocument.connect(transport);
      addTearDown(document.dispose);
      await document.newDocument();
      final generation = document.viewGeneration;
      Future<NativeRasterFrame?> raster({required bool interruptible}) =>
          document.renderRegion(
            page: 0,
            x: 0,
            y: 0,
            width: 4,
            height: 4,
            scale: 1,
            interruptible: interruptible,
          );

      final pending = raster(interruptible: true);
      await waitFor(() => transport.nextRasterAdmission == null);
      final queued = raster(interruptible: true);
      final hit = document.request('hitTest');
      expect(await queued, isNull);
      expect(transport.commands, ['new', 'renderTiledRegion']);
      admission.complete();
      expect(await pending, isNull);
      expect((await hit)['kind'], 'hit');
      expect(transport.commands, [
        'new',
        'renderTiledRegion',
        'cancel',
        'hitTest',
      ]);
      expect(transport.copied, isEmpty);
      expect(transport.released, [42]);
      expect(document.viewGeneration, generation);

      final visible = raster(interruptible: false);
      final nextHit = document.request('hitTest');
      expect(await visible, isNotNull);
      await nextHit;
      expect(
        transport.commands.where((command) => command == 'cancel'),
        hasLength(1),
      );
      expect(transport.copied, [42]);
      expect(transport.released, [42, 42]);
    },
  );

  test(
    'input arriving during a raster copy discards that frame once',
    () async {
      final copying = Completer<Uint8List>();
      final transport = _InputTransport()..copyGate = copying;
      final document = await NativeDocument.connect(transport);
      addTearDown(document.dispose);
      await document.newDocument();
      final raster = document.renderRegion(
        page: 0,
        x: 0,
        y: 0,
        width: 4,
        height: 4,
        scale: 1,
        interruptible: true,
      );
      await waitFor(() => transport.copied.isNotEmpty);
      final hit = document.request('hitTest');
      copying.complete(Uint8List(64));
      expect(await raster, isNull);
      expect((await hit)['kind'], 'hit');
      expect(transport.commands, ['new', 'renderTiledRegion', 'hitTest']);
      expect(transport.copied, [42]);
      expect(transport.released, [42]);
    },
  );

  for (final stale in ['view', 'font', 'revision']) {
    test('stale $stale frames are released without a pixel copy', () async {
      final transport = FakeTransport()..autoRender = false;
      final document = await NativeDocument.connect(transport);
      addTearDown(document.dispose);
      await document.newDocument();
      final render = document.renderRegion(
        page: 0,
        x: 0,
        y: 0,
        width: 4,
        height: 4,
        scale: 1,
      );
      await waitFor(() => transport.commands.contains('renderTiledRegion'));
      if (stale == 'view') document.beginView();
      transport.completions.add(
        transport.frame(
          font: stale == 'font' ? 1 : 0,
          rev: stale == 'revision' ? 1 : 0,
        ),
      );
      expect(await render, isNull);
      expect(transport.copied, isEmpty);
      expect(transport.released, [42]);
    });
  }

  test('view changes during copy reject the late owned frame', () async {
    final transport = FakeTransport()..copyGate = Completer<Uint8List>();
    final document = await NativeDocument.connect(transport);
    addTearDown(document.dispose);
    await document.newDocument();
    final render = document.renderRegion(
      page: 0,
      x: 0,
      y: 0,
      width: 4,
      height: 4,
      scale: 1,
    );
    await waitFor(() => transport.copied.isNotEmpty);
    document.beginView();
    transport.copyGate!.complete(Uint8List(64));
    expect(await render, isNull);
    expect(transport.released, [42]);
  });

  test(
    'queued open snapshots caller bytes and runs after the previous render',
    () async {
      final transport = FakeTransport()..autoRender = false;
      final document = await NativeDocument.connect(transport);
      addTearDown(document.dispose);
      await document.newDocument();
      final oldId = document.info!.documentId;
      final render = document.renderRegion(
        page: 0,
        x: 0,
        y: 0,
        width: 4,
        height: 4,
        scale: 1,
      );
      await waitFor(() => transport.commands.contains('renderTiledRegion'));
      final request = transport.serial;
      final source = Uint8List.fromList([1, 2, 3]);
      final open = document.openBytes(source);
      source.fillRange(0, source.length, 9);
      expect(transport.opened, isEmpty);
      transport.completions.add({
        'ok': true,
        'kind': 'skipped',
        'requestId': request,
      });
      expect(await render, isNull);
      expect((await open).documentId, isNot(oldId));
      expect(transport.opened.single, [1, 2, 3]);
    },
  );

  test(
    'invalid frame metadata releases the native buffer before allocation',
    () async {
      final transport = FakeTransport()..autoRender = false;
      final document = await NativeDocument.connect(transport);
      addTearDown(document.dispose);
      await document.newDocument();
      final render = document.renderRegion(
        page: 0,
        x: 0,
        y: 0,
        width: 4,
        height: 4,
        scale: 1,
      );
      await waitFor(() => transport.commands.contains('renderTiledRegion'));
      transport.completions.add({
        ...transport.frame(),
        'byteLength': maxReferenceBytes + 1,
      });
      await expectLater(render, throwsA(isA<NativeCallException>()));
      expect(transport.copied, isEmpty);
      expect(transport.released, [42]);
    },
  );

  test(
    'dispose rejects requests immediately but waits for owner cleanup',
    () async {
      final transport = FakeTransport()
        ..autoRender = false
        ..closeGate = Completer<void>();
      final document = await NativeDocument.connect(transport);
      await document.newDocument();
      final render = document.renderRegion(
        page: 0,
        x: 0,
        y: 0,
        width: 4,
        height: 4,
        scale: 1,
      );
      final rejected = expectLater(
        render,
        throwsA(isA<NativeDisposedException>()),
      );
      await waitFor(() => transport.commands.contains('renderTiledRegion'));
      final close = document.dispose();
      expect(document.isDisposed, isTrue);
      expect(
        () => document.refreshInfo(),
        throwsA(isA<NativeDisposedException>()),
      );
      await rejected;
      var finished = false;
      unawaited(
        close.then((_) {
          finished = true;
        }),
      );
      await Future<void>.delayed(Duration.zero);
      expect(finished, isFalse);
      transport.closeGate!.complete();
      await close;
      expect(transport.closes, 1);
      await document.dispose();
      expect(transport.closes, 1);
    },
  );

  test(
    'completed or queued requests cannot grow past the bounded FIFO',
    () async {
      final transport = FakeTransport()..autoComplete = false;
      final document = await NativeDocument.connect(transport);
      final futures = <Future<Object?>>[];
      futures.add(
        document.newDocument().then<Object?>(
          (value) => value,
          onError: (Object error) => error,
        ),
      );
      for (var index = 0; index < 63; index++) {
        futures.add(
          document.refreshInfo().then<Object?>(
            (value) => value,
            onError: (Object error) => error,
          ),
        );
      }
      expect(() => document.refreshInfo(), throwsA(isA<NativeCallException>()));
      await document.dispose();
      expect(
        (await Future.wait(futures))
            .whereType<NativeDisposedException>()
            .length,
        64,
      );
    },
  );
}
