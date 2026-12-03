import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_mobile/mobile_object_layout.dart';
import 'package:rhwp_mobile/mobile_object_properties.dart';
import 'package:rhwp_native_reference/rhwp_native.dart';

const _original = <String, Object?>{
  'treatAsChar': false,
  'allowOverlap': false,
  'horzRelTo': 'Para',
  'vertRelTo': 'Paper',
  'horzAlign': 'Center',
  'vertAlign': 'Top',
  'horzOffset': -7,
  'vertOffset': 200000,
  'textWrap': 'Square',
};

class _Transport extends Fake implements NativeWorkerTransport {
  _Transport(this.canEditLayout);
  final bool canEditLayout;

  @override
  Map<String, Object?> get capabilities => {
    'pictureObjectProperties': true,
    'picturePlacement': canEditLayout,
    'maxPictureObjectSize': 200000,
  };
}

class _Document extends Fake implements NativeDocument {
  _Document(bool supportsLayout) : transport = _Transport(supportsLayout);

  @override
  final NativeWorkerTransport transport;
  static const _info = NativeDocumentInfo(
    1,
    7,
    3,
    1,
    details: {'editing': true},
  );
  static const address = {'section': 0, 'paragraph': 2, 'control': 4};
  Map<String, Object?>? command;

  @override
  Future<NativeDocumentInfo> refreshInfo() async => _info;

  @override
  Future<Map<String, Object?>> request(
    String operation, [
    Map<String, Object?> fields = const {},
    NativeDocumentInfo? expected,
  ]) async {
    expect(expected, same(_info));
    if (operation == 'executeCommand') {
      command = Map<String, Object?>.from(fields['command'] as Map);
      return {};
    }
    expect(operation, 'pictureObjectAt');
    return {
      'kind': 'pictureObject',
      'target': _info.target,
      'fontGeneration': 3,
      'page': 0,
      'picture': {
        'address': address,
        'canResize': true,
        'properties': {
          'width': 1200,
          'height': 1400,
          'originalWidth': 1200,
          'originalHeight': 1400,
          'locked': false,
          'placement': _original,
          'caption': {'exists': true, 'text': '원본'},
        },
      },
    };
  }
}

void main() {
  for (final supported in [true, false]) {
    testWidgets(
      'picture properties negotiate Native placement support: $supported',
      (tester) async {
        final document = _Document(supported);
        await tester.pumpWidget(
          MaterialApp(
            home: Builder(
              builder: (context) {
                return TextButton(
                  onPressed: () async {
                    await editMobilePicture(
                      context,
                      document,
                      const MobilePicturePoint(0, 20, 20),
                    );
                  },
                  child: const Text('열기'),
                );
              },
            ),
          ),
        );
        await tester.tap(find.text('열기'));
        await tester.pumpAndSettle();
        final menu = find.text('배치와 캡션');
        if (!supported) {
          expect(menu, findsNothing);
          expect(document.command, isNull);
          return;
        }
        await tester.ensureVisible(menu);
        await tester.tap(menu);
        await tester.pumpAndSettle();
        final caption = find.widgetWithText(TextFormField, '캡션 텍스트');
        await tester.ensureVisible(caption);
        await tester.enterText(caption, '수정');
        await tester.tap(find.text('적용'));
        await tester.pumpAndSettle();
        expect(document.command, {
          'command': 'updatePictureObject',
          'picture': _Document.address,
          'captionText': '수정',
        });
      },
    );
  }

  testWidgets(
    'new caption keeps the stored offsets and other picture settings',
    (tester) async {
      Map<String, Object?>? result;
      await tester.pumpWidget(
        MaterialApp(
          home: Builder(
            builder: (context) {
              return TextButton(
                onPressed: () async {
                  result = await editMobileObjectLayout(
                    context,
                    title: '그림 배치와 캡션',
                    placement: _original,
                    caption: '',
                    offsetLimit: 200000,
                  );
                },
                child: const Text('열기'),
              );
            },
          ),
        ),
      );
      await tester.tap(find.text('열기'));
      await tester.pumpAndSettle();
      final caption = find.widgetWithText(TextFormField, '캡션 텍스트');
      await tester.ensureVisible(caption);
      await tester.enterText(caption, '시료 사진');
      await tester.tap(find.text('적용'));
      await tester.pumpAndSettle();
      expect(result, {'captionText': '시료 사진'});
    },
  );

  testWidgets('changing shape overlap preserves a large imported offset', (
    tester,
  ) async {
    Map<String, Object?>? result;
    final stored = {..._original, 'horzOffset': 250000};
    await tester.pumpWidget(
      MaterialApp(
        home: Builder(
          builder: (context) {
            return TextButton(
              onPressed: () async {
                result = await editMobileObjectLayout(
                  context,
                  title: '도형 배치',
                  placement: stored,
                  offsetLimit: 200000,
                  preserveImportedOffsets: true,
                );
              },
              child: const Text('열기'),
            );
          },
        ),
      ),
    );
    await tester.tap(find.text('열기'));
    await tester.pumpAndSettle();
    final overlap = find.text('다른 개체와 겹치기 허용');
    await tester.ensureVisible(overlap);
    await tester.tap(overlap);
    await tester.pumpAndSettle();
    await tester.tap(find.text('적용'));
    await tester.pumpAndSettle();
    expect(result, {
      'placement': {...stored, 'allowOverlap': true},
    });
  });

  testWidgets('toggling inline does not parse hidden unfinished offsets', (
    tester,
  ) async {
    Map<String, Object?>? result;
    await tester.pumpWidget(
      MaterialApp(
        home: Builder(
          builder: (context) {
            return TextButton(
              onPressed: () async {
                result = await editMobileObjectLayout(
                  context,
                  title: '그림 배치와 캡션',
                  placement: _original,
                  caption: null,
                  offsetLimit: 200000,
                );
              },
              child: const Text('열기'),
            );
          },
        ),
      ),
    );
    await tester.tap(find.text('열기'));
    await tester.pumpAndSettle();
    final offset = find.widgetWithText(TextFormField, '가로 위치 (mm)');
    await tester.ensureVisible(offset);
    await tester.enterText(offset, '-');
    await tester.ensureVisible(find.text('글자처럼 취급'));
    await tester.tap(find.text('글자처럼 취급'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('적용'));
    await tester.pumpAndSettle();
    expect(result, {
      'placement': {..._original, 'treatAsChar': true},
    });
  });
}
