import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:rhwp_native_reference/rhwp_native.dart';

typedef _Paragraph = ({String text, bool editable});

Future<void> editMobileHeaderFooter(
  BuildContext context,
  NativeDocument document, {
  required int page,
  required bool isHeader,
}) async {
  if (document.transport.capabilities['headerFooterEdit'] != true) return;
  final checkpoint = await document.refreshInfo();
  final reply = await document.request('headerFooter', {
    'page': page,
    'isHeader': isHeader,
  }, checkpoint);
  final target = reply['target'];
  final data = reply['headerFooter'];
  if (reply['kind'] != 'headerFooter' ||
      target is! Map ||
      target['documentId'] != checkpoint.documentId ||
      target['revision'] != checkpoint.revision ||
      data is! Map ||
      data['paragraphs'] is! List ||
      data['section'] is! int ||
      data['applyTo'] is! int) {
    throw const FormatException('머리말이나 꼬리말의 위치를 읽을 수 없습니다.');
  }
  final raw = data['paragraphs'] as List;
  final paragraphs = <_Paragraph>[
    for (final item in raw)
      if (item case {
        'text': final String text,
        'editable': final bool editable,
      })
        (text: text, editable: editable),
  ];
  if (paragraphs.length != raw.length || paragraphs.isEmpty) {
    throw const FormatException('머리말이나 꼬리말의 문단을 읽을 수 없습니다.');
  }
  final section = data['section'] as int;
  final applyTo = data['applyTo'] as int;
  final start = data['startPosition'];
  if (!context.mounted) return;
  final edits = await showDialog<List<Map<String, Object?>>>(
    context: context,
    builder: (_) => _HeaderFooterDialog(
      label: isHeader ? '머리말' : '꼬리말',
      range:
          '${section + 1}구역 · ${switch (applyTo) {
            1 => '짝수 쪽',
            2 => '홀수 쪽',
            _ => '양쪽',
          }}',
      paragraphs: paragraphs,
      editable: checkpoint.editing || start is Map,
    ),
  );
  if (edits == null || edits.isEmpty || !context.mounted) return;
  final current = document.info;
  if (current == null ||
      current.documentId != checkpoint.documentId ||
      current.revision != checkpoint.revision ||
      current.fontGeneration != checkpoint.fontGeneration) {
    throw const FormatException('머리말이나 꼬리말을 편집하는 동안 문서가 바뀌었습니다.');
  }
  if (!current.editing) {
    if (start is! Map) {
      throw const FormatException('현재 쪽에서 편집을 시작할 본문 위치를 찾지 못했습니다.');
    }
    await document.request('beginEdit', {
      'selection': {'anchor': start, 'focus': start},
    }, current);
  }
  await document.request('executeCommand', {
    'command': {
      'command': 'setHeaderFooterText',
      'section': section,
      'isHeader': isHeader,
      'applyTo': applyTo,
      'paragraphs': edits,
    },
  }, current);
}

class _HeaderFooterDialog extends StatefulWidget {
  const _HeaderFooterDialog({
    required this.label,
    required this.range,
    required this.paragraphs,
    required this.editable,
  });
  final String label;
  final String range;
  final List<_Paragraph> paragraphs;
  final bool editable;

  @override
  State<_HeaderFooterDialog> createState() => _HeaderFooterDialogState();
}

class _HeaderFooterDialogState extends State<_HeaderFooterDialog> {
  final _form = GlobalKey<FormState>();
  late final _inputs = [
    for (final paragraph in widget.paragraphs)
      TextEditingController(text: paragraph.text),
  ];

  @override
  void dispose() {
    for (final input in _inputs) {
      input.dispose();
    }
    super.dispose();
  }

  bool _editable(int index) =>
      widget.editable && widget.paragraphs[index].editable;

  void _apply() {
    if (!_form.currentState!.validate()) return;
    final edits = <Map<String, Object?>>[];
    for (final (index, input) in _inputs.indexed) {
      if (!_editable(index)) continue;
      final text = input.text.replaceAll('\r\n', '\n').replaceAll('\r', '\n');
      if (text != widget.paragraphs[index].text) {
        edits.add({'paragraph': index, 'text': text});
      }
    }
    Navigator.pop(context, edits);
  }

  String? _validate(String? text) {
    final value = text ?? '';
    if (utf8.encode(value).length > 64 * 1024) {
      return '한 문단은 64 KiB까지 입력할 수 있습니다.';
    }
    if (value.runes.any(
      (code) =>
          (code < 32 && code != 9 && code != 10 && code != 13) ||
          (code >= 127 && code <= 159) ||
          code == 0xfffc,
    )) {
      return '지원하지 않는 제어 문자가 들어 있습니다.';
    }
    return null;
  }

  @override
  Widget build(BuildContext context) {
    final hasEditableParagraph = _inputs.indexed.any(
      (item) => _editable(item.$1),
    );
    return AlertDialog(
      title: Text('${widget.label} 편집'),
      scrollable: true,
      content: SizedBox(
        width: 440,
        child: Form(
          key: _form,
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            spacing: 8,
            children: [
              Text(widget.range),
              for (final (index, input) in _inputs.indexed)
                TextFormField(
                  controller: input,
                  readOnly: !_editable(index),
                  maxLines: 4,
                  minLines: 1,
                  keyboardType: TextInputType.multiline,
                  decoration: InputDecoration(
                    labelText: widget.paragraphs.length == 1
                        ? widget.label
                        : '문단 ${index + 1}',
                    helperText: _editable(index) ? null : '읽기 전용',
                  ),
                  validator: _editable(index) ? _validate : null,
                ),
            ],
          ),
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(context),
          child: Text(hasEditableParagraph ? '취소' : '닫기'),
        ),
        if (hasEditableParagraph)
          FilledButton(onPressed: _apply, child: const Text('적용')),
      ],
    );
  }
}
