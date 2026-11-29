import 'dart:async';

import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_native_reference/rhwp_native_flutter.dart';

import 'native_caret_follow_test.dart' show SelectionCaretTransport;

Map<String, Object?> _cell(int paragraph, int offset, {int cell = 0}) => {
  'section': 0,
  'paragraph': 5,
  'scalarOffset': offset,
  'cellPath': [
    {'control': 1, 'cell': 2, 'paragraph': 3},
    {'control': 4, 'cell': cell, 'paragraph': paragraph},
  ],
};

class _Transport extends SelectionCaretTransport {
  _Transport() {
    spansParagraphs = true;
  }

  Map anchor = _cell(0, 2), focus = _cell(1, 5);
  Completer<void>? pauseHit, hitStarted;
  List<Map<String, Object?>> calls(String op) =>
      editorRequests.where((call) => call['op'] == op).toList();

  @override
  Map<String, Object?> get info => {
    ...super.info,
    'selection': {'anchor': anchor, 'focus': focus},
  };

  Map<String, Object?> geometry(Map position) => {
    'page': (position['cellPath'] as List).last['paragraph'],
    'x': (position['scalarOffset'] as int) * 10.0,
    'y': 20.0,
    'height': 15.0,
  };

  @override
  Future<Map<String, Object?>> hostRequest(
    Map<String, Object?> request, {
    Uint8List? data,
  }) async {
    final command = request['command'] as Map?;
    final op = command?['op'];
    if (op == 'setSelection') {
      final range = command!['selection'] as Map;
      anchor = range['anchor'] as Map;
      focus = range['focus'] as Map;
    } else if (op == 'hitTest' && pauseHit != null) {
      hitStarted!.complete();
      await pauseHit!.future;
      pauseHit = null;
    }
    final answer = await super.hostRequest(request, data: data);
    if (op == 'caretRect' || op == 'hitTest') {
      final result = completions.firstWhere(
        (c) => c['requestId'] == answer['requestId'],
      );
      if (op == 'caretRect') {
        result['caret'] = geometry(command!['position'] as Map);
      } else {
        final offset = (command!['x'] as num).toInt();
        final position = _cell(
          command['page'] as int,
          offset,
          cell: command['y'] == 1 ? 1 : 0,
        );
        if (offset == 99) {
          result.addAll({
            'ok': false,
            'code': 'unsupported',
            'error': 'object',
          });
        } else {
          result['hit'] = {'position': position, 'caret': geometry(position)};
        }
      }
    }
    return answer;
  }

  void holdHit() {
    pauseHit = Completer<void>();
    hitStarted = Completer<void>();
  }
}

Future<NativeEditorController> _open(NativeWorkerTransport transport) async {
  final document = await NativeDocument.connect(transport);
  addTearDown(document.dispose);
  await document.newDocument();
  final editor = NativeEditorController(document);
  addTearDown(editor.dispose);
  await editor.initialize();
  return editor;
}

void main() {
  test('two native carets are lazy and touch drags coalesce within the same nested cell', () async {
    final t = _Transport();
    final editor = await _open(t);
    expect(t.calls('caretRect'), hasLength(1));
    final pending = editor.selectionHandleGeometry();
    expect(identical(pending, editor.selectionHandleGeometry()), isTrue);
    final geometry = (await pending)!;
    expect(geometry.anchor, t.geometry(_cell(0, 2)));
    expect(geometry.focus, t.geometry(_cell(1, 5)));
    expect(geometry.anchorIsStart, isTrue);
    expect(t.calls('caretRect'), hasLength(2));

    final drag = editor.beginSelectionHandleDrag(geometry, anchor: true)!;
    t.holdHit();
    final moved = editor.dragSelectionHandle(drag, 0, 3, 0);
    await t.hitStarted!.future;
    for (final x in [4.0, 3.0, 1.0]) {
      expect(
        identical(moved, editor.dragSelectionHandle(drag, 1, x, 0)),
        isTrue,
      );
    }
    t.pauseHit!.complete();
    await moved;
    expect(t.calls('hitTest'), hasLength(2));
    expect(t.anchor, _cell(1, 1));
    expect(t.focus, _cell(1, 5));
    final updated = (await editor.selectionHandleGeometry())!;
    expect(updated.anchor, t.geometry(t.anchor));
    expect(updated.focus, geometry.focus);
    expect(t.calls('caretRect'), hasLength(2));

    for (final point in [(5.0, 0.0), (6.0, 0.0), (3.0, 1.0), (99.0, 0.0)]) {
      await editor.dragSelectionHandle(drag, 1, point.$1, point.$2);
    }
    expect(t.calls('setSelection'), hasLength(2));
    expect(editor.error, isNull);
    editor.endSelectionHandleDrag(drag);
    await editor.dragSelectionHandle(drag, 0, 0, 0);
    expect(t.calls('hitTest'), hasLength(6));
    expect(editor.beginSelectionHandleDrag(geometry, anchor: false), isNull);
  });

  test('a cancellation or replacement range at the same revision wins an in-flight hit', () async {
    final t = _Transport();
    final editor = await _open(t);
    final geometry = (await editor.selectionHandleGeometry())!;
    final first = editor.beginSelectionHandleDrag(geometry, anchor: false)!;
    t.holdHit();
    final update = editor.dragSelectionHandle(first, 1, 6, 0);
    await t.hitStarted!.future;
    editor.endSelectionHandleDrag(first);
    t.pauseHit!.complete();
    await update;
    expect(t.calls('setSelection'), isEmpty);

    final second = editor.beginSelectionHandleDrag(geometry, anchor: false)!;
    t.holdHit();
    final queued = editor.dragSelectionHandle(second, 1, 8, 0);
    await t.hitStarted!.future;
    final replacement = editor.document.request('setSelection', {
      'selection': {'anchor': _cell(1, 7), 'focus': _cell(1, 7)},
    });
    t.pauseHit!.complete();
    await Future.wait<dynamic>([queued, replacement]);
    expect(t.calls('setSelection'), hasLength(1));
    expect(t.anchor, _cell(1, 7));
    expect(t.focus, _cell(1, 7));
    expect(editor.error, isNull);
    await editor.refresh();
    final calls = t.calls('caretRect').length;
    expect(await editor.selectionHandleGeometry(), isNull);
    expect(t.calls('caretRect'), hasLength(calls));
  });

  const owner = String.fromEnvironment('RHWP_OWNER_LIBRARY');
  const library = String.fromEnvironment('RHWP_NATIVE_LIBRARY');
  test(
    'real Native hit testing moves a reversed selection across body paragraphs',
    () async {
      final transport = await NativeOwnerTransport.connect(
        dispatcherLibrary: owner,
        nativeLibrary: library,
      );
      final editor = await _open(transport), doc = editor.document;
      const content = '첫 문단\n둘째 문단';
      await editor.setEditingValue(
        const TextEditingValue(
          text: content,
          selection: TextSelection.collapsed(offset: content.length),
        ),
      );
      Map<String, Object?> p(int paragraph, int offset) => {
        'section': 0,
        'paragraph': paragraph,
        'scalarOffset': offset,
        'cellPath': [],
      };
      await doc.request('setSelection', {
        'selection': {'anchor': p(1, 2), 'focus': p(0, 2)},
      });
      await editor.refresh();
      final handles = (await editor.selectionHandleGeometry())!;
      expect(handles.anchorIsStart, isFalse);
      final drag = editor.beginSelectionHandleDrag(handles, anchor: false)!;
      final target =
          (await doc.request('caretRect', {'position': p(1, 1)}))['caret']
              as Map;
      await editor.dragSelectionHandle(
        drag,
        target['page'] as int,
        (target['x'] as num).toDouble(),
        (target['y'] as num).toDouble() + (target['height'] as num) / 2,
      );
      editor.endSelectionHandleDrag(drag);
      expect(doc.info!.selection, {'anchor': p(1, 2), 'focus': p(1, 1)});
      expect(
        editor.semanticValue!.selection,
        const TextSelection(baseOffset: 2, extentOffset: 1),
      );
    },
    skip: owner.isEmpty || library.isEmpty,
  );
}
