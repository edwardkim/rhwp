import 'dart:convert';
import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_mobile/mobile_documents.dart';
import 'package:rhwp_mobile/mobile_markup.dart';
import 'package:rhwp_native_reference/rhwp_native.dart';

const _owner = String.fromEnvironment('RHWP_OWNER_LIBRARY');
const _native = String.fromEnvironment('RHWP_NATIVE_LIBRARY');

class _Documents extends MobileDocuments {
  final files = <String, Uint8List>{};

  @override
  Future<bool> exportBytes(
    Uint8List bytes,
    String name,
    String extension, {
    int? printPages,
  }) async {
    expect(name, '원본.$extension');
    files[extension] = bytes;
    return true;
  }
}

Future<void> _waitFor(WidgetTester tester, bool Function() ready) async {
  for (var attempt = 0; attempt < 300 && !ready(); attempt++) {
    await tester.pump(const Duration(milliseconds: 16));
    await tester.runAsync(
      () => Future<void>.delayed(const Duration(milliseconds: 8)),
    );
  }
  expect(ready(), isTrue);
}

void main() {
  testWidgets(
    'exports live HTML and Word bytes without acknowledging a save',
    (tester) async {
      final document = (await tester.runAsync(() async {
        final native = await NativeDocument.connect(
          await NativeOwnerTransport.connect(
            dispatcherLibrary: _owner,
            nativeLibrary: _native,
          ),
        );
        await native.newDocument();
        final caret = {
          'section': 0,
          'paragraph': 0,
          'scalarOffset': 0,
          'cellPath': const [],
        };
        await native.request('beginEdit', {
          'selection': {'anchor': caret, 'focus': caret},
        });
        await native.request('replace', {'text': '한글 내보내기 <&>'});
        return native;
      }))!;
      final documents = _Documents();
      final source = document.info!;
      try {
        var finished = false;
        Object? failure;
        await tester.pumpWidget(
          MaterialApp(
            home: Scaffold(
              body: Builder(
                builder: (context) {
                  return TextButton(
                    child: const Text('형식 고르기'),
                    onPressed: () async {
                      finished = false;
                      failure = null;
                      try {
                        await exportMobileMarkup(
                          context,
                          document,
                          documents,
                          '원본.hwpx',
                        );
                      } catch (error) {
                        failure = error;
                      } finally {
                        finished = true;
                      }
                    },
                  );
                },
              ),
            ),
          ),
        );
        for (final label in [
          'HTML (.html)',
          'Word 문서 (.docx)',
          'Word 호환 HTML (.doc)',
        ]) {
          await tester.tap(find.text('형식 고르기'));
          await _waitFor(
            tester,
            () => find.text(label).evaluate().isNotEmpty || finished,
          );
          expect(failure, isNull);
          await tester.pumpAndSettle();
          await tester.tap(find.text(label));
          await _waitFor(tester, () => finished);
          expect(failure, isNull);
          await tester.pumpAndSettle();
          expect(document.info!.revision, source.revision);
          expect(document.info!.isDirty, isTrue);
        }
        for (final extension in ['html', 'doc']) {
          final markup = utf8.decode(documents.files[extension]!);
          expect(markup, contains('한글 내보내기'));
          expect(markup, contains('&lt;&amp;&gt;'));
        }
        expect(documents.files['docx']!.take(4), [0x50, 0x4b, 3, 4]);

        await tester.tap(find.text('형식 고르기'));
        await _waitFor(
          tester,
          () => find.text('HTML (.html)').evaluate().isNotEmpty,
        );
        await tester.pumpAndSettle();
        await tester.runAsync(() async {
          await document.request('replace', {'text': '바뀐 내용'});
        });
        final previous = documents.files['html'];
        await tester.tap(find.text('HTML (.html)'));
        await _waitFor(tester, () => finished);
        expect(
          failure,
          isA<NativeCallException>().having(
            (error) => error.code,
            'code',
            'staleDocument',
          ),
        );
        expect(documents.files['html'], same(previous));
      } finally {
        await tester.pumpWidget(const SizedBox.shrink());
        await tester.runAsync(document.dispose);
      }
    },
    variant: TargetPlatformVariant({
      TargetPlatform.android,
      TargetPlatform.iOS,
    }),
    skip: _owner.isEmpty || _native.isEmpty,
  );
}
