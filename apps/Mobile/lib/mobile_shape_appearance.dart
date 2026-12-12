import 'package:flutter/material.dart';

import 'mobile_object_inspector.dart';

const _lineNames = [
  '없음',
  '실선',
  '파선',
  '점선',
  '일점쇄선',
  '이점쇄선',
  '긴 파선',
  '원형 점선',
  '이중선',
  '가는 선·굵은 선',
  '굵은 선·가는 선',
  '삼중선',
  '물결선',
  '이중 물결선',
  '굵은 입체선',
  '굵은 입체선 반전',
  '가는 입체선',
  '가는 입체선 반전',
];
const _basicFillNames = {'none': '없음', 'solid': '색 채우기'};
const _advancedFillNames = {
  ..._basicFillNames,
  'gradient': '그러데이션',
  'image': '그림',
};
const _patternNames = {
  -1: '없음',
  0: '가로줄',
  1: '세로줄',
  2: '오른쪽 내려가는 줄',
  3: '오른쪽 올라가는 줄',
  4: '격자',
  5: '대각 격자',
};
const _gradientNames = {1: '선형', 2: '원형', 3: '원뿔형', 4: '사각형'};
const _imageModes = {
  'zoom': '비율에 맞춤',
  'fitToSize': '영역에 맞춤',
  'tileAll': '바둑판식',
  'tileHorzTop': '가로 바둑판식 위',
  'tileHorzBottom': '가로 바둑판식 아래',
  'tileVertLeft': '세로 바둑판식 왼쪽',
  'tileVertRight': '세로 바둑판식 오른쪽',
  'center': '가운데',
  'centerTop': '위 가운데',
  'centerBottom': '아래 가운데',
  'leftTop': '왼쪽 위',
};
const _imageEffects = {0: '원래 그림', 1: '회색조', 2: '흑백'};
const _fillDefaults = <String, Object>{
  'fillPatType': -1,
  'fillPatColor': 0,
  'fillAlpha': 0,
  'gradientType': 1,
  'gradientAngle': 0,
  'gradientCenterX': 50,
  'gradientCenterY': 50,
  'gradientBlur': 0,
  'imageBinDataId': 0,
  'imageFillMode': 'fitToSize',
  'imageBrightness': 0,
  'imageContrast': 0,
  'imageEffect': 0,
};
const _modeFields = {
  'solid': ['fillPatType', 'fillPatColor', 'fillAlpha'],
  'gradient': [
    'gradientType',
    'gradientAngle',
    'gradientCenterX',
    'gradientCenterY',
    'gradientBlur',
    'fillAlpha',
  ],
  'image': [
    'imageBinDataId',
    'imageFillMode',
    'imageBrightness',
    'imageContrast',
    'imageEffect',
  ],
};
const _unitsPerMillimeter = 7200 / 25.4;
const _largestLineWidth = 0x7fffffff;
final _rgb = RegExp(r'^#[0-9a-fA-F]{6}$');

bool _hasOutline(Map properties) =>
    properties['lineType'] is int &&
    properties['borderWidth'] is int &&
    properties['borderColor'] is int;

bool _hasFill(Map properties) =>
    properties['shapeType'] != 'line' && properties['fillType'] is String;

bool mobileShapeAppearanceAvailable(Map properties) =>
    _hasOutline(properties) || _hasFill(properties);

Future<Map<String, Object?>?> editMobileShapeAppearance(
  BuildContext context,
  Map properties, {
  required bool allowFillRemoval,
  bool allowAdvancedFill = false,
  bool allowGradientCreation = false,
  MobileObjectInspectorController? inspector,
}) => presentMobileObjectForm<Map<String, Object?>>(
  context,
  inspector: inspector,
  builder: (context, close, side) => _ShapeAppearance(
    properties,
    allowFillRemoval,
    allowAdvancedFill,
    allowGradientCreation,
    close: close,
    side: side,
  ),
);

String _colorText(int color) =>
    '#${_colorRef(color).toRadixString(16).padLeft(6, '0').toUpperCase()}';

// HWP colors store red in the low byte, while the input uses #RRGGBB.
int _colorRef(int color) =>
    ((color & 255) << 16) | (color & 0xff00) | ((color >> 16) & 255);

String _widthText(int units) =>
    (units / _unitsPerMillimeter).toStringAsFixed(3);

class _ShapeAppearance extends StatefulWidget {
  const _ShapeAppearance(
    this.properties,
    this.allowFillRemoval,
    this.allowAdvancedFill,
    this.allowGradientCreation, {
    required this.close,
    required this.side,
  });
  final Map properties;
  final bool allowFillRemoval;
  final bool allowAdvancedFill;
  final bool allowGradientCreation;
  final MobileObjectFormClose<Map<String, Object?>> close;
  final bool side;

  @override
  State<_ShapeAppearance> createState() => _ShapeAppearanceState();
}

class _ShapeAppearanceState extends State<_ShapeAppearance> {
  final _form = GlobalKey<FormState>();
  late final _outline = _hasOutline(widget.properties);
  late final _fill = _hasFill(widget.properties);
  late final _originalLine = widget.properties['lineType'] as int? ?? 0;
  late final _originalWidth = widget.properties['borderWidth'] as int? ?? 0;
  late final _originalStroke = widget.properties['borderColor'] as int? ?? 0;
  late final _originalFill = widget.properties['fillType'] as String? ?? 'none';
  late final _originalBackground =
      widget.properties['fillBgColor'] as int? ?? 0xffffff;
  late int _line = _originalLine;
  late String _mode = _originalFill;
  final _advancedValues = <String, String>{};
  late final _fillNames = widget.allowAdvancedFill
      ? {
          for (final entry in _advancedFillNames.entries)
            if (entry.key != 'gradient' ||
                widget.allowGradientCreation ||
                _originalFill == 'gradient')
              entry.key: entry.value,
        }
      : _basicFillNames;

  late final _width = TextEditingController(text: _widthText(_originalWidth));
  late final _stroke = TextEditingController(text: _colorText(_originalStroke));
  late final _background = TextEditingController(
    text: _colorText(_originalBackground),
  );

  @override
  void dispose() {
    _width.dispose();
    _stroke.dispose();
    _background.dispose();
    super.dispose();
  }

  int? _lineWidth(String value) {
    if (value.trim() == _widthText(_originalWidth)) return _originalWidth;
    final mm = double.tryParse(value.trim().replaceAll(',', '.'));
    if (mm == null ||
        !mm.isFinite ||
        mm < 0 ||
        mm * _unitsPerMillimeter >= _largestLineWidth + .5) {
      return null;
    }
    return (mm * _unitsPerMillimeter).round();
  }

  void _apply() {
    if (!_form.currentState!.validate()) return;
    final patch = <String, Object?>{};
    if (_outline) {
      if (_line != _originalLine) patch['lineType'] = _line;
      if (_line != 0) {
        final width = _lineWidth(_width.text)!;
        final color = _colorRef(
          int.parse(_stroke.text.trim().substring(1), radix: 16),
        );
        if (width != _originalWidth) patch['borderWidth'] = width;
        if (color != (_originalStroke & 0xffffff)) patch['borderColor'] = color;
      }
    }
    if (_fill) {
      if (_mode != _originalFill) patch['fillType'] = _mode;
      if (_mode == 'solid') {
        final color = _colorRef(
          int.parse(_background.text.trim().substring(1), radix: 16),
        );
        if (color != (_originalBackground & 0xffffff) ||
            _originalFill != 'solid') {
          patch['fillBgColor'] = color;
        }
      }
    }
    if (_fill && widget.allowAdvancedFill) {
      for (final key in _modeFields[_mode] ?? const <String>[]) {
        final fallback = _initialFillValue(key);
        final input = _advancedValues[key];
        final Object value = switch (key) {
          'fillPatColor' when input != null =>
            input.trim().toUpperCase() == _colorText(fallback as int)
                ? fallback
                : _colorRef(int.parse(input.trim().substring(1), radix: 16)),
          _ when input != null && fallback is int => int.parse(input.trim()),
          _ => input ?? fallback,
        };
        if (_mode != _originalFill || value != fallback) patch[key] = value;
      }
    }
    widget.close(patch.isEmpty ? null : patch);
  }

  Object _initialFillValue(String key) {
    final value = widget.properties[key] as Object? ?? _fillDefaults[key]!;
    // HWP uses code 15 for an aspect-preserving image fill.
    return key == 'imageFillMode' && value == 'none' ? 'zoom' : value;
  }

  Widget _advancedOption<T extends Object>(
    String key,
    String label,
    Map<T, String> choices,
  ) {
    final fallback = _initialFillValue(key) as T;
    final selected = choices.keys.firstWhere(
      (choice) => choice.toString() == _advancedValues[key],
      orElse: () => fallback,
    );
    return DropdownButtonFormField<T>(
      key: ValueKey(key),
      initialValue: selected,
      decoration: InputDecoration(labelText: label),
      items: [
        if (!choices.containsKey(fallback))
          DropdownMenuItem(value: fallback, child: const Text('기존 값')),
        for (final choice in choices.entries)
          DropdownMenuItem(value: choice.key, child: Text(choice.value)),
      ],
      onChanged: (value) => _advancedValues[key] = value.toString(),
    );
  }

  Widget _advancedNumber(String key, String label, int min, int max) {
    final initial = _initialFillValue(key).toString();
    return TextFormField(
      key: ValueKey(key),
      initialValue: _advancedValues[key] ?? initial,
      keyboardType: TextInputType.numberWithOptions(signed: min < 0),
      decoration: InputDecoration(labelText: label),
      onChanged: (value) => _advancedValues[key] = value,
      validator: (input) {
        final value = int.tryParse(input?.trim() ?? '');
        if (value != null && value >= min && value <= max) return null;
        if (_mode == _originalFill &&
            key != 'imageBinDataId' &&
            input == initial) {
          return null;
        }
        return '$min~$max 범위의 정수를 입력하세요.';
      },
    );
  }

  Widget _patternColor() {
    const key = 'fillPatColor';
    return TextFormField(
      key: const ValueKey(key),
      initialValue:
          _advancedValues[key] ?? _colorText(_initialFillValue(key) as int),
      decoration: const InputDecoration(labelText: '무늬 색', hintText: '#RRGGBB'),
      onChanged: (value) => _advancedValues[key] = value,
      validator: (value) =>
          _rgb.hasMatch(value?.trim() ?? '') ? null : '색을 #RRGGBB 형식으로 입력하세요.',
    );
  }

  Widget _color(TextEditingController controller, String label) =>
      TextFormField(
        controller: controller,
        decoration: InputDecoration(labelText: label, hintText: '#RRGGBB'),
        validator: (text) =>
            _rgb.hasMatch(text?.trim() ?? '') ? null : '색을 #RRGGBB 형식으로 입력하세요.',
      );

  @override
  Widget build(BuildContext context) => MobileObjectForm(
    side: widget.side,
    title: const Text('도형 선과 채우기'),
    content: SizedBox(
      width: 400,
      child: Form(
        key: _form,
        child: Column(
          children: [
            if (_outline) ...[
              DropdownButtonFormField<int>(
                initialValue: _line,
                decoration: const InputDecoration(labelText: '선 종류'),
                items: [
                  if (_originalLine < 0 || _originalLine >= _lineNames.length)
                    DropdownMenuItem(
                      value: _originalLine,
                      child: const Text('기존 선'),
                    ),
                  for (final (index, label) in _lineNames.indexed)
                    DropdownMenuItem(value: index, child: Text(label)),
                ],
                onChanged: (line) => setState(() => _line = line!),
              ),
              if (_line != 0) ...[
                TextFormField(
                  controller: _width,
                  keyboardType: const TextInputType.numberWithOptions(
                    decimal: true,
                  ),
                  decoration: const InputDecoration(labelText: '선 굵기 (mm)'),
                  validator: (text) => _lineWidth(text ?? '') == null
                      ? '지원 범위 안의 숫자를 입력하세요.'
                      : null,
                ),
                _color(_stroke, '선 색'),
              ],
            ],
            if (_fill) ...[
              DropdownButtonFormField<String>(
                initialValue: _mode,
                decoration: const InputDecoration(labelText: '채우기 종류'),
                items: [
                  if (!_fillNames.containsKey(_originalFill))
                    DropdownMenuItem(
                      value: _originalFill,
                      child: const Text('기존 채우기'),
                    ),
                  for (final entry in _fillNames.entries)
                    if (entry.key != 'none' ||
                        widget.allowFillRemoval ||
                        _originalFill == 'none')
                      DropdownMenuItem(
                        value: entry.key,
                        child: Text(entry.value),
                      ),
                ],
                onChanged: (mode) => setState(() => _mode = mode!),
              ),
              if (_mode == 'solid') _color(_background, '바탕색'),
              if (widget.allowAdvancedFill) ...[
                if (_mode == 'solid') ...[
                  _advancedOption('fillPatType', '무늬', _patternNames),
                  _patternColor(),
                ],
                if (_mode == 'gradient') ...[
                  _advancedOption('gradientType', '그러데이션 유형', _gradientNames),
                  _advancedNumber('gradientAngle', '기울기 (도)', 0, 360),
                  _advancedNumber('gradientCenterX', '가로 중심 (%)', 0, 100),
                  _advancedNumber('gradientCenterY', '세로 중심 (%)', 0, 100),
                  _advancedNumber('gradientBlur', '번짐 (%)', 0, 100),
                ],
                if (_mode == 'image') ...[
                  _advancedNumber('imageBinDataId', '문서 안의 그림 번호', 1, 65535),
                  _advancedOption('imageFillMode', '그림 배치', _imageModes),
                  _advancedNumber('imageBrightness', '밝기', -100, 100),
                  _advancedNumber('imageContrast', '대비', -100, 100),
                  _advancedOption('imageEffect', '그림 효과', _imageEffects),
                ],
                if (_mode == 'solid' || _mode == 'gradient')
                  _advancedNumber('fillAlpha', '투명도 (0~255)', 0, 255),
              ],
            ],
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
