import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:rhwp_native_reference/rhwp_native.dart';

import 'mobile_character_slots.dart';
import 'mobile_equation_dialog.dart';
import 'mobile_equation_preview.dart';
import 'mobile_insert_palette.dart';
import 'mobile_page_setup.dart';

Future<Map<String, String>?> requestDocumentFields(
  BuildContext context,
  String title,
  List<({String key, String label, String initial, bool numeric})> fields,
) {
  final values = {for (final field in fields) field.key: field.initial};
  return showDialog<Map<String, String>>(
    context: context,
    builder: (context) => AlertDialog(
      title: Text(title),
      content: SingleChildScrollView(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            for (final field in fields)
              TextFormField(
                initialValue: field.initial,
                keyboardType: field.numeric
                    ? const TextInputType.numberWithOptions(decimal: true)
                    : TextInputType.text,
                decoration: InputDecoration(labelText: field.label),
                onChanged: (value) => values[field.key] = value,
              ),
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(context),
          child: const Text('취소'),
        ),
        FilledButton(
          onPressed: () => Navigator.pop(context, values),
          child: const Text('적용'),
        ),
      ],
    ),
  );
}

Future<T?> _choose<T>(
  BuildContext context,
  String title,
  Map<T, String> options,
) => showDialog<T>(
  context: context,
  builder: (context) => SimpleDialog(
    title: Text(title),
    children: [
      for (final option in options.entries)
        SimpleDialogOption(
          onPressed: () => Navigator.pop(context, option.key),
          child: Text(option.value),
        ),
    ],
  ),
);

Future<void> _command(
  NativeDocument document,
  NativeDocumentInfo checkpoint,
  String command, [
  Map<String, Object?> fields = const {},
]) async {
  await document.request('executeCommand', {
    'command': {'command': command, ...fields},
  }, checkpoint);
}

void _expect(
  Map<String, Object?> reply,
  String kind,
  NativeDocumentInfo checkpoint,
) {
  final target = reply['target'];
  if (reply['kind'] != kind ||
      target is! Map ||
      target['documentId'] != checkpoint.documentId ||
      target['revision'] != checkpoint.revision) {
    throw const FormatException('Native 응답의 문서 위치가 일치하지 않습니다.');
  }
}

const _decorations = {
  'italic': '기울임',
  'underline': '밑줄',
  'strikethrough': '취소선',
};

Future<void> formatMobileSelection(
  BuildContext context,
  NativeDocument document, {
  String? requestedOption,
  List<String> recentFonts = const [],
  Future<void> Function(String font)? onFontApplied,
}) async {
  final checkpoint = await document.refreshInfo();
  final selection = checkpoint.selection;
  if (selection == null) throw const FormatException('본문이나 표 셀에 커서를 놓아 주세요.');
  final caps = document.transport.capabilities;
  final selected = await document.request('selectionFormatting', {
    'fontGeneration': checkpoint.fontGeneration,
    'selection': selection,
  }, checkpoint);
  _expect(selected, 'selectionFormatting', checkpoint);
  final formatting = selected['formatting'];
  if (formatting is! Map ||
      selected['fontGeneration'] != checkpoint.fontGeneration) {
    throw const FormatException('현재 서식을 확인할 수 없습니다.');
  }
  if (!context.mounted) return;
  final option =
      requestedOption ??
      await _choose(context, '서식', {
        'bold': '굵게',
        'fontSize': '글자 크기',
        if (mobileCharacterSlotsSupported(caps)) 'characterSlots': '언어별 글자 모양',
        'alignment': '문단 정렬',
        if (caps['characterDecorationFormatting'] == true) ..._decorations,
        if (caps['characterFontColorFormatting'] == true) ...{
          'fontName': '글꼴',
          'textColor': '글자색',
        },
        if (caps['characterHighlightFormatting'] == true) 'shadeColor': '형광펜',
      });
  if (option == null || !context.mounted) return;
  if (option == 'characterSlots') {
    final patch = await editMobileCharacterSlots(context, formatting, caps);
    if (patch == null || patch.isEmpty || !context.mounted) return;
    final current = document.info;
    if (current == null || current.documentId != checkpoint.documentId ||
        current.revision != checkpoint.revision ||
        current.fontGeneration != checkpoint.fontGeneration ||
        jsonEncode(current.selection) != jsonEncode(selection)) {
      throw const FormatException('글자 모양을 편집하는 동안 문서의 선택이 바뀌었습니다.');
    }
    await _command(document, checkpoint, 'formatCharacters', patch);
    final fonts = patch['fontSlotNames'];
    if (fonts is List) {
      for (final name in fonts.whereType<String>().toSet()) {
        await onFontApplied?.call(name);
      }
    }
    return;
  }
  if (option == 'alignment') {
    final alignment = await _choose(context, '문단 정렬', const {
      'left': '왼쪽',
      'center': '가운데',
      'right': '오른쪽',
      'justify': '양쪽',
      'distribute': '배분',
      'split': '나눔',
    });
    if (alignment != null) {
      await _command(document, checkpoint, 'setParagraphAlignment', {
        'alignment': alignment,
      });
    }
    return;
  }
  final value = formatting[option];
  final current = value is Map && value['kind'] == 'uniform'
      ? value['value']
      : null;
  if (option == 'bold' || _decorations.containsKey(option)) {
    await _command(document, checkpoint, 'formatCharacters', {
      option: current != true,
    });
    return;
  }
  Object? parsed;
  if (option == 'fontName' && caps['systemFontFamilies'] == true) {
    final reply = await document.request(
      'systemFontFamilies',
      const {},
      checkpoint,
    );
    _expect(reply, 'systemFontFamilies', checkpoint);
    final names = reply['families'];
    if (names is List && names.isNotEmpty && context.mounted) {
      final installed = names.whereType<String>().toSet();
      parsed = await _choose(context, '글꼴', {
        for (final name in recentFonts.where(installed.contains)) name: name,
        for (final name in installed) name: name,
      });
      if (parsed == null) return;
    }
  }
  if (parsed == null) {
    if (!context.mounted) return;
    final numeric = option == 'fontSize';
    final label = switch (option) {
      'fontSize' => '글자 크기 (pt)',
      'fontName' => '글꼴 이름',
      'textColor' => '글자색 (#RRGGBB)',
      _ => '형광펜 (#RRGGBB)',
    };
    final result = await requestDocumentFields(context, label, [
      (
        key: 'value',
        label: label,
        initial: numeric
            ? (current is num ? '${current / 100}' : '10')
            : current is String
            ? current
            : '',
        numeric: numeric,
      ),
    ]);
    if (result == null) return;
    final input = result['value']!.trim();
    if (numeric) {
      final points = double.tryParse(input);
      if (points == null || !points.isFinite || points <= 0 || points > 1000) {
        throw const FormatException('올바른 글자 크기를 입력해 주세요.');
      }
      parsed = (points * 100).round();
    } else {
      if (option != 'fontName' &&
          !RegExp(r'^#[0-9A-Fa-f]{6}$').hasMatch(input)) {
        throw const FormatException('색은 #RRGGBB로 입력해 주세요.');
      }
      if (input.isEmpty) throw const FormatException('글꼴 이름을 입력해 주세요.');
      parsed = input;
    }
  }
  await _command(document, checkpoint, 'formatCharacters', {option: parsed});
  if (option == 'fontName' && parsed is String) {
    await onFontApplied?.call(parsed);
  }
}

Future<void> applyMobileParagraphStyle(
  BuildContext context,
  NativeDocument document,
) async {
  final checkpoint = await document.refreshInfo();
  final selection = checkpoint.selection;
  if (selection == null) throw const FormatException('양식을 적용할 문단에 커서를 놓아 주세요.');
  final reply = await document.request('paragraphStyles', {
    'selection': selection,
  }, checkpoint);
  _expect(reply, 'paragraphStyles', checkpoint);
  final raw = reply['styles'];
  if (raw is! List || raw.isEmpty) throw const FormatException('문단 양식이 없습니다.');
  final choices = <int, String>{};
  for (final style in raw.whereType<Map>()) {
    final id = style['id'], name = style['name'];
    if (id is int && name is String) {
      choices[id] = name.isEmpty ? '양식 $id' : name;
    }
  }
  if (choices.isEmpty || !context.mounted) return;
  final style = await _choose(context, '문단 양식', choices);
  if (style != null) {
    await _command(document, checkpoint, 'applyParagraphStyle', {
      'styleId': style,
    });
  }
}

int _millimeters(String text) {
  final value = double.tryParse(text);
  if (value == null || !value.isFinite || value < 0 || value > 10000) {
    throw const FormatException('올바른 밀리미터 값을 입력해 주세요.');
  }
  return (value * 7200 / 25.4).round();
}

Future<void> setMobilePageSetup(
  BuildContext context,
  NativeDocument document,
  int page,
) async {
  final checkpoint = await document.refreshInfo();
  final reply = await document.request('pageSetup', {'page': page}, checkpoint);
  _expect(reply, 'pageSetup', checkpoint);
  final setup = reply['pageSetup'];
  final settings = setup is Map ? setup['settings'] : null;
  final section = setup is Map ? setup['section'] : null;
  if (settings is! Map || section is! int) {
    throw const FormatException('쪽 설정이 올바르지 않습니다.');
  }
  if (!context.mounted) return;
  final start = (setup as Map)['startPosition'];
  final next = await requestMobilePageSettings(
    context,
    original: Map<String, Object?>.from(settings),
    page: page,
    section: section,
    editable: checkpoint.editing || start is Map,
  );
  if (next == null || !context.mounted) return;
  if (!checkpoint.editing) {
    if (start is! Map) throw const FormatException('현재 구역에 편집 가능한 본문이 없습니다.');
    await document.request('beginEdit', {
      'selection': {'anchor': start, 'focus': start},
    }, checkpoint);
  }
  await _command(document, checkpoint, 'setPageSetup', {
    'section': section,
    'settings': next,
  });
}

Future<void> setMobilePageColumns(
  BuildContext context,
  NativeDocument document,
  int page,
) async {
  if (document.transport.capabilities['pageLayoutCommands'] != true) return;
  final checkpoint = await document.refreshInfo();
  final reply = await document.request('pageSetup', {'page': page}, checkpoint);
  _expect(reply, 'pageSetup', checkpoint);
  final setup = reply['pageSetup'];
  final columns = setup is Map ? setup['columns'] : null;
  final section = setup is Map ? setup['section'] : null;
  if (columns is! Map || section is! int) {
    throw const FormatException('현재 구역의 다단 설정을 읽을 수 없습니다.');
  }
  if (!context.mounted) return;
  final start = (setup as Map)['startPosition'];
  final next = await requestMobilePageColumns(
    context,
    original: Map<String, Object?>.from(columns),
    section: section,
    editable: checkpoint.editing || start is Map,
  );
  if (next == null || !context.mounted) return;
  if (!checkpoint.editing) {
    if (start is! Map) throw const FormatException('현재 구역에 편집 가능한 본문이 없습니다.');
    await document.request('beginEdit', {
      'selection': {'anchor': start, 'focus': start},
    }, checkpoint);
  }
  await _command(document, checkpoint, 'setPageColumns', {
    'section': section,
    'columns': next,
  });
}

Future<void> insertMobileLayoutBreak(
  NativeDocument document, {
  required bool column,
}) async {
  if (document.transport.capabilities['pageLayoutCommands'] != true) return;
  final checkpoint = await document.refreshInfo();
  final selection = checkpoint.selection;
  final focus = selection?['focus'];
  if (!checkpoint.editing ||
      focus is! Map ||
      (focus['cellPath'] as List?)?.isNotEmpty == true ||
      jsonEncode(focus) != jsonEncode(selection?['anchor'])) {
    throw const FormatException('쪽이나 단을 나눌 본문 위치에 커서를 놓아 주세요.');
  }
  await document.executeCommandAtSelection({
    'command': 'insertLayoutBreak',
    'column': column,
  }, checkpoint);
}

Future<void> insertMobileObject(
  BuildContext context,
  NativeDocument document,
  String kind, {
  Future<NativeWorkerTransport> Function()? connectPreview,
}) async {
  final checkpoint = await document.refreshInfo();
  if (!context.mounted) return;
  final caps = document.transport.capabilities;
  switch (kind) {
    case 'table':
      final size = await requestDocumentFields(context, '표 삽입', const [
        (key: 'rows', label: '행 수', initial: '2', numeric: true),
        (key: 'columns', label: '열 수', initial: '2', numeric: true),
      ]);
      if (size == null) return;
      final rows = int.tryParse(size['rows']!),
          columns = int.tryParse(size['columns']!);
      if (rows == null ||
          columns == null ||
          rows < 1 ||
          columns < 1 ||
          rows > (caps['maxCreateTableRows'] as int? ?? 0) ||
          columns > (caps['maxCreateTableColumns'] as int? ?? 0) ||
          rows * columns > (caps['maxCreateTableCells'] as int? ?? 0)) {
        throw const FormatException('지원 범위 안의 행과 열 수를 입력해 주세요.');
      }
      await _command(document, checkpoint, 'createTable', {
        'rows': rows,
        'columns': columns,
      });
    case 'symbol':
      final selection = checkpoint.selection;
      if (selection == null) {
        throw const FormatException('본문이나 표 셀에 커서를 놓아 주세요.');
      }
      final symbol = await chooseInsertSymbol(context);
      if (symbol == null) return;
      await document.request('replaceRange', {
        'selection': selection,
        'text': symbol,
      }, checkpoint);
    case 'equation':
      final equation = await requestMobileEquation(
        context,
        caps,
        preview: connectPreview != null && caps['nativeSkia'] == true
            ? (input) => renderMobileEquationPreview(connectPreview, {
                'script': input.script,
                'fontSize': input.fontSize,
                if (input.color != null) 'color': input.color,
              })
            : null,
      );
      if (equation == null) return;
      await _command(document, checkpoint, 'insertEquation', {
        'script': equation.script,
        'fontSize': equation.fontSize,
        if (equation.color != null) 'color': equation.color,
      });
    case 'shape':
      final shape = await _choose(context, '도형 삽입', const {
        'rectangle': '사각형',
        'ellipse': '타원',
        'line': '선',
      });
      if (shape == null || !context.mounted) return;
      final size = await requestDocumentFields(context, '도형 크기', const [
        (key: 'width', label: '폭 (mm)', initial: '30', numeric: true),
        (key: 'height', label: '높이 (mm)', initial: '20', numeric: true),
      ]);
      if (size == null) return;
      final width = _millimeters(size['width']!),
          height = _millimeters(size['height']!);
      final min = caps['minShapeSize'] as int? ?? 1,
          max = caps['maxShapeSize'] as int? ?? 0;
      if (width < min || height < min || width > max || height > max) {
        throw const FormatException('지원 범위 안의 도형 크기를 입력해 주세요.');
      }
      await _command(document, checkpoint, 'insertShape', {
        'shape': shape,
        'width': width,
        'height': height,
      });
  }
}

Future<void> readMobilePage(
  BuildContext context,
  NativeDocument document,
  int page,
) async {
  final checkpoint = await document.refreshInfo();
  final reply = await document.request('accessibility', {
    'request': {
      'page': page,
      'includeCellLayout': true,
      'maxNodes': 512,
      'maxTextBytes': 512 * 1024,
      'maxDepth': 8,
    },
  }, checkpoint);
  _expect(reply, 'accessibility', checkpoint);
  final snapshot = reply['snapshot'];
  if (snapshot is! Map ||
      snapshot['page'] != page ||
      snapshot['revision'] != checkpoint.revision ||
      snapshot['fontGeneration'] != checkpoint.fontGeneration ||
      snapshot['nodes'] is! List) {
    throw const FormatException('현재 쪽의 읽기 내용을 확인할 수 없습니다.');
  }
  if (!context.mounted) return;
  final nodes = (snapshot['nodes'] as List).whereType<Map>().where((node) {
    final text = node['text'];
    return text is String && text.trim().isNotEmpty;
  }).toList();
  await showDialog<void>(
    context: context,
    builder: (context) => AlertDialog(
      title: Text('${page + 1}쪽 읽기'),
      content: SizedBox(
        width: 480,
        height: MediaQuery.sizeOf(context).height * .5,
        child: ListView.builder(
          itemCount: nodes.isEmpty
              ? 1
              : nodes.length + (snapshot['complete'] == true ? 0 : 1),
          itemBuilder: (context, index) {
            if (nodes.isEmpty) return const Text('읽을 수 있는 텍스트가 없습니다.');
            if (index >= nodes.length) {
              return const Text('이 쪽의 일부 내용을 제공할 수 없습니다.');
            }
            final node = nodes[index];
            final cell = node['cellLayout'];
            final row = cell is Map ? cell['row'] : null;
            final column = cell is Map ? cell['column'] : null;
            return Padding(
              padding: const EdgeInsets.only(bottom: 12),
              child: Text(
                row is int && column is int
                    ? '표 ${row + 1}행 ${column + 1}열\n${node['text']}'
                    : node['text'] as String,
              ),
            );
          },
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(context),
          child: const Text('닫기'),
        ),
      ],
    ),
  );
}
