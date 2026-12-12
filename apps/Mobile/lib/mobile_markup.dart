import 'package:flutter/material.dart';
import 'package:rhwp_native_reference/rhwp_native.dart';

import 'mobile_documents.dart';

const _formats = {
  NativeMarkupFormat.html: 'HTML (.html)',
  NativeMarkupFormat.docx: 'Word 문서 (.docx)',
  NativeMarkupFormat.wordHtml: 'Word 호환 HTML (.doc)',
};

bool supportsMobileMarkup(Map<String, Object?> caps) =>
    _formats.keys.any((format) => format.isSupported(caps));

Future<void> exportMobileMarkup(
  BuildContext context,
  NativeDocument document,
  MobileDocuments documents,
  String name,
) async {
  final source = await document.refreshInfo();
  if (!context.mounted) return;
  final caps = document.transport.capabilities;
  final format = await showDialog<NativeMarkupFormat>(
    context: context,
    builder: (context) => SimpleDialog(
      title: const Text('HTML·Word로 내보내기'),
      children: [
        for (final entry in _formats.entries)
          if (entry.key.isSupported(caps))
            SimpleDialogOption(
              onPressed: () => Navigator.pop(context, entry.key),
              child: Text(entry.value),
            ),
      ],
    ),
  );
  if (format == null || !context.mounted) return;
  final bytes = await document.exportMarkup(format, expected: source);
  if (!context.mounted) return;
  final extension = format.extension;
  await documents.exportBytes(
    bytes,
    '${mobileDocumentBaseName(name)}.$extension',
    extension,
  );
}
