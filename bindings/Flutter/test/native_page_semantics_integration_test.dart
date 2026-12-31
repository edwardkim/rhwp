// 실제 Native 라이브러리로 쪽별 본문이 Semantics까지 도달하는지 검사한다.
// 화면 낭독기의 발화나 OS 접근성 API 등록은 검사하지 않는다.
import 'dart:io';
import 'dart:ui' show CheckedState, SemanticsAction;

import 'package:flutter/material.dart';
import 'package:flutter/semantics.dart' show SemanticsNode;
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_native_reference/rhwp_native_flutter.dart';

import 'native_multipage_integration_test.dart' show pumpUntil;
import 'native_page_semantics_test.dart' show labels, nodes;

const _ownerLibrary = String.fromEnvironment('RHWP_OWNER_LIBRARY');
const _nativeLibrary = String.fromEnvironment('RHWP_NATIVE_LIBRARY');
const _form = '../../samples/issue5599_oracle/3191107_leave_request_form.hwpx';

void main() {
  final skip = _ownerLibrary.isEmpty || _nativeLibrary.isEmpty;

  Future<NativeDocument> connect(WidgetTester tester) async =>
      (await tester.runAsync(
        () async => NativeDocument.connect(
          await NativeOwnerTransport.connect(
            dispatcherLibrary: _ownerLibrary,
            nativeLibrary: _nativeLibrary,
          ),
        ),
      ))!;

  Widget view(
    NativeDocument document,
    NativePagedViewportController controller, {
    bool editable = false,
  }) => MaterialApp(
    home: MediaQuery(
      data: const MediaQueryData(devicePixelRatio: 1),
      child: NativePagedDocumentView(
        document: document,
        controller: controller,
        editable: editable,
      ),
    ),
  );

  for (final editable in [false, true]) {
    testWidgets(
      'the leave request form is readable when editable is $editable',
      (tester) async {
        final document = await connect(tester);
        final bytes = await tester.runAsync(() => File(_form).readAsBytes());
        await tester.runAsync(() => document.openBytes(bytes!));
        final controller = NativePagedViewportController();
        await tester.pumpWidget(view(document, controller, editable: editable));
        await pumpUntil(
          tester,
          () => labels(tester).any((label) => label.contains('제9호')),
        );
        final cells = nodes(
          tester,
        ).where((node) => node.label.replaceAll(RegExp(r'\s'), '') == '생년월일');
        expect(cells, hasLength(2));
        expect(cells.every((node) => node.hint.startsWith('표 ')), isTrue);
        await tester.pumpWidget(const SizedBox());
        await tester.runAsync(document.dispose);
        controller.dispose();
      },
      skip: skip,
    );
  }

  testWidgets('a check box beside no caret position changes and undoes', (
    tester,
  ) async {
    final document = await connect(tester);
    final bytes = await tester.runAsync(
      () => File('../../samples/form-01.hwp').readAsBytes(),
    );
    await tester.runAsync(() => document.openBytes(bytes!));
    final controller = NativePagedViewportController();
    await tester.pumpWidget(view(document, controller, editable: true));
    SemanticsNode? box() => nodes(tester)
        .where(
          (node) =>
              node.label == '선택 상자' &&
              node.flagsCollection.isChecked != CheckedState.none,
        )
        .firstOrNull;
    CheckedState? state() => box()?.flagsCollection.isChecked;
    // A readable check box can arrive before the editor accepts input.
    // Tap as soon as the action is advertised, without an arbitrary delay.
    await pumpUntil(
      tester,
      () => box()?.getSemanticsData().hasAction(SemanticsAction.tap) == true,
    );
    expect(state(), CheckedState.isTrue);
    tester.binding.renderViews.first.owner!.semanticsOwner!.performAction(
      box()!.id,
      SemanticsAction.tap,
    );
    await pumpUntil(tester, () => state() == CheckedState.isFalse);
    await tester.runAsync(() => document.request('undo', {}, document.info));
    await pumpUntil(tester, () => state() == CheckedState.isTrue);
    await tester.pumpWidget(const SizedBox());
    await tester.runAsync(document.dispose);
    controller.dispose();
  }, skip: skip);

  testWidgets(
    'a paragraph over three pages is exposed once and follows an edit',
    (tester) async {
      final document = await connect(tester);
      await tester.runAsync(document.newDocument);
      final source = List.generate(
        600,
        (i) => '가${'$i'.padLeft(4, '0')}나다라 ',
      ).join();
      await tester.runAsync(() async {
        final editor = NativeEditorController(document);
        await editor.initialize();
        // Input is applied in bounded pieces, like repeated pastes.
        for (var at = 0; at < source.length; at += 900) {
          await document.request('replace', {
            'text': source.substring(at, at + 900),
          }, document.info);
        }
        editor.dispose();
      });
      expect(document.info!.pageCount, 3);
      final controller = NativePagedViewportController();
      await tester.pumpWidget(view(document, controller));
      Iterable<String> body() =>
          labels(tester).where((label) => label.contains('나다라'));
      final joined = StringBuffer();
      for (var page = 0; page < 3; page++) {
        await pumpUntil(tester, () => controller.pageCount == 3);
        controller.jumpToPage(page);
        final heading = '3쪽 중 ${page + 1}쪽';
        await pumpUntil(
          tester,
          () => labels(tester).contains(heading) && body().isNotEmpty,
        );
        final all = labels(tester);
        joined.write(all[all.indexOf(heading) + 1]);
      }
      expect(joined.toString(), source);
      controller.jumpToPage(0);
      await pumpUntil(tester, () => labels(tester).contains('3쪽 중 1쪽'));
      await tester.runAsync(
        () => document.request('undo', const {}, document.info),
      );
      final shortened = source.substring(0, source.length - 900);
      await pumpUntil(
        tester,
        () => body().isNotEmpty && shortened.startsWith(body().first),
      );
      await tester.pumpWidget(const SizedBox());
      await tester.runAsync(document.dispose);
      controller.dispose();
    },
    skip: skip,
  );
}
