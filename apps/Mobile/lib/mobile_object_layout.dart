import 'dart:convert';

import 'package:flutter/material.dart';

import 'mobile_object_inspector.dart';

const _choices = <String, Map<String, String>>{
  'horzRelTo': {'Paper': '종이', 'Page': '쪽', 'Column': '단', 'Para': '문단'},
  'vertRelTo': {'Paper': '종이', 'Page': '쪽', 'Para': '문단'},
  'horzAlign': {
    'Left': '왼쪽',
    'Center': '가운데',
    'Right': '오른쪽',
    'Inside': '안쪽',
    'Outside': '바깥쪽',
  },
  'vertAlign': {
    'Top': '위',
    'Center': '가운데',
    'Bottom': '아래',
    'Inside': '안쪽',
    'Outside': '바깥쪽',
  },
  'textWrap': {
    'Square': '어울림',
    'Tight': '외곽선에 맞춤',
    'Through': '통과',
    'TopAndBottom': '자리 차지',
    'BehindText': '글 뒤로',
    'InFrontOfText': '글 앞으로',
  },
};

Map<String, Object?>? readMobileObjectPlacement(Map properties) {
  final keys = [
    ..._choices.keys,
    'treatAsChar',
    'allowOverlap',
    'horzOffset',
    'vertOffset',
  ];
  if (properties['treatAsChar'] is! bool ||
      properties['allowOverlap'] is! bool ||
      properties['horzOffset'] is! int ||
      properties['vertOffset'] is! int ||
      !_choices.entries.every(
        (item) => item.value.containsKey(properties[item.key]),
      )) {
    return null;
  }
  return {for (final key in keys) key: properties[key]};
}

Future<Map<String, Object?>?> editMobileObjectLayout(
  BuildContext context, {
  required String title,
  required Map<String, Object?>? placement,
  String? caption,
  required int offsetLimit,
  bool preserveImportedOffsets = false,
  MobileObjectInspectorController? inspector,
}) {
  final original = placement == null
      ? null
      : readMobileObjectPlacement(placement);
  if (original == null && caption == null) return Future.value(null);
  return presentMobileObjectForm<Map<String, Object?>>(
    context,
    inspector: inspector,
    builder: (context, close, side) => _ObjectLayout(
      title: title,
      original: original,
      caption: caption,
      offsetLimit: offsetLimit,
      preserveImportedOffsets: preserveImportedOffsets,
      close: close,
      side: side,
    ),
  );
}

class _ObjectLayout extends StatefulWidget {
  const _ObjectLayout({
    required this.title,
    required this.original,
    required this.caption,
    required this.offsetLimit,
    required this.preserveImportedOffsets,
    required this.close,
    required this.side,
  });
  final String title;
  final Map<String, Object?>? original;
  final String? caption;
  final int offsetLimit;
  final bool preserveImportedOffsets;
  final MobileObjectFormClose<Map<String, Object?>> close;
  final bool side;

  @override
  State<_ObjectLayout> createState() => _ObjectLayoutState();
}

class _ObjectLayoutState extends State<_ObjectLayout> {
  static const _unitsPerMm = 7200 / 25.4;
  final _form = GlobalKey<FormState>();
  late final _next = Map<String, Object?>.of(widget.original ?? const {});
  late final _horizontal = TextEditingController(text: _display('horzOffset'));
  late final _vertical = TextEditingController(text: _display('vertOffset'));
  late final _caption = TextEditingController(text: widget.caption);

  String _display(String key) =>
      (((widget.original?[key] as int?) ?? 0) / _unitsPerMm).toStringAsFixed(3);

  @override
  void dispose() {
    _horizontal.dispose();
    _vertical.dispose();
    _caption.dispose();
    super.dispose();
  }

  String? _validateOffset(String key, String? text) {
    final value = double.tryParse(text?.trim().replaceAll(',', '.') ?? '');
    if (widget.preserveImportedOffsets &&
        value == double.parse(_display(key))) {
      return null;
    }
    if (value == null ||
        !value.isFinite ||
        (value * _unitsPerMm).abs() >= widget.offsetLimit + 0.5) {
      return '지원 범위 안의 숫자를 입력해 주세요.';
    }
    return null;
  }

  void _apply() {
    if (!_form.currentState!.validate()) return;
    final result = <String, Object?>{};
    final original = widget.original;
    if (original != null) {
      if (_next['treatAsChar'] == false) {
        for (final (key, field) in [
          ('horzOffset', _horizontal),
          ('vertOffset', _vertical),
        ]) {
          final value = double.parse(field.text.trim().replaceAll(',', '.'));
          _next[key] = value == double.parse(_display(key))
              ? original[key]
              : (value * _unitsPerMm).round();
        }
      }
      if (_next.entries.any((item) => item.value != original[item.key])) {
        result['placement'] = _next;
      }
    }
    if (widget.caption != null && _caption.text != widget.caption) {
      result['captionText'] = _caption.text;
    }
    widget.close(result.isEmpty ? null : result);
  }

  Widget _choice(String key, String label) => DropdownButtonFormField<String>(
    initialValue: _next[key] as String,
    decoration: InputDecoration(labelText: label),
    isExpanded: true,
    items: [
      for (final entry in _choices[key]!.entries)
        DropdownMenuItem(value: entry.key, child: Text(entry.value)),
    ],
    onChanged: (value) => _next[key] = value!,
  );

  Widget _distance(
    String key,
    TextEditingController controller,
    String label,
  ) => TextFormField(
    controller: controller,
    keyboardType: const TextInputType.numberWithOptions(
      decimal: true,
      signed: true,
    ),
    decoration: InputDecoration(labelText: label),
    validator: (text) => _validateOffset(key, text),
  );

  @override
  Widget build(BuildContext context) => MobileObjectForm(
    side: widget.side,
    title: Text(widget.title),
    content: SizedBox(
      width: 400,
      child: Form(
        key: _form,
        child: Column(
          children: [
            if (widget.original != null) ...[
              SwitchListTile(
                title: const Text('글자처럼 취급'),
                value: _next['treatAsChar'] == true,
                onChanged: (value) =>
                    setState(() => _next['treatAsChar'] = value),
              ),
              if (_next['treatAsChar'] == false) ...[
                _choice('horzRelTo', '가로 기준'),
                _choice('horzAlign', '가로 정렬'),
                _distance('horzOffset', _horizontal, '가로 위치 (mm)'),
                _choice('vertRelTo', '세로 기준'),
                _choice('vertAlign', '세로 정렬'),
                _distance('vertOffset', _vertical, '세로 위치 (mm)'),
                _choice('textWrap', '본문과의 배치'),
                SwitchListTile(
                  title: const Text('다른 개체와 겹치기 허용'),
                  value: _next['allowOverlap'] == true,
                  onChanged: (value) =>
                      setState(() => _next['allowOverlap'] = value),
                ),
              ],
            ],
            if (widget.caption != null)
              TextFormField(
                controller: _caption,
                decoration: const InputDecoration(labelText: '캡션 텍스트'),
                validator: (text) {
                  final value = text ?? '';
                  if (utf8.encode(value).length > 4096 ||
                      value.runes.any(
                        (rune) => rune < 32 || (rune >= 127 && rune <= 159),
                      )) {
                    return '캡션을 한 줄, 4096바이트 이내로 입력해 주세요.';
                  }
                  return null;
                },
              ),
          ],
        ),
      ),
    ),
    onClose: widget.close,
    actions: [
      TextButton(onPressed: widget.close, child: const Text('취소')),
      FilledButton(onPressed: _apply, child: const Text('적용')),
    ],
  );
}
