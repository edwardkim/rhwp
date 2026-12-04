import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:rhwp_native_reference/rhwp_native.dart';

class MobileSearch extends StatefulWidget {
  const MobileSearch({
    super.key,
    required this.document,
    required this.navigate,
    required this.refreshEditor,
  });

  final NativeDocument document;
  final ValueChanged<int> navigate;
  final Future<void> Function() refreshEditor;

  @override
  State<MobileSearch> createState() => _MobileSearchState();
}

class _MobileSearchState extends State<MobileSearch> {
  final _query = TextEditingController();
  final _replacement = TextEditingController();
  NativeDocumentInfo? _checkpoint;
  List<Map> _matches = [];
  int _index = -1;
  bool _caseSensitive = false;
  bool _incomplete = false;
  bool _working = false;
  String? _status;

  Map<String, Object?> get _request => {
    'query': _query.text,
    'caseSensitive': _caseSensitive,
    'maxMatches': 128,
  };

  void _reset() => setState(() {
    _checkpoint = null;
    _matches = [];
    _index = -1;
    _incomplete = false;
    _status = null;
  });

  Future<void> _run(Future<void> Function() action) async {
    if (_working) return;
    setState(() {
      _working = true;
      _status = null;
    });
    try {
      final length = utf8.encode(_query.text).length;
      if (length == 0 || length > 256) {
        throw const FormatException('검색어는 UTF-8 기준 1~256바이트여야 합니다.');
      }
      final info = await widget.document.refreshInfo();
      if (!mounted) return;
      if (_checkpoint?.documentId != info.documentId ||
          _checkpoint?.revision != info.revision ||
          _checkpoint?.fontGeneration != info.fontGeneration) {
        _checkpoint = null;
        _matches = [];
        _index = -1;
        _incomplete = false;
      }
      await action();
    } catch (error) {
      if (mounted) setState(() => _status = '$error');
    } finally {
      if (mounted) setState(() => _working = false);
    }
  }

  void _checkReplyTarget(
    Map<String, Object?> reply,
    String kind,
    NativeDocumentInfo expected,
  ) {
    final target = reply['target'];
    if (reply['kind'] != kind ||
        target is! Map ||
        target['documentId'] != expected.documentId ||
        target['revision'] != expected.revision) {
      throw const FormatException('문서가 바뀌었습니다. 다시 검색해 주세요.');
    }
  }

  Future<void> _find() async {
    final expected = await widget.document.refreshInfo();
    final reply = await widget.document.request('searchText', {
      'request': _request,
    }, expected);
    _checkReplyTarget(reply, 'searchText', expected);
    final result = reply['result'];
    final matches = result is Map ? result['matches'] : null;
    if (matches is! List ||
        matches.length > 128 ||
        matches.any(
          (match) =>
              match is! Map ||
              match['selection'] is! Map ||
              match['editable'] is! bool,
        )) {
      throw const FormatException('Native 검색 결과가 올바르지 않습니다.');
    }
    if (!mounted) return;
    setState(() {
      _checkpoint = expected;
      _matches = matches.cast<Map>();
      _index = -1;
      _incomplete =
          result is Map &&
          (result['truncated'] == true || result['omittedContent'] == true);
    });
  }

  Future<void> _move(int delta) async {
    if (_checkpoint == null) await _find();
    if (!mounted || _matches.isEmpty) return;
    final expected = _checkpoint!;
    final index =
        (_index < 0 ? (delta < 0 ? _matches.length - 1 : 0) : _index + delta) %
        _matches.length;
    final match = _matches[index];
    final selection = match['selection'];
    final rects = await widget.document.request('selectionRects', {
      'selection': selection,
    }, expected);
    _checkReplyTarget(rects, 'selectionRects', expected);
    final boxes = rects['rects'];
    final first = boxes is List ? boxes.firstOrNull : null;
    final page = first is Map ? first['page'] : null;
    if (match['editable'] == true) {
      await widget.document.request('setSelection', {
        'selection': selection,
      }, expected);
      await widget.refreshEditor();
    }
    if (!mounted) return;
    if (page is int && page >= 0 && page < expected.pageCount) {
      widget.navigate(page);
    }
    setState(() => _index = index);
  }

  Future<void> _replace({required bool all}) async {
    final expected = _checkpoint;
    if (all) {
      final observed = await widget.document.refreshInfo();
      final result = await widget.document.request('replaceAllMatches', {
        'request': _request,
        'text': _replacement.text,
      }, observed);
      _checkReplyTarget(result, 'replaceAllMatches', observed);
      final count = (result['result'] as Map?)?['replacedCount'];
      if (count is! int || count < 0 || count > 128) {
        throw const FormatException('Native 바꾸기 결과가 올바르지 않습니다.');
      }
      _status = '$count개 항목을 바꿨습니다.';
    } else {
      if (expected == null ||
          _index < 0 ||
          _matches[_index]['editable'] != true) {
        return;
      }
      await widget.document.request('replaceRange', {
        'selection': _matches[_index]['selection'],
        'text': _replacement.text,
      }, expected);
    }
    await widget.refreshEditor();
    await _find();
    if (!all) await _move(1);
  }

  @override
  Widget build(BuildContext context) => SingleChildScrollView(
    padding: EdgeInsets.fromLTRB(
      16,
      12,
      16,
      MediaQuery.viewInsetsOf(context).bottom + 16,
    ),
    child: Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        TextField(
          controller: _query,
          enabled: !_working,
          decoration: const InputDecoration(labelText: '찾을 내용'),
          onChanged: (_) => _reset(),
          onSubmitted: (_) => _run(() async {
            await _find();
            await _move(1);
          }),
        ),
        TextField(
          controller: _replacement,
          enabled: !_working,
          decoration: const InputDecoration(labelText: '바꿀 내용'),
        ),
        CheckboxListTile(
          title: const Text('대소문자 구분'),
          value: _caseSensitive,
          onChanged: _working
              ? null
              : (value) {
                  _caseSensitive = value == true;
                  _reset();
                },
        ),
        Wrap(
          spacing: 8,
          children: [
            FilledButton(
              onPressed: _working
                  ? null
                  : () => _run(() async {
                      await _find();
                      await _move(1);
                    }),
              child: const Text('찾기'),
            ),
            TextButton(
              onPressed: _working ? null : () => _run(() => _move(-1)),
              child: const Text('이전'),
            ),
            TextButton(
              onPressed: _working ? null : () => _run(() => _move(1)),
              child: const Text('다음'),
            ),
            TextButton(
              onPressed:
                  _working || _index < 0 || _matches[_index]['editable'] != true
                  ? null
                  : () => _run(() => _replace(all: false)),
              child: const Text('현재 항목 바꾸기'),
            ),
            if (widget.document.transport.capabilities['replaceAllMatches'] ==
                true)
              TextButton(
                onPressed: _working
                    ? null
                    : () => _run(() => _replace(all: true)),
                child: const Text('모두 바꾸기'),
              ),
          ],
        ),
        if (_status != null) Text(_status!),
        if (_checkpoint != null)
          Text(
            '${_index + 1} / ${_matches.length}${_incomplete ? ' · 검색 범위 일부' : ''}',
          ),
        if (_index >= 0 && _matches[_index]['editable'] != true)
          const Text('읽기 전용 항목'),
      ],
    ),
  );

  @override
  void dispose() {
    _query.dispose();
    _replacement.dispose();
    super.dispose();
  }
}
