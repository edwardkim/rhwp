import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_mobile/mobile_object_properties.dart';
import 'package:rhwp_native_reference/rhwp_native.dart';

const _owner = String.fromEnvironment('RHWP_OWNER_LIBRARY');
const _native = String.fromEnvironment('RHWP_NATIVE_LIBRARY');

Future<void> _waitFor(WidgetTester tester, bool Function() ready) async {
  for (var attempt = 0; attempt < 300 && !ready(); attempt++) {
    await tester.pump(const Duration(milliseconds: 16));
    await tester.runAsync(
      () => Future<void>.delayed(const Duration(milliseconds: 8)),
    );
  }
  expect(ready(), isTrue);
}

Future<Map<String, Object?>> _drawingAt(
  NativeDocument document,
  MobilePicturePoint point, {
  bool includeEquations = true,
}) {
  return document.request('pictureObjectAt', {
    'page': point.page,
    'x': point.x,
    'y': point.y,
    'includeShapes': true,
    if (includeEquations) 'includeEquations': true,
  });
}

Future<MobilePicturePoint> _equationPoint(
  NativeDocument document,
  Map caret,
) async {
  for (final dy in [4, 0, 8, -4, 16, 24, -8, 32, -16, 48]) {
    for (final dx in [4, 8, 16, 24, 32, 48, 64]) {
      final point = MobilePicturePoint(
        0,
        (caret['x'] as num).toDouble() + dx,
        (caret['y'] as num).toDouble() + dy,
      );
      if ((await _drawingAt(document, point))['equation'] is Map) return point;
    }
  }
  throw StateError(
    'Native did not find the equation near the insertion caret.',
  );
}

Future<void> _expectEquation(
  NativeDocument document,
  Map caret,
  String script,
  int fontSize,
) async {
  final point = await _equationPoint(document, caret);
  final hit = await _drawingAt(document, point);
  expect(hit['shape'], isNull);
  expect(hit['picture'], isNull);
  final equation = hit['equation'] as Map;
  final props = equation['properties'] as Map;
  expect(props['script'], script);
  expect(props['fontSize'], fontSize);
}

void main() {
  testWidgets(
    'shared Native drawing lookup edits an equation and reopens HWP and HWPX',
    (tester) async {
      final document = (await tester.runAsync(() async {
        final transport = await NativeOwnerTransport.connect(
          dispatcherLibrary: _owner,
          nativeLibrary: _native,
        );
        return NativeDocument.connect(transport);
      }))!;
      try {
        final setup = (await tester.runAsync(() async {
          final caps = document.transport.capabilities;
          expect(caps['equationObjectProperties'], isTrue);
          expect(caps['shapeObjectProperties'], isTrue);
          expect(caps['editableObjectAt'], isNot(true));
          final info = await document.newDocument();
          final page = await document.request('pageSetup', {'page': 0}, info);
          final start = (page['pageSetup'] as Map)['startPosition'] as Map;
          final selection = {'anchor': start, 'focus': start};
          await document.request('beginEdit', {'selection': selection}, info);
          final caret =
              (await document.request('caretRect', {
                    'position': start,
                  }))['caret']
                  as Map;
          await document.request('executeCommand', {
            'command': {
              'command': 'insertEquation',
              'script': 'x + y',
              'fontSize': 1200,
              'color': 0x563412,
            },
          });
          final original = await document.prepareSave('hwpx');
          await document.cancelSave(original);
          final viewer = await document.openBytes(original.bytes);
          expect(viewer.editing, isFalse);
          final point = await _equationPoint(document, caret);
          await _expectEquation(document, caret, 'x + y', 1200);
          final oldHit = await _drawingAt(
            document,
            point,
            includeEquations: false,
          );
          expect(oldHit.containsKey('equation'), isFalse);
          return (point: point, viewer: viewer, caret: caret);
        }))!;
        Object? failure;
        var done = false;
        await tester.pumpWidget(
          MaterialApp(
            home: Scaffold(
              body: Builder(
                builder: (context) => TextButton(
                  onPressed: () async {
                    try {
                      final handled = await editMobileObjectAt(
                        context,
                        document,
                        setup.point,
                        checkpoint: setup.viewer,
                      );
                      expect(handled, isTrue);
                    } catch (error) {
                      failure = error;
                    } finally {
                      done = true;
                    }
                  },
                  child: const Text('개체 속성'),
                ),
              ),
            ),
          ),
        );
        await tester.tap(find.text('개체 속성'));
        final scriptField = find.widgetWithText(TextField, '한글 수식 스크립트');
        await _waitFor(tester, () => done || scriptField.evaluate().isNotEmpty);
        expect(failure, isNull);
        await tester.pumpAndSettle();
        await tester.enterText(scriptField, 'a over b');
        await tester.enterText(
          find.widgetWithText(TextField, '글자 크기 (pt)'),
          '18',
        );
        await tester.tap(find.text('적용'));
        await _waitFor(tester, () => done);
        expect(failure, isNull);
        await tester.runAsync(() async {
          expect(document.info!.revision, setup.viewer.revision + 1);
          expect(document.info!.isDirty, isTrue);
          await document.request('undo');
          await _expectEquation(document, setup.caret, 'x + y', 1200);
          await document.request('redo');
          for (final format in ['hwp', 'hwpx']) {
            final saved = await document.prepareSave(format);
            await document.cancelSave(saved);
            await document.openBytes(saved.bytes);
            await _expectEquation(document, setup.caret, 'a over b', 1800);
          }
        });
      } finally {
        await tester.pumpWidget(const SizedBox.shrink());
        var disposed = false;
        document.dispose().then<void>((_) => disposed = true);
        await _waitFor(tester, () => disposed);
      }
    },
    variant: TargetPlatformVariant({
      TargetPlatform.android,
      TargetPlatform.iOS,
    }),
    skip:
        _owner.isEmpty ||
        _native.isEmpty ||
        !const bool.fromEnvironment('RHWP_TEST_EQUATION_OBJECTS'),
  );
}
