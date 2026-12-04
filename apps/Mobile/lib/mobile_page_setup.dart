import 'package:flutter/material.dart';

const _margins = {
  'marginLeft': '왼쪽 여백 (mm)',
  'marginRight': '오른쪽 여백 (mm)',
  'marginTop': '위쪽 여백 (mm)',
  'marginBottom': '아래쪽 여백 (mm)',
  'marginHeader': '머리말 여백 (mm)',
  'marginFooter': '꼬리말 여백 (mm)',
  'marginGutter': '제본 여백 (mm)',
};

enum _Paper {
  custom('사용자 지정'),
  a4('A4', 210, 297),
  a5('A5', 148, 210),
  jisB5('B5 (JIS)', 182, 257),
  letter('Letter', 215.9, 279.4),
  legal('Legal', 215.9, 355.6);

  const _Paper(this.label, [this.width, this.height]);
  final String label;
  final double? width, height;
}

String _mm(int units) => (units * 25.4 / 7200).toStringAsFixed(2);

Future<Map<String, Object?>?> requestMobilePageSettings(
  BuildContext context, {
  required Map<String, Object?> original,
  required int page,
  required int section,
  required bool editable,
}) {
  if ([
        'width',
        'height',
        ..._margins.keys,
      ].any((key) => original[key] is! int) ||
      original['landscape'] is! bool ||
      ![0, 1, 2].contains(original['binding'])) {
    throw const FormatException('쪽 설정이 올바르지 않습니다.');
  }
  return showDialog<Map<String, Object?>>(
    context: context,
    builder: (_) => _PageSetupDialog(original, page, section, editable),
  );
}

class _PageSetupDialog extends StatefulWidget {
  const _PageSetupDialog(this.original, this.page, this.section, this.editable);
  final Map<String, Object?> original;
  final int page, section;
  final bool editable;

  @override
  State<_PageSetupDialog> createState() => _PageSetupDialogState();
}

class _PageSetupDialogState extends State<_PageSetupDialog> {
  final _fields = <String, TextEditingController>{};
  late bool _landscape;
  late int _binding;
  late _Paper _preset;

  @override
  void initState() {
    super.initState();
    final settings = widget.original;
    _landscape = settings['landscape'] as bool;
    _binding = settings['binding'] as int;
    final width = _mm(settings['width'] as int);
    final height = _mm(settings['height'] as int);
    _preset = _Paper.values.firstWhere(
      (p) =>
          p.width?.toStringAsFixed(2) == width &&
          p.height?.toStringAsFixed(2) == height,
      orElse: () => _Paper.custom,
    );
    _fields['width'] = TextEditingController(text: _landscape ? height : width);
    _fields['height'] = TextEditingController(
      text: _landscape ? width : height,
    );
    for (final key in _margins.keys) {
      _fields[key] = TextEditingController(text: _mm(settings[key] as int));
    }
  }

  @override
  void dispose() {
    for (final controller in _fields.values) {
      controller.dispose();
    }
    super.dispose();
  }

  void _selectPreset(_Paper value) => setState(() {
    _preset = value;
    if (value == _Paper.custom) return;
    _fields['width']!.text = (_landscape ? value.height! : value.width!)
        .toStringAsFixed(2);
    _fields['height']!.text = (_landscape ? value.width! : value.height!)
        .toStringAsFixed(2);
  });

  void _orient(bool landscape) => setState(() {
    if (_landscape == landscape) return;
    final oldWidth = _fields['width']!.text;
    _fields['width']!.text = _fields['height']!.text;
    _fields['height']!.text = oldWidth;
    _landscape = landscape;
  });

  Map<String, Object?> _readSettings() {
    int read(String field, String stored, {bool dimension = false}) {
      final mm = double.tryParse(
        _fields[field]!.text.trim().replaceAll(',', '.'),
      );
      if (mm == null ||
          !mm.isFinite ||
          mm < (dimension ? 2.54 : 0) ||
          mm > 1016) {
        throw FormatException(
          dimension
              ? '용지의 폭과 높이는 2.54~1016 mm로 입력해 주세요.'
              : '여백에는 용지 크기 안의 0 이상 길이를 입력해 주세요.',
        );
      }
      final previous = widget.original[stored] as int;
      // Preserve HWP units rounded for display, including equivalent typed decimals.
      return mm == double.parse(_mm(previous))
          ? previous
          : (mm * 7200 / 25.4).round();
    }

    final width = read(
      'width',
      _landscape ? 'height' : 'width',
      dimension: true,
    );
    final height = read(
      'height',
      _landscape ? 'width' : 'height',
      dimension: true,
    );
    final margins = {for (final key in _margins.keys) key: read(key, key)};
    if (width < 720 || height < 720 || width > 288000 || height > 288000) {
      throw const FormatException('용지의 폭과 높이는 2.54~1016 mm로 입력해 주세요.');
    }
    if (margins['marginLeft']! +
                margins['marginRight']! +
                margins['marginGutter']! >=
            width ||
        margins['marginTop']! +
                margins['marginBottom']! +
                margins['marginHeader']! +
                margins['marginFooter']! >=
            height) {
      throw const FormatException('여백을 줄여 본문이 들어갈 공간을 남겨 주세요.');
    }
    return {
      'width': _landscape ? height : width,
      'height': _landscape ? width : height,
      'landscape': _landscape,
      'binding': _binding,
      ...margins,
    };
  }

  Widget _menu<T>(
    String label,
    T value,
    Map<T, String> choices,
    ValueChanged<T> change,
  ) => DropdownButtonFormField<T>(
    key: ValueKey(label),
    initialValue: value,
    decoration: InputDecoration(labelText: label),
    isExpanded: true,
    items: [
      for (final entry in choices.entries)
        DropdownMenuItem(value: entry.key, child: Text(entry.value)),
    ],
    onChanged: widget.editable
        ? (v) {
            if (v != null) change(v);
          }
        : null,
  );

  Widget _lengths(Map<String, String> labels) {
    final fields = [
      for (final entry in labels.entries)
        TextField(
          key: ValueKey('page-setup-${entry.key}'),
          controller: _fields[entry.key],
          readOnly: !widget.editable,
          keyboardType: const TextInputType.numberWithOptions(decimal: true),
          decoration: InputDecoration(labelText: entry.value),
          onChanged: (_) => setState(() {
            if (entry.key == 'width' || entry.key == 'height') {
              _preset = _Paper.custom;
            }
          }),
        ),
    ];
    if (MediaQuery.sizeOf(context).width < 480 ||
        MediaQuery.textScalerOf(context).scale(16) > 24) {
      return Column(children: fields);
    }
    return Column(
      children: [
        for (var index = 0; index < fields.length; index += 2)
          Row(
            children: [
              Expanded(child: fields[index]),
              const SizedBox(width: 12),
              Expanded(
                child: index + 1 < fields.length
                    ? fields[index + 1]
                    : const SizedBox(),
              ),
            ],
          ),
      ],
    );
  }

  @override
  Widget build(BuildContext context) {
    Map<String, Object?>? result;
    String? message;
    if (!widget.editable) {
      message = '이 구역에 편집할 본문 위치가 없습니다.';
    } else {
      try {
        final settings = _readSettings();
        if (settings.entries.any((e) => widget.original[e.key] != e.value)) {
          result = settings;
        }
      } on FormatException catch (e) {
        message = e.message;
      }
    }
    return AlertDialog(
      title: const Text('쪽 설정'),
      scrollable: true,
      insetPadding: const EdgeInsets.symmetric(horizontal: 16, vertical: 16),
      content: SizedBox(
        width: 420,
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Text('현재 ${widget.page + 1}쪽 · ${widget.section + 1}구역'),
            _menu('용지 종류', _preset, {
              for (final p in _Paper.values) p: p.label,
            }, _selectPreset),
            _menu('용지 방향', _landscape, const {
              false: '세로',
              true: '가로',
            }, _orient),
            _lengths(const {'width': '폭 (mm)', 'height': '높이 (mm)'}),
            _menu('제본 방식', _binding, const {
              0: '한쪽 편집',
              1: '맞쪽 편집',
              2: '위로 넘기기',
            }, (v) => setState(() => _binding = v)),
            _lengths(_margins),
            if (message != null)
              Semantics(
                liveRegion: true,
                child: Text(
                  message,
                  style: TextStyle(color: Theme.of(context).colorScheme.error),
                ),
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
          onPressed: result == null
              ? null
              : () => Navigator.pop(context, result),
          child: const Text('적용'),
        ),
      ],
    );
  }
}

Future<Map<String, Object?>?> requestMobilePageColumns(
  BuildContext context, {
  required Map<String, Object?> original,
  required int section,
  required bool editable,
}) {
  final oldCount = original['count'];
  final oldKind = original['kind'];
  final oldSameWidth = original['sameWidth'];
  final originalGap = original['gap'];
  if (oldCount is! int ||
      oldCount < 1 ||
      oldCount > 8 ||
      oldKind is! int ||
      oldKind < 0 ||
      oldKind > 2 ||
      oldSameWidth is! bool ||
      originalGap is! int ||
      originalGap < 0 ||
      originalGap > 0x7fff) {
    throw const FormatException('현재 구역의 다단 설정이 올바르지 않습니다.');
  }
  int count = oldCount;
  int kind = oldKind;
  bool sameWidth = oldSameWidth;
  final displayGap = _mm(originalGap);
  var gapText = displayGap;
  return showDialog<Map<String, Object?>>(
    context: context,
    builder: (_) => StatefulBuilder(
      builder: (context, setState) {
        final mm = double.tryParse(gapText.trim().replaceAll(',', '.'));
        final gap = mm == null || !mm.isFinite || mm < 0 || mm > 116
            ? null
            : mm == double.parse(displayGap)
            ? originalGap
            : (mm * 7200 / 25.4).round();
        final gapValid = gap != null && gap <= 0x7fff;
        final changed =
            count != oldCount ||
            kind != oldKind ||
            sameWidth != oldSameWidth ||
            gap != originalGap;
        return AlertDialog(
          title: const Text('다단 설정'),
          scrollable: true,
          content: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              Text('현재 ${section + 1}구역'),
              DropdownButtonFormField<int>(
                key: const ValueKey('단 수'),
                initialValue: count,
                decoration: const InputDecoration(labelText: '단 수'),
                items: [
                  for (var i = 1; i <= 8; i++)
                    DropdownMenuItem(value: i, child: Text('$i단')),
                ],
                onChanged: editable
                    ? (value) => setState(() => count = value ?? count)
                    : null,
              ),
              DropdownButtonFormField<int>(
                key: const ValueKey('단 종류'),
                initialValue: kind,
                decoration: const InputDecoration(labelText: '단 종류'),
                items: const [
                  DropdownMenuItem(value: 0, child: Text('일반 다단')),
                  DropdownMenuItem(value: 1, child: Text('배분 다단')),
                  DropdownMenuItem(value: 2, child: Text('평행 다단')),
                ],
                onChanged: editable
                    ? (value) => setState(() => kind = value ?? kind)
                    : null,
              ),
              TextFormField(
                key: const ValueKey('page-column-gap'),
                initialValue: displayGap,
                enabled: editable,
                keyboardType: const TextInputType.numberWithOptions(
                  decimal: true,
                ),
                decoration: InputDecoration(
                  labelText: '단 간격 (mm)',
                  errorText: gapValid ? null : '간격은 0~115.59 mm로 입력해 주세요.',
                ),
                onChanged: (value) => setState(() => gapText = value),
              ),
              SwitchListTile(
                title: const Text('단 너비 같게'),
                value: sameWidth,
                onChanged: editable
                    ? (value) => setState(() => sameWidth = value)
                    : null,
              ),
            ],
          ),
          actions: [
            TextButton(
              onPressed: () => Navigator.pop(context),
              child: Text(editable ? '취소' : '닫기'),
            ),
            if (editable)
              FilledButton(
                onPressed: gapValid && changed
                    ? () => Navigator.pop(context, <String, Object?>{
                        'count': count,
                        'kind': kind,
                        'sameWidth': sameWidth,
                        'gap': gap,
                      })
                    : null,
                child: const Text('적용'),
              ),
          ],
        );
      },
    ),
  );
}
