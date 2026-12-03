import 'package:flutter/material.dart';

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
const _fillNames = {'none': '없음', 'solid': '색 채우기'};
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
}) => showDialog<Map<String, Object?>>(
  context: context,
  builder: (_) => _ShapeAppearance(properties, allowFillRemoval),
);

String _colorText(int color) =>
    '#${_colorRef(color).toRadixString(16).padLeft(6, '0').toUpperCase()}';

// HWP colors store red in the low byte, while the input uses #RRGGBB.
int _colorRef(int color) =>
    ((color & 255) << 16) | (color & 0xff00) | ((color >> 16) & 255);

String _widthText(int units) =>
    (units / _unitsPerMillimeter).toStringAsFixed(3);

class _ShapeAppearance extends StatefulWidget {
  const _ShapeAppearance(this.properties, this.allowFillRemoval);
  final Map properties;
  final bool allowFillRemoval;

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
    Navigator.pop(context, patch.isEmpty ? null : patch);
  }

  Widget _color(TextEditingController controller, String label) =>
      TextFormField(
        controller: controller,
        decoration: InputDecoration(labelText: label, hintText: '#RRGGBB'),
        validator: (text) =>
            _rgb.hasMatch(text?.trim() ?? '') ? null : '색을 #RRGGBB 형식으로 입력하세요.',
      );

  @override
  Widget build(BuildContext context) => AlertDialog(
    title: const Text('도형 선과 채우기'),
    scrollable: true,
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
            ],
          ],
        ),
      ),
    ),
    actions: [
      TextButton(
        onPressed: () => Navigator.pop(context),
        child: const Text('취소'),
      ),
      FilledButton(onPressed: _apply, child: const Text('적용')),
    ],
  );
}
