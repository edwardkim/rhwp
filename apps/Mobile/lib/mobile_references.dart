import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:rhwp_native_reference/rhwp_native.dart';

enum MobileReference {
  hyperlink('하이퍼링크', '링크 주소', 'url', 2048),
  bookmark('책갈피', '책갈피 이름', 'name', 256),
  footnote('각주', '각주 내용', 'text', 8192);

  const MobileReference(
    this.label,
    this.inputLabel,
    this.field,
    this.byteLimit,
  );

  final String label;
  final String inputLabel;
  final String field;
  final int byteLimit;
}

Future<void> insertMobileReference(
  BuildContext context,
  NativeDocument document,
  MobileReference reference,
) async {
  if (document.transport.capabilities['insertDocumentReferences'] != true) {
    return;
  }
  final checkpoint = await document.refreshInfo();
  final selection = checkpoint.selection;
  final anchor = selection?['anchor'];
  final focus = selection?['focus'];
  if (!checkpoint.editing ||
      checkpoint.compositionId != null ||
      anchor is! Map ||
      focus is! Map) {
    throw const FormatException('문서에서 삽입할 위치를 선택해 주세요.');
  }

  final hyperlink = reference == MobileReference.hyperlink;
  final path = focus['cellPath'];
  if (hyperlink) {
    if (anchor['section'] != focus['section'] ||
        anchor['paragraph'] != focus['paragraph'] ||
        jsonEncode(anchor['cellPath']) != jsonEncode(path) ||
        anchor['scalarOffset'] == focus['scalarOffset']) {
      throw const FormatException('한 문단 안에서 링크를 걸 텍스트를 선택해 주세요.');
    }
  } else if (path is! List ||
      path.isNotEmpty ||
      jsonEncode(anchor) != jsonEncode(focus)) {
    throw FormatException('${reference.label}를 넣을 본문 위치에 커서를 놓아 주세요.');
  }

  if (!context.mounted) return;
  var input = '';
  final value = await showDialog<String>(
    context: context,
    builder: (_) => StatefulBuilder(
      builder: (context, setState) {
        final trimmed = input.trim();
        final valid =
            trimmed.isNotEmpty &&
            !input.codeUnits.any(
              (code) => code < 32 || code >= 127 && code <= 159,
            ) &&
            utf8.encode(trimmed).length <= reference.byteLimit;
        return AlertDialog(
          title: Text('${reference.label} 삽입'),
          content: TextField(
            autofocus: true,
            maxLength: reference.byteLimit,
            keyboardType: hyperlink ? TextInputType.url : TextInputType.text,
            decoration: InputDecoration(labelText: reference.inputLabel),
            onChanged: (text) => setState(() => input = text),
            onSubmitted: (_) {
              if (valid) Navigator.pop(context, trimmed);
            },
          ),
          actions: [
            TextButton(
              onPressed: () => Navigator.pop(context),
              child: const Text('취소'),
            ),
            FilledButton(
              onPressed: valid ? () => Navigator.pop(context, trimmed) : null,
              child: const Text('삽입'),
            ),
          ],
        );
      },
    ),
  );
  if (value == null || !context.mounted) return;
  await document.executeCommandAtSelection({
    'command': 'documentObjectAction',
    'selection': selection,
    'action': {'kind': reference.name, reference.field: value},
  }, checkpoint);
}
