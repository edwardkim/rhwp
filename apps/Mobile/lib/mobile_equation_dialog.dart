import 'dart:convert';

import 'package:flutter/material.dart';

import 'mobile_insert_palette.dart';

typedef MobileEquation = ({String script, int fontSize});

Future<MobileEquation?> requestMobileEquation(
  BuildContext context,
  Map<String, Object?> capabilities, {
  MobileEquation? initial,
  bool readOnly = false,
}) => showDialog<MobileEquation>(
  context: context,
  builder: (_) => _EquationDialog(
    capabilities: capabilities,
    initial: initial,
    readOnly: readOnly,
  ),
);

class _EquationDialog extends StatefulWidget {
  const _EquationDialog({
    required this.capabilities,
    this.initial,
    required this.readOnly,
  });
  final Map<String, Object?> capabilities;
  final MobileEquation? initial;
  final bool readOnly;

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
  String? _error;

  @override
  void dispose() {
    _script.dispose();
    _size.dispose();
    _focus.dispose();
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
  }

  void _submit() {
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
      return;
    }
    Navigator.pop(context, (script: script, fontSize: fontSize));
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
            readOnly: widget.readOnly,
            keyboardType: const TextInputType.numberWithOptions(decimal: true),
            decoration: const InputDecoration(labelText: '글자 크기 (pt)'),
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
