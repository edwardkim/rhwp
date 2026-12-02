import 'dart:async';
import 'dart:io';
import 'dart:typed_data';

import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_native_reference/rhwp_native_flutter.dart';

import 'native_caret_follow_test.dart' show openDocument;
import 'native_document_view_test.dart' show pumpUntil;
import 'native_word_selection_test.dart' show WordSelectionTransport;

const _owner = String.fromEnvironment('RHWP_OWNER_LIBRARY');
const _native = String.fromEnvironment('RHWP_NATIVE_LIBRARY');

class _ContextView {
  _ContextView(this.tester, this.document, {this.height = 470});
  final double height;
  final WidgetTester tester;
  final NativeDocument document;
  final controller = NativePagedViewportController();

  NativeEditorController? editor;
  final contexts = <(int, Offset, Offset)>[];
  final tables = <(int, Map<String, Object?>)>[];

  Future<void> mount() async {
    await tester.pumpWidget(
      MaterialApp(
        theme: ThemeData(platform: TargetPlatform.android),
        home: Center(
          child: SizedBox(
            width: 700,
            height: height,
            child: NativePagedDocumentView(
              touchNavigation: true,
              controller: controller,
              document: document,
              onControllerChanged: (value) => editor = value,
              onPageContextMenu: (page, x, y, global) =>
                  contexts.add((page, Offset(x, y), global)),
              onTableSelectionProperties: (page, position) =>
                  tables.add((page, position)),
            ),
          ),
        ),
      ),
    );
    await pumpUntil(
      tester,
      () => editor != null && pageGeometry.isNotEmpty,
      nativeStartupTimeout: document.transport is NativeOwnerTransport
          ? const Duration(seconds: 10)
          : null,
    );
  }

  Map<int, NativePageViewport> get pageGeometry => tester
      .widget<NativeEditorView>(find.byType(NativeEditorView))
      .pageViewports!;

  Offset global(int page, Offset point) {
    final geometry = pageGeometry[page]!;
    return tester.getTopLeft(find.byType(NativeEditorView)) +
        geometry.origin +
        point * geometry.zoom;
  }

  Future<T> complete<T>(Future<T> future) async {
    var finished = false;
    final tracked = future.whenComplete(() => finished = true);
    await pumpUntil(tester, () => finished);
    return tracked;
  }

  Future<void> close() async {
    await tester.pumpWidget(const SizedBox.shrink());
    await tester.pump();
    await complete(document.dispose());
    controller.dispose();
  }
}

Future<_ContextView> _open(WidgetTester tester, String fixture) async {
  final document = (await tester.runAsync(() async {
    final transport = await NativeOwnerTransport.connect(
      dispatcherLibrary: _owner,
      nativeLibrary: _native,
    );
    final doc = await NativeDocument.connect(transport);
    await doc.openBytes(await File('../../samples/$fixture').readAsBytes());
    return doc;
  }))!;
  return _ContextView(tester, document);
}

class _PictureTransport extends WordSelectionTransport {
  _PictureTransport({this.topmost}) {
    if (topmost != null) capabilities['editableObjectAt'] = true;
    capabilities['pictureObjectProperties'] = true;
  }
  final String? topmost;
  var drawingHits = 0;
  var pictureHits = 0;
  bool hasPicture = true;
  Completer<void>? pendingPicture;
  @override
  Future<Map<String, Object?>> hostRequest(
    Map<String, Object?> request, {
    Uint8List? data,
  }) async {
    final command = request['command'] as Map?;
    if (command?['op'] == 'editableObjectAt') {
      drawingHits++;
      final id = ++serial;
      completions.add({
        'ok': true,
        'requestId': id,
        'kind': 'editableObject',
        'page': command!['page'],
        'target': command['target'],
        'fontGeneration': fontGeneration,
        'object': topmost == 'shape' ? {'kind': 'shape'} : null,
        'pictureAddress': topmost == 'picture'
            ? {'section': 0, 'paragraph': 0, 'control': 1}
            : null,
      });
      return {'ok': true, 'requestId': id};
    }
    if (command?['op'] != 'pictureObjectAt') {
      return super.hostRequest(request, data: data);
    }
    pictureHits++;
    await pendingPicture?.future;
    final id = ++serial;
    completions.add({
      'ok': true,
      'requestId': id,
      'kind': 'pictureObject',
      'page': command!['page'],
      'target': command['target'],
      'fontGeneration': fontGeneration,
      'picture': hasPicture ? {'address': {}} : null,
    });
    return {'ok': true, 'requestId': id};
  }
}

void main() {
  testWidgets(
    'secondary click reports the actual page point and leaves text alone',
    (tester) async {
      final transport = _PictureTransport();
      final view = _ContextView(
        tester,
        await openDocument(tester, transport),
        height: 180,
      );
      try {
        await view.mount();
        view.controller.jumpToPage(1);
        await pumpUntil(
          tester,
          () =>
              view.pageGeometry[1]?.origin.dy == 0 ||
              view.pageGeometry[1]?.pageBounds.contains(
                    const Offset(335, 65),
                  ) ==
                  true,
        );
        const point = Offset(84, 42);
        final global = view.global(1, point);
        final selection = view.document.info!.selection;
        await tester.tapAt(
          global,
          kind: PointerDeviceKind.mouse,
          buttons: kSecondaryMouseButton,
        );
        expect(view.contexts, [(1, point, global)]);
        expect(view.document.info!.selection, selection);
        expect(transport.hitTests, 0);
        expect(transport.pictureHits, 0);
        expect(tester.testTextInput.isVisible, isFalse);

        final gutter = view.global(1, const Offset(-3, 10));
        await tester.tapAt(
          gutter,
          kind: PointerDeviceKind.mouse,
          buttons: kSecondaryMouseButton,
        );
        expect(view.contexts, hasLength(1));
      } finally {
        await view.close();
      }
    },
  );

  for (final topmost in [null, 'shape', 'picture']) {
    testWidgets(
      'long press selects the topmost object before snapped text ($topmost)',
      (tester) async {
        final transport = _PictureTransport(topmost: topmost);
        final view = _ContextView(
          tester,
          await openDocument(tester, transport),
          height: 180,
        );
        try {
          await view.mount();
          const point = Offset(84, 42);
          final global = view.global(0, point);
          await tester.tapAt(global);
          await pumpUntil(tester, () => view.editor!.pending == 0);
          expect(transport.pictureHits, 0);
          expect(view.contexts, isEmpty);
          final textHits = transport.hitTests;
          final selection = view.document.info!.selection;
          await tester.longPressAt(global);
          await pumpUntil(tester, () => view.contexts.length == 1);
          expect(view.contexts.single, (0, point, global));
          expect(transport.hitTests, textHits);
          expect(transport.wordSelections, 0);
          expect(transport.drawingHits, topmost == null ? 0 : 1);
          expect(transport.pictureHits, topmost == null ? 1 : 0);
          expect(view.document.info!.selection, selection);
        } finally {
          await view.close();
        }
      },
    );
  }
  for (final hasPicture in [true, false]) {
    testWidgets(
      'moving to another page supersedes a late object check (picture: $hasPicture)',
      (tester) async {
        final transport = _PictureTransport()..hasPicture = hasPicture;
        final view = _ContextView(
          tester,
          await openDocument(tester, transport),
          height: 180,
        );
        try {
          await view.mount();
          final gate = transport.pendingPicture = Completer<void>();
          final finger = await tester.startGesture(
            view.global(0, const Offset(84, 42)),
          );
          await tester.pump(kLongPressTimeout);
          await pumpUntil(tester, () => transport.pictureHits == 1);
          await finger.up();
          view.controller.jumpToPage(1);
          await tester.pump();
          gate.complete();
          await pumpUntil(tester, () => view.editor!.pending == 0);
          expect(view.contexts, isEmpty);
          expect(transport.wordSelections, 0);
        } finally {
          await view.close();
        }
      },
    );
  }

  testWidgets('a body word keeps its text toolbar without table properties', (
    tester,
  ) async {
    final transport = WordSelectionTransport();
    transport.capabilities['tableObjectProperties'] = true;
    final view = _ContextView(
      tester,
      await openDocument(tester, transport),
      height: 180,
    );
    try {
      await view.mount();
      await tester.longPressAt(view.global(0, const Offset(60, 30)));
      await pumpUntil(tester, () => find.text('복사').evaluate().isNotEmpty);
      expect(find.text('표 속성'), findsNothing);
      expect(view.contexts, isEmpty);
      expect(transport.wordSelections, 1);
    } finally {
      await view.close();
    }
  });

  testWidgets(
    'long pressing a real inline picture reports its page-local centre',
    (tester) async {
      final view = await _open(
        tester,
        'issue7190/3011411_tac_picture_second_line.hwpx',
      );
      try {
        await view.mount();
        final reply = await view.complete(
          view.document.request('pictureObject', {
            'page': 0,
            'address': {'section': 0, 'paragraph': 0, 'control': 2},
          }),
        );
        final picture = reply['picture']! as Map;
        final bounds = picture['bounds'] as Map;
        final point = Offset(
          (bounds['x'] as num) + (bounds['width'] as num) / 2,
          (bounds['y'] as num) + (bounds['height'] as num) / 2,
        );
        final global = view.global(0, point);
        final selection = view.document.info!.selection;
        await tester.longPressAt(global);
        await pumpUntil(tester, () => view.contexts.length == 1);
        expect(view.contexts.single.$1, 0);
        expect((view.contexts.single.$2 - point).distance, lessThan(.001));
        expect(view.contexts.single.$3, global);
        expect(view.document.info!.selection, selection);
        expect(tester.testTextInput.isVisible, isFalse);
      } finally {
        await view.close();
      }
    },
    skip: _owner.isEmpty || _native.isEmpty,
  );

  testWidgets('a real table word offers its own properties alongside copy', (
    tester,
  ) async {
    final view = await _open(tester, 'hwpx/basic-table-01.hwpx');
    try {
      await view.mount();
      final position = {
        'section': 0,
        'paragraph': 0,
        'scalarOffset': 0,
        'cellPath': [
          {'cell': 0, 'control': 2, 'paragraph': 0},
        ],
      };
      final reply = await view.complete(
        view.document.request('caretRect', {'position': position}),
      );
      final caret = reply['caret']! as Map;
      final point = Offset(
        (caret['x'] as num).toDouble() + 1,
        (caret['y'] as num) + (caret['height'] as num) / 2,
      );
      await tester.longPressAt(view.global(0, point));
      final properties = find.text('표 속성');
      await pumpUntil(tester, () => properties.evaluate().isNotEmpty);
      expect(find.text('복사'), findsOneWidget);
      final selected = view.document.info!.selection!;
      final focus = selected['focus'] as Map;
      expect((focus['cellPath'] as List).length, 1);
      expect(selected['anchor'], isNot(focus));
      final toolbar = tester.widget<AdaptiveTextSelectionToolbar>(
        find.byType(AdaptiveTextSelectionToolbar),
      );
      final staleAction = toolbar.buttonItems!
          .singleWhere((item) => item.label == '표 속성')
          .onPressed!;
      await tester.tap(properties);
      expect(view.tables.single.$1, 0);
      expect(view.tables.single.$2, focus);
      expect(view.contexts, isEmpty);
      expect(view.document.info!.selection, selected);

      final table =
          (await view.complete(
                view.document.request('tableObject', {
                  'page': 0,
                  'position': focus,
                }),
              ))['table']!
              as Map;
      final bounds = table['bounds'] as Map;
      final margin = Offset((bounds['x']! as num).toDouble() - 4, point.dy);
      await tester.longPressAt(view.global(0, margin));
      await pumpUntil(tester, () => view.editor!.pending == 0);
      await tester.pump();
      expect(properties, findsNothing);
      staleAction();
      expect(view.tables, hasLength(1));
    } finally {
      await view.close();
    }
  }, skip: _owner.isEmpty || _native.isEmpty);
}
