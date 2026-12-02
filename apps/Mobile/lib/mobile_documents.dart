import 'dart:convert';
import 'dart:io';

import 'package:flutter/services.dart';
import 'package:rhwp_native_reference/rhwp_native.dart';

final _documentExtension = RegExp(r'\.hwpx?$', caseSensitive: false);

/// The platform pickers operate on provider URLs; Dart owns only private copies.
class MobileDocuments {
  const MobileDocuments();

  static const _channel = MethodChannel('kr.rhwp.mobile/documents');

  Future<String?> appVersion() async {
    final info = await _channel.invokeMapMethod<String, String>('appVersion');
    final name = info?['version'], build = info?['build'];
    if (name == null || name.isEmpty) return null;
    return build == null || build.isEmpty ? name : '$name ($build)';
  }

  Future<({String path, String name})?> pick() => _receive('openDocument');

  Future<({String path, String name})?> pickImage() => _receive('openImage');

  Future<void> writeClipboard(String plain, String? html) async {
    try {
      await _channel.invokeMethod<void>('setClipboard', {
        'plain': plain,
        'html': html,
      });
    } on MissingPluginException {
      await Clipboard.setData(ClipboardData(text: plain));
    }
  }

  Future<({String plain, String? html})?> readClipboard() async {
    try {
      final value = await _channel.invokeMapMethod<String, String>(
        'getClipboard',
      );
      if (value == null) return null;
      return (plain: value['plain'] ?? '', html: value['html']);
    } on MissingPluginException {
      final data = await Clipboard.getData(Clipboard.kTextPlain);
      final plain = data?.text;
      return plain == null ? null : (plain: plain, html: null);
    }
  }

  Future<({String path, String name})?> takePending() =>
      _receive('takePendingDocument');

  void watchOpenRequests(void Function()? onAvailable) {
    _channel.setMethodCallHandler(
      onAvailable == null
          ? null
          : (call) async {
              if (call.method != 'documentAvailable') {
                throw MissingPluginException(call.method);
              }
              onAvailable();
            },
    );
  }

  Future<({String path, String name})?> _receive(String method) async {
    final file = await _channel.invokeMapMethod<String, String>(method);
    if (file == null) return null;
    final path = file['path'], name = file['name'];
    if (path == null || name == null || path.isEmpty || name.isEmpty) {
      throw const FormatException('선택한 문서의 이름과 경로가 필요합니다.');
    }
    return (path: path, name: name);
  }

  Future<Directory> dataDirectory() async {
    final path = await _channel.invokeMethod<String>('dataDirectory');
    if (path == null || path.isEmpty) {
      throw const FormatException('앱 저장 공간을 열 수 없습니다.');
    }
    return Directory(path).absolute;
  }

  Future<Directory> _libraryDirectory() async {
    final base = await dataDirectory();
    return Directory('${base.path}${Platform.pathSeparator}rhwp-documents');
  }

  Future<List<File>> listLibrary() async {
    final directory = await _libraryDirectory();
    if (!await directory.exists()) return [];
    final files = await directory
        .list(followLinks: false)
        .where(
          (entry) => entry is File && _documentExtension.hasMatch(entry.path),
        )
        .cast<File>()
        .toList();
    files.sort(
      (a, b) => a.uri.pathSegments.last.compareTo(b.uri.pathSegments.last),
    );
    return files;
  }

  Future<NativeSaveResult> saveToLibrary({
    required NativeFileStore files,
    required NativeDocumentInfo checkpoint,
    required String name,
    required String format,
    required NativeLossApproval approveLoss,
    bool asNew = false,
  }) async {
    final directory = await (await _libraryDirectory()).create(recursive: true);
    if (await FileSystemEntity.type(directory.path, followLinks: false) !=
        FileSystemEntityType.directory) {
      throw const FormatException('내 문서 저장 공간을 사용할 수 없습니다.');
    }
    final privatePublication = Platform.isAndroid || Platform.isLinux;
    final source = files.sourcePath;
    if (!asNew &&
        source != null &&
        File(source).parent.path == directory.path) {
      return files.saveCheckpoint(
        destination: source,
        approveLoss: approveLoss,
        checkpoint: checkpoint,
        privatePublication: privatePublication,
      );
    }
    final base = mobileDocumentBaseName(name);
    for (var attempt = 0; attempt < 8; attempt++) {
      final path = await _unusedName(directory, base, format);
      try {
        return await files.saveCheckpoint(
          destination: path,
          approveLoss: approveLoss,
          checkpoint: checkpoint,
          requireNew: true,
          privatePublication: privatePublication,
        );
      } on NativeFileChanged catch (error) {
        if (error.path != path ||
            await FileSystemEntity.type(path, followLinks: false) ==
                FileSystemEntityType.notFound) {
          rethrow;
        }
      }
    }
    throw const FormatException('다른 저장 작업이 끝난 뒤 다시 시도해 주세요.');
  }

  Future<bool> export(String path, String name) async =>
      await _channel.invokeMethod<bool>('exportDocument', {
        'path': path,
        'name': name,
      }) ==
      true;

  Future<bool> printPdf(String path, String name, int pageCount) async =>
      await _channel.invokeMethod<bool>('printPdf', {
        'path': path,
        'name': name,
        'pageCount': pageCount,
      }) ==
      true;

  Future<bool> exportBytes(
    Uint8List bytes,
    String name,
    String extension, {
    int? printPages,
  }) async {
    final directory = await dataDirectory();
    if (!RegExp(r'^[a-z0-9]{1,8}$').hasMatch(extension) ||
        !name.toLowerCase().endsWith('.$extension') ||
        name.contains(RegExp(r'[/\\\x00-\x1f]'))) {
      throw const FormatException('올바른 저장 파일 이름을 입력하세요.');
    }
    final staging = await directory.createTemp('rhwp-export-');
    try {
      final file = File('${staging.path}${Platform.pathSeparator}$name');
      // The picker reads this closed, temporary file before returning.
      await file.writeAsBytes(bytes);
      return await (printPages == null
          ? export(file.path, name)
          : printPdf(file.path, name, printPages));
    } finally {
      try {
        await staging.delete(recursive: true);
      } on FileSystemException {
        // Cleanup must not invalidate an export already confirmed by the provider.
      }
    }
  }
}

String mobileDocumentBaseName(String name) {
  final cleaned = name
      .trim()
      .replaceFirst(_documentExtension, '')
      .replaceAll(RegExp(r'[/\\:<>*?|"\x00-\x1F]'), '_')
      .replaceAll(RegExp(r'^[. ]+|[. ]+$'), '');
  final prefix = StringBuffer();
  var size = 0;
  for (final rune in cleaned.runes) {
    final character = String.fromCharCode(rune);
    size += utf8.encode(character).length;
    if (size > 180) break;
    prefix.write(character);
  }
  final result = prefix.toString().trimRight();
  return result.isEmpty ? '새 문서' : result;
}

Future<String> _unusedName(
  Directory directory,
  String name,
  String format,
) async {
  if (format != 'hwp' && format != 'hwpx') {
    throw ArgumentError.value(format, 'format');
  }
  final base = '${directory.path}${Platform.pathSeparator}$name';
  for (var index = 1; index <= 10000; index++) {
    final path = index == 1 ? '$base.$format' : '$base ($index).$format';
    if (await FileSystemEntity.type(path, followLinks: false) ==
        FileSystemEntityType.notFound) {
      return path;
    }
  }
  throw const FormatException('이 이름으로 저장할 새 파일 경로를 찾을 수 없습니다.');
}

/// Export a provider copy while leaving the library's save checkpoint intact.
Future<bool> exportMobileDocument({
  required NativeDocument document,
  required NativeDocumentInfo checkpoint,
  required MobileDocuments documents,
  required String name,
  required String format,
  required NativeLossApproval approveLoss,
}) async {
  final prepared = await document.prepareSave(
    format,
    requireSettled: true,
    checkpoint: checkpoint,
  );
  try {
    if (prepared.requiresLossAcceptance &&
        !await approveLoss(prepared.report)) {
      return false;
    }
    return await documents.exportBytes(prepared.bytes, name, format);
  } finally {
    await document.cancelSave(prepared);
  }
}
