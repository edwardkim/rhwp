import 'dart:convert';
import 'dart:ui' as ui;

import 'package:flutter/material.dart';

import 'mobile_insert_palette.dart';

typedef MobileEquation = ({String script, int fontSize, int? color});
typedef MobileEquationPreview = Future<ui.Image?> Function(
  MobileEquation equation,
);

Future<MobileEquation?> requestMobileEquation(
  BuildContext context,
  Map<String, Object?> capabilities, {
  MobileEquation? initial,
  bool readOnly = false,
  MobileEquationPreview? preview,
}) => showDialog<MobileEquation>(
  context: context,
  builder: (_) => _EquationDialog(
    capabilities: capabilities,
    initial: initial,
    readOnly: readOnly,
    preview: preview,
  ),
);

class _EquationDialog extends StatefulWidget {
  const _EquationDialog({
    required this.capabilities,
    this.initial,
    required this.readOnly,
    this.preview,
  });
  final Map<String, Object?> capabilities;
  final MobileEquation? initial;
  final bool readOnly;
  final MobileEquationPreview? preview;

  @override
  State<_EquationDialog> createState() => _EquationDialogState();
}

class _EquationDialogState extends State<_EquationDialog> {
  late final _script = TextEditingController(
    text: widget.initial?.script ?? '',
  );
  late final _size = TextEditingController(
    text: ((widget.initial?.fontSize ?? 1000) / 100).toString(),
  );
  final _focus = FocusNode();
  final _color = TextEditingController();
  String? _error;
  ui.Image? _image;
  bool _previewing = false;
  int _previewGeneration = 0;

  bool get _canColor =>
      widget.initial == null && widget.capabilities['equationColor'] == true;

  @override
  void dispose() {
    _script.dispose();
    _size.dispose();
    _focus.dispose();
    _color.dispose();
    _image?.dispose();
    super.dispose();
  }

  Future<void> _insertTemplate() async {
    final text = _script.text;
    final selection = _script.selection;
    final start = selection.isValid ? selection.start : text.length;
    final end = selection.isValid ? selection.end : text.length;
    final template = await chooseEquationTemplate(context);
    if (!mounted || template == null) return;
    final slot = template.indexOf('{}');
    _focus.requestFocus();
    _script.value = TextEditingValue(
      text: text.replaceRange(start, end, template),
      selection: TextSelection.collapsed(
        offset: start + (slot < 0 ? template.length : slot + 1),
      ),
    );
    _invalidatePreview();
  }

  MobileEquation? _readInput() {
    final script = _script.text;
    final points = double.tryParse(_size.text.trim());
    final caps = widget.capabilities;
    final fontSize =
        points != null &&
            points.isFinite &&
            points > 0 &&
            points <= (caps['maxEquationFontSize'] as int? ?? 0) / 100
        ? (points * 100).round()
        : 0;
    if (script.trim().isEmpty ||
        utf8.encode(script).length >
            (caps['maxEquationScriptBytes'] as int? ?? 0) ||
        fontSize < (caps['minEquationFontSize'] as int? ?? 1) ||
        fontSize == 0) {
      setState(() => _error = '수식 스크립트와 글자 크기를 확인해 주세요.');
      return null;
    }
    int? color;
    final input = _color.text.trim();
    if (_canColor && input.isNotEmpty) {
      if (!RegExp(r'^#[0-9A-Fa-f]{6}$').hasMatch(input)) {
        setState(() => _error = '수식 색은 #RRGGBB 형식으로 입력해 주세요.');
        return null;
      }
      final rgb = int.parse(input.substring(1), radix: 16);
      color = (rgb >> 16) | (rgb & 0xff00) | ((rgb & 255) << 16);
    }
    return (script: script, fontSize: fontSize, color: color);
  }

  void _submit() {
    final input = _readInput();
    if (input != null) Navigator.pop(context, input);
  }

  void _invalidatePreview([String? _]) {
    if (_image == null && !_previewing && _error == null) return;
    setState(() {
      _previewGeneration++;
      _image?.dispose();
      _image = null;
      _error = null;
    });
  }

  Future<void> _showPreview() async {
    final input = _readInput();
    final preview = widget.preview;
    if (input == null || preview == null || _previewing) return;
    final generation = ++_previewGeneration;
    setState(() {
      _previewing = true;
      _error = null;
    });
    ui.Image? image;
    String? error;
    try {
      image = await preview(input);
      if (image == null) error = '표시할 수식이 없습니다.';
    } catch (_) {
      error = '수식 미리보기를 만들 수 없습니다.';
    }
    if (!mounted) {
      image?.dispose();
      return;
    }
    setState(() {
      _previewing = false;
      if (generation == _previewGeneration) {
        _image?.dispose();
        _image = image;
        _error = error;
      } else {
        image?.dispose();
      }
    });
  }

  @override
  Widget build(BuildContext context) => AlertDialog(
    title: Text(widget.initial == null ? '수식 삽입' : '수식 속성'),
    content: SingleChildScrollView(
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          TextField(
            controller: _script,
            readOnly: widget.readOnly,
            focusNode: _focus,
            onChanged: _invalidatePreview,
            minLines: 2,
            maxLines: 5,
            decoration: const InputDecoration(labelText: '한글 수식 스크립트'),
          ),
          if (!widget.readOnly)
            Align(
              alignment: Alignment.centerLeft,
              child: TextButton.icon(
                onPressed: _insertTemplate,
                icon: const Icon(Icons.functions),
                label: const Text('수식 서식'),
              ),
            ),
          TextField(
            controller: _size,
            onChanged: _invalidatePreview,
            readOnly: widget.readOnly,
            keyboardType: const TextInputType.numberWithOptions(decimal: true),
            decoration: const InputDecoration(labelText: '글자 크기 (pt)'),
          ),
          if (_canColor)
            TextField(
              controller: _color,
              readOnly: widget.readOnly,
              onChanged: _invalidatePreview,
              decoration: const InputDecoration(labelText: '수식 색 (#RRGGBB)'),
            ),
          if (!widget.readOnly && widget.preview != null)
            Align(
              alignment: Alignment.centerLeft,
              child: TextButton(
                onPressed: _previewing ? null : _showPreview,
                child: Text(_previewing ? '수식 미리보기 중' : '수식 미리 보기'),
              ),
            ),
          if (_image case final image?)
            Semantics(
              label: '수식 미리보기 결과',
              image: true,
              child: Container(
                color: Colors.white,
                padding: const EdgeInsets.all(8),
                constraints: const BoxConstraints(maxHeight: 160),
                child: RawImage(image: image, fit: BoxFit.contain),
              ),
            ),
          if (_error != null) Semantics(liveRegion: true, child: Text(_error!)),
        ],
      ),
    ),
    actions: [
      TextButton(
        onPressed: () => Navigator.pop(context),
        child: Text(widget.readOnly ? '닫기' : '취소'),
      ),
      if (!widget.readOnly)
        FilledButton(onPressed: _submit, child: const Text('적용')),
    ],
  );
}
