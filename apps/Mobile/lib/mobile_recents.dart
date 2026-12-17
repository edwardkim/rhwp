import 'dart:convert';
import 'dart:io';

import 'package:crypto/crypto.dart';
import 'package:rhwp_native_reference/rhwp_native.dart' show maxReferenceBytes;

final _extension = RegExp(r'\.hwpx?$', caseSensitive: false);
final _snapshotKey = RegExp(r'^[0-9a-f]{64}\.hwpx?$');

class MobileRecentDocument {
  const MobileRecentDocument._(this.name, this._snapshot);
  final String name;
  final String? _snapshot;
  bool get imported => _snapshot != null;

  String path(Directory base) =>
      '${base.path}/${imported ? 'rhwp-recent' : 'rhwp-documents'}/${_snapshot ?? name}';
}

/// A bounded, most-recent-first list of library files and private import copies.
class MobileRecentDocuments {
  MobileRecentDocuments(this.base);

  static const _limit = 10;
  final Directory base;

  Directory get _copies => Directory('${base.path}/rhwp-recent');
  File get _index => File('${_copies.path}/index.json');

  Future<List<MobileRecentDocument>> read() async {
    try {
      if (!await _index.exists() || await _index.length() > 64 * 1024) {
        return [];
      }
      final rows = jsonDecode(await _index.readAsString());
      if (rows is! List) return [];
      final seen = <String>{};
      final result = <MobileRecentDocument>[];
      for (final row in rows) {
        if (row is! Map) continue;
        final name = row['name'], key = row['copy'];
        if (name is! String ||
            !_extension.hasMatch(name) ||
            name.contains('/') ||
            name.contains('\\') ||
            name.contains('\u0000') ||
            (key != null && (key is! String || !_snapshotKey.hasMatch(key)))) {
          continue;
        }
        final entry = MobileRecentDocument._(name, key as String?);
        final path = entry.path(base);
        if (seen.add(path) &&
            await FileSystemEntity.type(path, followLinks: false) ==
                FileSystemEntityType.file) {
          result.add(entry);
          if (result.length == _limit) break;
        }
      }
      return result;
    } on FormatException {
      return [];
    }
  }

  Future<List<MobileRecentDocument>> remember(
    String path,
    String name, {
    required bool staged,
  }) async {
    final extension = _extension.firstMatch(name)?.group(0)?.toLowerCase();
    if (extension == null ||
        name.contains('/') ||
        name.contains('\\') ||
        name.contains('\u0000')) {
      return read();
    }
    final previous = await read();
    if (!staged) {
      // Also preserves whether a reopened file is a private import copy.
      final existing = previous.where((entry) => entry.path(base) == path);
      final entry = existing.firstOrNull ?? MobileRecentDocument._(name, null);
      if (entry.path(base) != path) return previous;
      return _promote(previous, entry);
    }

    final source = File(path);
    if (await source.length() > maxReferenceBytes) return previous;
    final digest = await sha256.bind(source.openRead()).first;
    final key = sha256.convert(utf8.encode('$digest\u0000$name'));
    final entry = MobileRecentDocument._(name, '$key$extension');
    return _promote(previous, entry, source: source);
  }

  Future<List<MobileRecentDocument>> _promote(
    List<MobileRecentDocument> previous,
    MobileRecentDocument entry, {
    File? source,
  }) => _write(
    [
      entry,
      for (final old in previous)
        if (old.path(base) != entry.path(base)) old,
    ].take(_limit).toList(),
    source: source,
  );

  Future<List<MobileRecentDocument>> remove(MobileRecentDocument entry) async =>
      _write([
        for (final old in await read())
          if (old.path(base) != entry.path(base)) old,
      ]);

  Future<List<MobileRecentDocument>> _write(
    List<MobileRecentDocument> entries, {
    File? source,
  }) async {
    await _copies.create(recursive: true);
    final staging = await _copies.createTemp('update-');
    try {
      if (source != null) {
        final destination = File(entries.first.path(base));
        if (!await destination.exists()) {
          final copy = await source.copy('${staging.path}/document');
          await copy.rename(destination.path);
        }
      }
      final index = await File('${staging.path}/index').writeAsString(
        jsonEncode([
          for (final entry in entries)
            {
              'name': entry.name,
              if (entry._snapshot != null) 'copy': entry._snapshot,
            },
        ]),
        flush: true,
      );
      await index.rename(_index.path);
      final keep = entries.map((entry) => entry._snapshot).toSet();
      await for (final copy in _copies.list(followLinks: false)) {
        final key = copy.uri.pathSegments.last;
        if (copy is File && _snapshotKey.hasMatch(key) && !keep.contains(key)) {
          await copy.delete();
        }
      }
      return entries;
    } finally {
      await staging.delete(recursive: true);
    }
  }
}
