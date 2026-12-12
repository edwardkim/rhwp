import 'dart:async';
import 'dart:convert';
import 'dart:io';
import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:flutter/services.dart'
    show MissingPluginException, PlatformException;
import 'package:rhwp_native_reference/rhwp_native_flutter.dart';

import 'mobile_about.dart';
import 'mobile_document_chrome.dart';
import 'mobile_documents.dart';
import 'mobile_header_footer.dart';
import 'mobile_markup.dart';
import 'mobile_object_inspector.dart';
import 'mobile_object_properties.dart';
import 'mobile_recents.dart';
import 'mobile_references.dart';
import 'mobile_search.dart';
import 'mobile_settings.dart';
import 'mobile_tablet_toolbar.dart';
import 'mobile_tools.dart';

void main() {
  registerRhwpLicense();
  runApp(const MobileApp());
}

class MobileApp extends StatefulWidget {
  const MobileApp({
    super.key,
    this.connect = NativeOwnerTransport.connectBundled,
    this.documents = const MobileDocuments(),
  });

  final Future<NativeWorkerTransport> Function() connect;
  final MobileDocuments documents;

  @override
  State<MobileApp> createState() => _MobileAppState();
}

class _MobileAppState extends State<MobileApp> {
  late final MobilePreferences preferences;

  @override
  void initState() {
    super.initState();
    preferences = MobilePreferences(widget.documents);
    unawaited(preferences.load());
  }

  @override
  Widget build(BuildContext context) => ListenableBuilder(
    listenable: preferences,
    builder: (context, _) => MaterialApp(
      title: 'RHWP',
      darkTheme: ThemeData.dark(useMaterial3: true),
      themeMode: preferences.theme,
      home: _MobileEditor(
        connect: widget.connect,
        documents: widget.documents,
        preferences: preferences,
      ),
    ),
  );

  @override
  void dispose() {
    preferences.dispose();
    super.dispose();
  }
}

enum _FileAction {
  newDocument,
  open,
  library,
  recent,
  save,
  saveAs,
  exportCopy,
  pdf,
  print,
  markup,
  close,
}

enum _AppAction { settings, about }

enum _ViewAction { fitWidth, fitPage, actualSize, readPage }

enum _Activity { documentOperation, choosingPage, objectProperties }

typedef _ObjectCell = ({int page, Map<String, Object?> position});

enum _EditAction {
  undo,
  redo,
  selectAll,
  copy,
  cut,
  paste,
  format,
  paragraphStyle,
  pageSetup,
  pageColumns,
  pageBreak,
  columnBreak,
  hyperlink,
  bookmark,
  footnote,
  header,
  footer,
  table,
  symbol,
  equation,
  shape,
  insertPicture,
  objectProperties,
  resizePicture,
  resizeTable,
}

class _MobileEditor extends StatefulWidget {
  const _MobileEditor({
    required this.connect,
    required this.documents,
    required this.preferences,
  });

  final MobilePreferences preferences;

  final Future<NativeWorkerTransport> Function() connect;
  final MobileDocuments documents;

  @override
  State<_MobileEditor> createState() => _MobileEditorState();
}

class _MobileEditorState extends State<_MobileEditor>
    with WidgetsBindingObserver {
  final _pages = NativePagedViewportController();
  final _objectInspector = MobileObjectInspectorController();
  NativeDocumentInfo? _objectInspectorSource;
  ({NativeDocumentInfo source, MobilePicturePoint? point, _ObjectCell? cell})?
  _queuedObjectInspector;
  NativeDocumentLifecycle? _lifecycle;
  NativeEditorController? _editor;
  StreamSubscription<NativeDocumentInfo>? _changes;
  Timer? _recoveryTimer;
  (int, int)? _scheduledRevision;
  bool _writingRecovery = false;
  String? _activeRecovery;
  List<File> _recoveries = [];
  List<MobileRecentDocument>? _recents;
  String? _title;
  String _format = 'hwpx';
  ({String name, String format})? _saveAsRequest;
  String? _failure;
  _Activity? _activity;
  bool _activationPending = false;
  int? _paintedDocument;
  int _currentPage = 0;
  bool _chromeHidden = false, _keepChromeShown = false;
  double _chromeTravel = 0;
  NativeDocumentViewport? _displayedLayout;
  ({NativeDocumentInfo source, MobilePicturePoint point})? _lastPagePoint;

  bool get _busy => _activity != null;
  NativeDocument? get _document => _lifecycle?.document;

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);
    widget.documents.watchOpenRequests(_fileAvailable);
    WidgetsBinding.instance.addPostFrameCallback((_) => _fileAvailable());
    unawaited(_listRecoveries());
    unawaited(_loadRecent());
  }

  Future<void> _run(
    Future<void> Function() action, {
    _Activity activity = _Activity.documentOperation,
  }) async {
    if (!mounted || _busy) return;
    setState(() {
      _activity = activity;
      _failure = null;
    });
    try {
      await action();
    } catch (error) {
      if (mounted) {
        setState(
          () => _failure = error is NativeFileChanged
              ? '원래 파일의 내용이 바뀌었습니다. 편집본을 다른 이름으로 저장할 수 있습니다.'
              : '$error',
        );
      }
    } finally {
      if (mounted) {
        _objectInspectorSource = null;
        _objectInspector.end();
        setState(() => _activity = null);
        _scheduleRecovery();
        if (_activationPending) {
          _queuedObjectInspector = null;
          scheduleMicrotask(_fileAvailable);
        } else {
          _openQueuedObjectInspector();
        }
      }
    }
  }

  Future<NativeDocumentLifecycle> _connect() async {
    final existing = _lifecycle;
    if (existing != null) return existing;
    final document = await NativeDocument.connect(await widget.connect());
    try {
      if (!mounted) throw const NativeDisposedException();
      final lifecycle = NativeDocumentLifecycle(
        document: document,
        files: NativeFileStore(document),
        settleInput: _settleInput,
        confirmUnsaved: (_) => _confirmUnsaved(),
        saveCheckpoint: _publish,
      );
      (int, int, bool)? controls;
      _changes = document.changes.listen((info) {
        if (!mounted) return;
        final inspectorSource = _objectInspectorSource;
        final current = document.info;
        if (inspectorSource != null &&
            (!_sameObjectSource(inspectorSource, current) ||
                jsonEncode(inspectorSource.selection) !=
                    jsonEncode(current?.selection))) {
          _objectInspector.invalidate();
        }
        final next = (info.documentId, info.pageCount, info.isDirty);
        if (next != controls) {
          controls = next;
          setState(() {});
        }
        _scheduleRecovery();
      });
      return _lifecycle = lifecycle;
    } catch (_) {
      await document.dispose();
      rethrow;
    }
  }

  Future<void> _settleInput() async {
    final editor = _editor;
    final focus = FocusManager.instance;
    focus.primaryFocus?.unfocus();
    focus.applyFocusChangesIfNeeded();
    await editor?.focusLost();
  }

  Future<NativeUnsavedDecision> _confirmUnsaved() async {
    if (!mounted) return NativeUnsavedDecision.cancel;
    return await showDialog<NativeUnsavedDecision>(
          context: context,
          builder: (context) => AlertDialog(
            title: const Text('변경 사항을 저장하시겠습니까?'),
            actions: [
              TextButton(
                onPressed: () =>
                    Navigator.pop(context, NativeUnsavedDecision.cancel),
                child: const Text('취소'),
              ),
              TextButton(
                onPressed: () =>
                    Navigator.pop(context, NativeUnsavedDecision.discard),
                child: const Text('버리기'),
              ),
              FilledButton(
                onPressed: () =>
                    Navigator.pop(context, NativeUnsavedDecision.save),
                child: const Text('저장'),
              ),
            ],
          ),
        ) ??
        NativeUnsavedDecision.cancel;
  }

  Future<bool> _approveLoss(Map<String, Object?> report) async {
    if (!mounted) return false;
    final losses =
        (report['losses'] as List?)?.whereType<Map>().take(50) ?? const [];
    return await showDialog<bool>(
          context: context,
          builder: (context) => AlertDialog(
            title: const Text('일부 내용이 저장 형식에 보존되지 않습니다.'),
            content: SingleChildScrollView(
              child: Column(
                mainAxisSize: MainAxisSize.min,
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text('${report['count']}개 항목에 변환 손실이 있습니다.'),
                  for (final loss in losses)
                    ListTile(
                      contentPadding: EdgeInsets.zero,
                      title: Text('${loss['path']} · ${loss['code']}'),
                      subtitle: Text('${loss['reason']}'),
                    ),
                ],
              ),
            ),
            actions: [
              TextButton(
                onPressed: () => Navigator.pop(context, false),
                child: const Text('취소'),
              ),
              FilledButton(
                onPressed: () => Navigator.pop(context, true),
                child: const Text('계속 저장'),
              ),
            ],
          ),
        ) ??
        false;
  }

  Future<NativeSaveResult?> _publish(NativeDocumentInfo checkpoint) async {
    final request = _saveAsRequest;
    final result = await widget.documents.saveToLibrary(
      files: _lifecycle!.files,
      checkpoint: checkpoint,
      name: request?.name ?? _title ?? '새 문서',
      format: request?.format ?? _format,
      approveLoss: _approveLoss,
      asNew: request != null,
    );
    if (!result.cancelled && result.path != null) {
      _title = File(result.path!).uri.pathSegments.last;
      _format = _title!.toLowerCase().endsWith('.hwp') ? 'hwp' : 'hwpx';
      await _rememberRecent(result.path!, _title!, staged: false);
      if (!result.info.isDirty) await _forgetRecovery();
    }
    return result;
  }

  Future<void> _newDocument() async {
    final lifecycle = await _connect();
    if (lifecycle.document.info == null) {
      await lifecycle.document.newDocument();
    } else if (!await lifecycle.newDocument()) {
      return;
    }
    await _forgetRecovery();
    _show('새 문서.hwpx', 'hwpx');
  }

  Future<void> _openDocument() async {
    await _settleInput();
    final picked = await widget.documents.pick();
    if (picked == null) return;
    await _openFile(picked, staged: true);
  }

  void _fileAvailable() {
    if (!mounted) return;
    _activationPending = _busy;
    if (_busy) return;
    unawaited(
      _run(() async {
        try {
          final picked = await widget.documents.takePending();
          if (picked != null) await _openFile(picked, staged: true);
        } on MissingPluginException {
          // Portable smoke uses the Flutter editor without platform file pickers.
        }
      }),
    );
  }

  Future<void> _openFile(
    ({String path, String name}) picked, {
    required bool staged,
  }) async {
    try {
      if (!mounted) return;
      final lifecycle = await _connect();
      if (lifecycle.document.info == null) {
        await lifecycle.files.openPath(picked.path);
      } else if (!await lifecycle.openPath(picked.path)) {
        return;
      }
      await _forgetRecovery();
      _show(
        picked.name,
        picked.name.toLowerCase().endsWith('.hwp') ? 'hwp' : 'hwpx',
      );
      await _rememberRecent(picked.path, picked.name, staged: staged);
    } finally {
      if (staged) await _removePrivateFile(picked.path);
    }
  }

  Future<MobileRecentDocuments> _recentStore() async =>
      MobileRecentDocuments(await widget.documents.dataDirectory());

  Future<void> _loadRecent() async {
    try {
      final entries = await (await _recentStore()).read();
      if (mounted && _recents == null) setState(() => _recents = entries);
    } on MissingPluginException {
      // Portable hosts can run without platform storage.
    } on FormatException {
      // A provider can return no usable app storage path.
    } on PlatformException {
      // History can be unavailable independently of the document.
    } on FileSystemException {
      // History is optional when app storage is unavailable.
    }
  }

  Future<void> _rememberRecent(
    String path,
    String name, {
    required bool staged,
  }) async {
    try {
      final entries = await (await _recentStore()).remember(
        path,
        name,
        staged: staged,
      );
      if (mounted) setState(() => _recents = entries);
    } on MissingPluginException {
      // Portable hosts can run without platform storage.
    } on FormatException {
      // A provider can return no usable app storage path.
    } on PlatformException {
      // History can be unavailable independently of the document.
    } on FileSystemException {
      // The document operation has already succeeded.
    }
  }

  Future<void> _openRecent(MobileRecentDocument entry) async {
    final path = entry.path(await widget.documents.dataDirectory());
    if (await FileSystemEntity.type(path, followLinks: false) !=
        FileSystemEntityType.file) {
      await _removeRecent(entry);
      if (mounted) {
        ScaffoldMessenger.of(context)
            .showSnackBar(const SnackBar(content: Text('문서를 찾을 수 없습니다.')));
      }
      return;
    }
    await _openFile((path: path, name: entry.name), staged: false);
  }

  Future<void> _removeRecent(MobileRecentDocument entry) async {
    final entries = await (await _recentStore()).remove(entry);
    if (mounted) setState(() => _recents = entries);
  }

  Widget _recentTile(MobileRecentDocument entry, {VoidCallback? select}) =>
      ListTile(
        leading: const Icon(Icons.description_outlined),
        title: Text(entry.name, maxLines: 2, overflow: TextOverflow.ellipsis),
        subtitle: Text(entry.imported ? '가져온 사본' : '내 문서'),
        onTap: select ?? (_busy ? null : () => _run(() => _openRecent(entry))),
        trailing: select != null
            ? null
            : IconButton(
                tooltip: '최근 문서에서 제거',
                onPressed: _busy
                    ? null
                    : () => _run(() => _removeRecent(entry)),
                icon: const Icon(Icons.close),
              ),
      );

  Future<void> _chooseRecent() async {
    final entries = await (await _recentStore()).read();
    if (!mounted) return;
    final selected = await showDialog<MobileRecentDocument>(
      context: context,
      builder: (context) => AlertDialog(
        title: const Text('최근 문서'),
        content: entries.isEmpty
            ? const Text('최근 문서가 없습니다.')
            : SizedBox(
                width: 480,
                height: MediaQuery.sizeOf(context).height * .45,
                child: ListView(
                  children: [
                    for (final entry in entries)
                      _recentTile(
                        entry,
                        select: () => Navigator.pop(context, entry),
                      ),
                  ],
                ),
              ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(context),
            child: const Text('닫기'),
          ),
        ],
      ),
    );
    if (selected != null) await _openRecent(selected);
  }

  Future<void> _openLibrary() async {
    await _settleInput();
    final files = await widget.documents.listLibrary();
    if (!mounted) return;
    final selected = await showDialog<File>(
      context: context,
      builder: (context) => AlertDialog(
        title: const Text('내 문서'),
        content: files.isEmpty
            ? const Text('저장한 문서가 없습니다.')
            : SizedBox(
                width: 480,
                height: MediaQuery.sizeOf(context).height * .45,
                child: ListView.builder(
                  itemCount: files.length,
                  itemBuilder: (context, index) {
                    final file = files[index];
                    return ListTile(
                      leading: const Icon(Icons.description_outlined),
                      title: Text(file.uri.pathSegments.last),
                      onTap: () => Navigator.pop(context, file),
                    );
                  },
                ),
              ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(context),
            child: const Text('닫기'),
          ),
        ],
      ),
    );
    if (selected != null) {
      await _openFile((
        path: selected.path,
        name: selected.uri.pathSegments.last,
      ), staged: false);
    }
  }

  Future<void> _saveAs({required bool exporting}) async {
    final document = _document;
    if (!mounted || document == null) return;
    await _settleInput();
    await _lifecycle?.files.whenIdle;
    final checkpoint = await document.refreshInfo();
    if (!mounted) return;
    var name = mobileDocumentBaseName(_title ?? '새 문서');
    var format = _format;
    final accepted = await showDialog<bool>(
      context: context,
      builder: (context) => StatefulBuilder(
        builder: (context, update) => AlertDialog(
          title: Text(exporting ? '사본 내보내기' : '다른 이름으로 저장'),
          content: SingleChildScrollView(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                TextFormField(
                  initialValue: name,
                  decoration: const InputDecoration(labelText: '파일 이름'),
                  onChanged: (value) => name = value,
                ),
                const SizedBox(height: 16),
                SegmentedButton<String>(
                  segments: const [
                    ButtonSegment(value: 'hwpx', label: Text('HWPX')),
                    ButtonSegment(value: 'hwp', label: Text('HWP')),
                  ],
                  selected: {format},
                  onSelectionChanged: (selected) =>
                      update(() => format = selected.single),
                ),
              ],
            ),
          ),
          actions: [
            TextButton(
              onPressed: () => Navigator.pop(context),
              child: const Text('취소'),
            ),
            FilledButton(
              onPressed: () => Navigator.pop(context, true),
              child: Text(exporting ? '내보내기' : '저장'),
            ),
          ],
        ),
      ),
    );
    if (accepted != true || !mounted) return;
    if (exporting) {
      await exportMobileDocument(
        document: document,
        checkpoint: checkpoint,
        documents: widget.documents,
        name: '${mobileDocumentBaseName(name)}.$format',
        format: format,
        approveLoss: _approveLoss,
      );
      return;
    }
    _saveAsRequest = (name: name, format: format);
    try {
      await _lifecycle?.save();
    } finally {
      _saveAsRequest = null;
    }
  }

  Future<void> _outputPdf({required bool printing}) async {
    final document = _document;
    if (document == null) return;
    await _settleInput();
    final info = await document.refreshInfo();
    final max = document.transport.capabilities['maxLivePdfPages'] as int? ?? 0;
    if (!mounted || info.pageCount < 1 || max < 1) return;
    final current = _currentPage.clamp(0, info.pageCount - 1);
    final maxPages = info.pageCount.clamp(1, max);
    final range = await requestDocumentFields(
      context,
      printing ? '인쇄할 쪽' : 'PDF로 저장할 쪽',
      [
        (
          key: 'first',
          label: '시작 쪽 (1~${info.pageCount})',
          initial: '${info.pageCount <= max ? 1 : current + 1}',
          numeric: true,
        ),
        (
          key: 'last',
          label: '마지막 쪽 (최대 $maxPages쪽까지 출력)',
          initial: '${info.pageCount <= max ? info.pageCount : current + 1}',
          numeric: true,
        ),
      ],
    );
    if (range == null) return;
    final first = int.tryParse(range['first']!),
        last = int.tryParse(range['last']!);
    if (first == null ||
        last == null ||
        first < 1 ||
        last < first ||
        last > info.pageCount ||
        last - first + 1 > maxPages) {
      throw const FormatException('출력할 쪽 범위를 확인해 주세요.');
    }
    final count = last - first + 1;
    final bytes = await document.exportPdf(
      firstPage: first - 1,
      pageCount: count,
    );
    final base = mobileDocumentBaseName(_title ?? '문서');
    await widget.documents.exportBytes(
      bytes,
      '$base.pdf',
      'pdf',
      printPages: printing ? count : null,
    );
  }

  Future<void> _close() async {
    final lifecycle = _lifecycle;
    if (lifecycle == null || !await lifecycle.close()) return;
    await _forgetRecovery();
    await _changes?.cancel();
    _changes = null;
    lifecycle.dispose();
    _lifecycle = null;
    _editor = null;
    _title = null;
    _paintedDocument = null;
  }

  void _show(String name, String format) {
    if (!mounted) return;
    setState(() {
      _title = name;
      _format = format;
      if (_paintedDocument != _document?.info?.documentId) {
        _displayedLayout = null;
        _currentPage = 0;
        _chromeHidden = false;
        _keepChromeShown = false;
        _chromeTravel = 0;
      }
      _lastPagePoint = null;
    });
  }

  (bool, int) _recoveryPolicy = (true, 1);

  @override
  void didUpdateWidget(_MobileEditor oldWidget) {
    super.didUpdateWidget(oldWidget);
    final policy = (
      widget.preferences.recoveryEnabled,
      widget.preferences.idleSeconds,
    );
    if (policy != _recoveryPolicy) {
      _recoveryPolicy = policy;
      _recoveryTimer?.cancel();
      _scheduledRevision = null;
      _scheduleRecovery();
    }
  }

  void _scheduleRecovery() {
    final info = _document?.info;
    if (!widget.preferences.recoveryEnabled ||
        _busy ||
        _writingRecovery ||
        info == null ||
        !info.isDirty ||
        info.compositionId != null) {
      return;
    }
    final revision = (info.documentId, info.revision);
    if (_scheduledRevision == revision) return;
    _scheduledRevision = revision;
    _recoveryTimer?.cancel();
    _recoveryTimer = Timer(
      Duration(seconds: widget.preferences.idleSeconds),
      _checkpointRecovery,
    );
  }

  Future<Directory> _recoveryDirectory() async {
    final base = await widget.documents.dataDirectory();
    return Directory('${base.path}${Platform.pathSeparator}rhwp-recovery');
  }

  Future<void> _checkpointRecovery() async {
    _recoveryTimer?.cancel();
    _scheduledRevision = null;
    final lifecycle = _lifecycle;
    final info = lifecycle?.document.info;
    if (!mounted ||
        !widget.preferences.recoveryEnabled ||
        _busy ||
        _writingRecovery ||
        lifecycle == null ||
        lifecycle.files.isBusy ||
        info == null ||
        !info.isDirty ||
        info.compositionId != null) {
      return;
    }
    final revision = (info.documentId, info.revision);
    _writingRecovery = true;
    try {
      final directory = await _recoveryDirectory();
      if (!mounted ||
          !widget.preferences.recoveryEnabled ||
          _busy ||
          !identical(lifecycle, _lifecycle)) {
        return;
      }
      final path = await lifecycle.files.writeRecovery(
        directory.path,
        lossless: true,
        requireSettled: true,
        privatePublication: true,
      );
      if (lifecycle.document.info?.compositionId == null) {
        _scheduledRevision = revision;
      }
      if (path != null) {
        final previous = _activeRecovery;
        _activeRecovery = path;
        if (previous != null && previous != path) {
          await _removeRecovery(previous);
        }
      }
    } on MissingPluginException {
      // Portable smoke exercises the editor without a platform document host.
    } on NativeCallException catch (error) {
      if (error.code != 'compositionActive' && mounted) {
        setState(() => _failure = '복구 저장: $error');
      }
    } catch (error) {
      if (mounted) setState(() => _failure = '복구 저장: $error');
    } finally {
      _writingRecovery = false;
      final latest = _document?.info;
      if (mounted &&
          latest != null &&
          (latest.documentId, latest.revision) != revision) {
        _scheduleRecovery();
      }
    }
  }

  Future<void> _listRecoveries() async {
    try {
      final directory = await _recoveryDirectory();
      final found = <(DateTime, File)>[];
      await for (final entry in NativeFileStore.recoveryFiles(directory.path)) {
        found.add(((await entry.stat()).modified, entry));
      }
      found.sort((left, right) => right.$1.compareTo(left.$1));
      if (mounted) {
        setState(() => _recoveries = found.map((row) => row.$2).toList());
      }
    } on MissingPluginException {
      // Portable smoke exercises the editor without a platform document host.
    } catch (error) {
      if (mounted) setState(() => _failure = '복구 목록: $error');
    }
  }

  Future<void> _restoreRecovery() async {
    if (_recoveries.isEmpty) return;
    final path = _recoveries.first.path;
    final lifecycle = await _connect();
    if (lifecycle.document.info == null) {
      await lifecycle.files.openRecovery(path);
    } else if (!await lifecycle.openPath(path, recovery: true)) {
      return;
    }
    await _forgetRecovery();
    _activeRecovery = path;
    _show('복구 문서.hwpx', 'hwpx');
  }

  Future<void> _forgetRecovery() async {
    final path = _activeRecovery;
    _activeRecovery = null;
    if (path == null) return;
    await _removeRecovery(path);
    if (mounted) {
      setState(() => _recoveries.removeWhere((file) => file.path == path));
    }
  }

  Future<void> _removeRecovery(String path) async {
    try {
      await NativeFileStore.removeRecovery(path);
    } on FileSystemException {
      // Keep the current checkpoint even if an old private copy needs cleanup.
    }
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    if (state == AppLifecycleState.paused ||
        state == AppLifecycleState.detached) {
      unawaited(_checkpointRecovery());
    }
  }

  Future<void> _fileAction(_FileAction action) => _run(() async {
    switch (action) {
      case _FileAction.newDocument:
        await _newDocument();
      case _FileAction.open:
        await _openDocument();
      case _FileAction.recent:
        await _chooseRecent();
      case _FileAction.library:
        await _openLibrary();
      case _FileAction.save:
        await _lifecycle?.save();
      case _FileAction.saveAs:
      case _FileAction.exportCopy:
        await _saveAs(exporting: action == _FileAction.exportCopy);
      case _FileAction.pdf:
      case _FileAction.print:
        await _outputPdf(printing: action == _FileAction.print);
      case _FileAction.markup:
        final document = _document;
        if (document == null) return;
        await _settleInput();
        if (!mounted || !identical(_document, document)) return;
        await exportMobileMarkup(
          context,
          document,
          widget.documents,
          _title ?? '문서',
        );
      case _FileAction.close:
        await _close();
        await _listRecoveries();
    }
  });

  Future<void> _editAction(
    _EditAction action, {
    _ObjectCell? cell,
    bool showHint = true,
  }) => _run(
    () async {
      final document = _document;
      if (document == null) return;
      final editor = _editor;
      switch (action) {
        case _EditAction.objectProperties:
          await _inspectObject(cell: cell, showHint: showHint);
        case _EditAction.undo:
        case _EditAction.redo:
        case _EditAction.selectAll:
          await editor?.command(action.name);
        case _EditAction.copy:
          await editor?.copy();
        case _EditAction.cut:
          await editor?.copy(cut: true);
        case _EditAction.paste:
          await editor?.paste();
        case _EditAction.format:
        case _EditAction.paragraphStyle:
        case _EditAction.pageSetup:
        case _EditAction.pageColumns:
        case _EditAction.pageBreak:
        case _EditAction.columnBreak:
        case _EditAction.hyperlink:
        case _EditAction.bookmark:
        case _EditAction.footnote:
        case _EditAction.header:
        case _EditAction.footer:
        case _EditAction.table:
        case _EditAction.symbol:
        case _EditAction.equation:
        case _EditAction.shape:
        case _EditAction.insertPicture:
        case _EditAction.resizePicture:
        case _EditAction.resizeTable:
          await _settleInput();
          if (!mounted) return;
          final beforeDialog = document.info;
          switch (action) {
            case _EditAction.format:
              await formatMobileSelection(
                context,
                document,
                recentFonts: widget.preferences.recentFonts,
                onFontApplied: widget.preferences.useFont,
              );
            case _EditAction.paragraphStyle:
              await applyMobileParagraphStyle(context, document);
            case _EditAction.pageSetup:
              await setMobilePageSetup(context, document, _currentPage);
            case _EditAction.pageColumns:
              await setMobilePageColumns(context, document, _currentPage);
            case _EditAction.pageBreak:
            case _EditAction.columnBreak:
              await insertMobileLayoutBreak(
                document,
                column: action == _EditAction.columnBreak,
              );
            case _EditAction.hyperlink:
            case _EditAction.bookmark:
            case _EditAction.footnote:
              await insertMobileReference(
                context,
                document,
                MobileReference.values.byName(action.name),
              );
            case _EditAction.header:
            case _EditAction.footer:
              await editMobileHeaderFooter(
                context,
                document,
                page: _currentPage,
                isHeader: action == _EditAction.header,
              );
            case _EditAction.insertPicture:
              await insertMobilePicture(context, document, widget.documents);
            case _EditAction.resizeTable:
              await editMobileTable(
                context,
                document,
                page: _currentPage,
                inspector: _inspectorFor(beforeDialog),
              );
            case _EditAction.resizePicture:
              final point = _currentObjectPoint(document.info);
              if (point == null) {
                throw const FormatException('크기를 바꿀 그림을 먼저 눌러 주세요.');
              }
              await editMobilePicture(
                context,
                document,
                point,
                documents: widget.documents,
                inspector: _inspectorFor(beforeDialog),
              );
            default:
              await insertMobileObject(
                context,
                document,
                action.name,
                connectPreview: widget.connect,
              );
          }
          final inspected =
              action == _EditAction.resizePicture ||
              action == _EditAction.resizeTable;
          if (!inspected ||
              beforeDialog == null ||
              !_sameObjectSource(beforeDialog, document.info)) {
            await _editor?.refresh();
          }
      }
    },
    activity: switch (action) {
      _EditAction.objectProperties ||
      _EditAction.resizePicture ||
      _EditAction.resizeTable => _Activity.objectProperties,
      _ => _Activity.documentOperation,
    },
  );

  Future<void> _search() => _run(() async {
    final document = _document;
    if (document == null) return;
    await _settleInput();
    if (!mounted) return;
    await showModalBottomSheet<void>(
      context: context,
      useSafeArea: true,
      isScrollControlled: true,
      builder: (context) => MobileSearch(
        document: document,
        navigate: _navigate,
        refreshEditor: () async {
          await _editor?.refresh();
        },
      ),
    );
  });

  Future<void> _jumpToPage(NativeDocumentInfo info) => _run(() async {
    await _settleInput();
    if (!mounted) return;
    final result = await requestDocumentFields(context, '쪽 이동', [
      (
        key: 'page',
        label: '쪽 번호 (1~${info.pageCount})',
        initial: '${_currentPage + 1}',
        numeric: true,
      ),
    ]);
    if (result == null) return;
    final page = int.tryParse(result['page']!);
    if (page == null || page < 1 || page > info.pageCount) {
      throw const FormatException('문서에 있는 쪽 번호를 입력해 주세요.');
    }
    _navigate(page - 1);
  }, activity: _Activity.choosingPage);

  void _viewAction(_ViewAction action) {
    final document = _document;
    if (document == null) return;
    if (action == _ViewAction.readPage) {
      unawaited(
        _run(() async {
          await _settleInput();
          if (mounted) await readMobilePage(context, document, _currentPage);
        }),
      );
      return;
    }
    final layout = _displayedLayout;
    final page = _currentPage;
    if (layout == null ||
        page >= layout.pages.length ||
        page >= _pages.pageCount ||
        !layout.hasExactPageSize(page)) {
      return;
    }
    final size = layout.pages[page];
    final baseScale = layout.scale / layout.zoom;
    final scale = switch (action) {
      _ViewAction.fitWidth => layout.viewport.width / size.width,
      _ViewAction.fitPage => math.min(
        layout.viewport.width / size.width,
        layout.viewport.height / size.height,
      ),
      _ViewAction.actualSize || _ViewAction.readPage => 1.0,
    };
    _pages.setZoom((scale / baseScale).clamp(.25, 4));
    _navigate(page);
  }

  void _navigate(int page) {
    final count = _document?.info?.pageCount ?? 0;
    if (page < 0 || page >= count) return;
    if (_pages.pageCount == 0 || page < _pages.pageCount) {
      _lastPagePoint = null;
      _pages.jumpToPage(page);
      setState(() {});
    }
  }

  void _toolbarAction(MobileToolbarAction action) {
    switch (action) {
      case MobileToolbarAction.newDocument:
        unawaited(_fileAction(_FileAction.newDocument));
      case MobileToolbarAction.open:
        unawaited(_fileAction(_FileAction.open));
      case MobileToolbarAction.save:
        unawaited(_fileAction(_FileAction.save));
      case MobileToolbarAction.saveAs:
        unawaited(_fileAction(_FileAction.saveAs));
      case MobileToolbarAction.pdf:
        unawaited(_fileAction(_FileAction.pdf));
      case MobileToolbarAction.print:
        unawaited(_fileAction(_FileAction.print));
      case MobileToolbarAction.markup:
        unawaited(_fileAction(_FileAction.markup));
      case MobileToolbarAction.undo:
        unawaited(_editAction(_EditAction.undo));
      case MobileToolbarAction.redo:
        unawaited(_editAction(_EditAction.redo));
      case MobileToolbarAction.cut:
        unawaited(_editAction(_EditAction.cut));
      case MobileToolbarAction.copy:
        unawaited(_editAction(_EditAction.copy));
      case MobileToolbarAction.paste:
        unawaited(_editAction(_EditAction.paste));
      case MobileToolbarAction.selectAll:
        unawaited(_editAction(_EditAction.selectAll));
      case MobileToolbarAction.find:
        unawaited(_search());
      case MobileToolbarAction.paragraphStyle:
        unawaited(_editAction(_EditAction.paragraphStyle));
      case MobileToolbarAction.table:
        unawaited(_editAction(_EditAction.table));
      case MobileToolbarAction.symbol:
        unawaited(_editAction(_EditAction.symbol));
      case MobileToolbarAction.equation:
        unawaited(_editAction(_EditAction.equation));
      case MobileToolbarAction.shape:
        unawaited(_editAction(_EditAction.shape));
      case MobileToolbarAction.insertPicture:
        unawaited(_editAction(_EditAction.insertPicture));
      case MobileToolbarAction.objectProperties:
        unawaited(_editAction(_EditAction.objectProperties));
      case MobileToolbarAction.resizeTable:
        unawaited(_editAction(_EditAction.resizeTable));
      case MobileToolbarAction.resizePicture:
        unawaited(_editAction(_EditAction.resizePicture));
      case MobileToolbarAction.previousPage:
        _navigate(_currentPage - 1);
      case MobileToolbarAction.nextPage:
        _navigate(_currentPage + 1);
      case MobileToolbarAction.zoomOut:
        _pages.setZoom((_pages.zoom / 1.25).clamp(.25, 4));
      case MobileToolbarAction.zoomIn:
        _pages.setZoom((_pages.zoom * 1.25).clamp(.25, 4));
      case MobileToolbarAction.fitWidth:
        _viewAction(_ViewAction.fitWidth);
      case MobileToolbarAction.fitPage:
        _viewAction(_ViewAction.fitPage);
      case MobileToolbarAction.actualSize:
        _viewAction(_ViewAction.actualSize);
      case MobileToolbarAction.pageSetup:
        unawaited(_editAction(_EditAction.pageSetup));
      case MobileToolbarAction.pageColumns:
        unawaited(_editAction(_EditAction.pageColumns));
      case MobileToolbarAction.pageBreak:
        unawaited(_editAction(_EditAction.pageBreak));
      case MobileToolbarAction.columnBreak:
        unawaited(_editAction(_EditAction.columnBreak));
      case MobileToolbarAction.hyperlink:
        unawaited(_editAction(_EditAction.hyperlink));
      case MobileToolbarAction.bookmark:
        unawaited(_editAction(_EditAction.bookmark));
      case MobileToolbarAction.footnote:
        unawaited(_editAction(_EditAction.footnote));
      case MobileToolbarAction.header:
        unawaited(_editAction(_EditAction.header));
      case MobileToolbarAction.footer:
        unawaited(_editAction(_EditAction.footer));
      case MobileToolbarAction.readPage:
        _viewAction(_ViewAction.readPage);
      case MobileToolbarAction.bold:
      case MobileToolbarAction.italic:
      case MobileToolbarAction.underline:
      case MobileToolbarAction.strikethrough:
      case MobileToolbarAction.fontName:
      case MobileToolbarAction.fontSize:
      case MobileToolbarAction.characterSlots:
      case MobileToolbarAction.textColor:
      case MobileToolbarAction.highlight:
      case MobileToolbarAction.paragraphAlignment:
        unawaited(
          _run(() async {
            final document = _document;
            if (document == null) return;
            await _editor?.focusLost();
            if (!mounted) return;
            await formatMobileSelection(
              context,
              document,
              recentFonts: widget.preferences.recentFonts,
              onFontApplied: widget.preferences.useFont,
              requestedOption: action.formatOption!,
            );
            await _editor?.refresh();
          }),
        );
    }
  }

  void _rememberPagePoint(int page, double x, double y) {
    _queuedObjectInspector = null;
    _objectInspector.invalidate();
    final info = _document?.info;
    if (info != null) {
      _lastPagePoint = (source: info, point: MobilePicturePoint(page, x, y));
    }
  }

  bool _sameObjectSource(
    NativeDocumentInfo source,
    NativeDocumentInfo? current,
  ) =>
      current != null &&
      source.documentId == current.documentId &&
      source.revision == current.revision &&
      source.fontGeneration == current.fontGeneration;

  MobilePicturePoint? _currentObjectPoint(NativeDocumentInfo? info) {
    final last = _lastPagePoint;
    return last != null && _sameObjectSource(last.source, info)
        ? last.point
        : null;
  }

  MobileObjectInspectorController? _inspectorFor(NativeDocumentInfo? source) {
    if (source == null || !MobileObjectInspectorViewport.prefersDock(context)) {
      return null;
    }
    _objectInspectorSource = source;
    _objectInspector.begin();
    return _objectInspector;
  }

  void _openViewportObjectInspector({_ObjectCell? cell}) {
    final source = _document?.info;
    if (source != null && _busy && _objectInspectorSource != null) {
      final point = cell == null ? _currentObjectPoint(source) : null;
      if (point != null || cell != null) {
        _queuedObjectInspector = (source: source, point: point, cell: cell);
        _objectInspector.invalidate();
      }
      return;
    }
    unawaited(
      _editAction(
        _EditAction.objectProperties,
        cell: cell,
        showHint: cell != null,
      ),
    );
  }

  void _openQueuedObjectInspector() {
    final queued = _queuedObjectInspector;
    _queuedObjectInspector = null;
    final info = _document?.info;
    if (queued == null ||
        !_sameObjectSource(queued.source, info) ||
        (queued.point != null &&
            !identical(queued.point, _currentObjectPoint(info)))) {
      return;
    }
    _openViewportObjectInspector(cell: queued.cell);
  }

  Future<void> _inspectObject({_ObjectCell? cell, bool showHint = true}) async {
    final document = _document;
    final source = document?.info;
    if (document == null || source == null) return;
    final point = _currentObjectPoint(source);
    await _settleInput();
    if (!mounted || !identical(_document, document)) return;
    var found = false;
    var focusedText = false;
    // A canvas tap can queue a caret update just before the toolbar action.
    // Capture that final selection after input settles, at the same revision.
    final checkpoint = document.info;
    if (checkpoint != null && _sameObjectSource(source, checkpoint)) {
      final inspector = _inspectorFor(checkpoint);
      if (cell != null) {
        await editMobileTableSelection(
          context,
          document,
          checkpoint,
          cell.page,
          cell.position,
          inspector: inspector,
        );
        found = true;
      } else if (point != null) {
        found = await editMobileObjectAt(
          context,
          document,
          point,
          checkpoint: checkpoint,
          documents: widget.documents,
          inspector: inspector,
          onEditText: () async {
            final editor = _editor;
            if (!mounted || !identical(_document, document) || editor == null) {
              return;
            }
            await editor.focusTextInput();
            focusedText = true;
          },
        );
      }
    }
    if (!found && mounted && showHint) {
      ScaffoldMessenger.of(context)
        ..removeCurrentSnackBar()
        ..showSnackBar(const SnackBar(content: Text('속성을 볼 개체나 표 셀을 눌러 주세요.')));
    }
    if (!focusedText && !_sameObjectSource(source, document.info)) {
      await _editor?.refresh();
    }
  }

  void _attachEditor(NativeEditorController? editor) => _editor = editor;

  void _showChrome() {
    // A fling already in progress must not immediately dismiss the controls.
    _keepChromeShown = true;
    _chromeTravel = 0;
    if (_chromeHidden) setState(() => _chromeHidden = false);
  }

  void _userScrolled(double delta) {
    if (delta != 0) _lastPagePoint = null;
    if (_keepChromeShown ||
        _busy ||
        _title == null ||
        MediaQuery.accessibleNavigationOf(context)) {
      return;
    }
    if (delta == 0 || (delta > 0) == _chromeHidden) {
      _chromeTravel = 0;
      return;
    }
    _chromeTravel += delta.abs();
    if (_chromeTravel >= 24 || _pages.scrollOffset <= 0) {
      _chromeTravel = 0;
      setState(() => _chromeHidden = delta > 0);
    }
  }

  Widget _viewport(
    NativeDocument document,
    double maxHeight, {
    required bool inspectorPresenting,
  }) {
    final documentId = document.info!.documentId;
    return IgnorePointer(
      ignoring: _busy && !inspectorPresenting,
      child: Listener(
        onPointerDown: (_) {
          _keepChromeShown = false;
          _lastPagePoint = null;
        },
        onPointerSignal: (_) => _keepChromeShown = false,
        child: NativePagedDocumentView(
          document: document,
          controller: _pages,
          touchNavigation: true,
          allowLargeDocuments: true,
          maxViewportHeight: maxHeight,
          onUserScroll: _userScrolled,
          onCurrentPageChanged: (page) {
            if (mounted &&
                identical(_document, document) &&
                document.info?.documentId == documentId &&
                _currentPage != page) {
              setState(() => _currentPage = page);
            }
          },
          onPagePoint: _rememberPagePoint,
          onPageContextMenu:
              supportsMobileObjectProperties(document.transport.capabilities)
              ? (page, x, y, _) {
                  _rememberPagePoint(page, x, y);
                  _openViewportObjectInspector();
                }
              : null,
          onTableSelectionProperties:
              document.transport.capabilities['tableObjectProperties'] == true
              ? (page, position) => _openViewportObjectInspector(
                  cell: (page: page, position: position),
                )
              : null,
          readClipboard: widget.documents.readClipboard,
          writeClipboard: widget.documents.writeClipboard,
          onViewportReady: (layout) {
            if (!mounted ||
                !identical(_document, document) ||
                document.info?.documentId != documentId) {
              return;
            }
            _displayedLayout = layout;
            if (_paintedDocument != documentId) {
              setState(() => _paintedDocument = documentId);
            }
          },
          onControllerChanged: _attachEditor,
        ),
      ),
    );
  }

  Widget _pageIndicator(
    NativeDocumentInfo info, {
    bool compact = false,
    bool active = true,
  }) {
    final pages = '${_currentPage + 1} / ${info.pageCount}';
    return TextButton(
      onPressed: _busy || info.pageCount < 2 ? null : () => _jumpToPage(info),
      style: compact
          ? TextButton.styleFrom(
              minimumSize: const Size(44, 44),
              padding: const EdgeInsets.symmetric(horizontal: 6),
              tapTargetSize: MaterialTapTargetSize.shrinkWrap,
            )
          : null,
      child: Text(
        compact ? pages : '$_title · $pages',
        key: active && _paintedDocument == info.documentId
            ? const ValueKey('nativeViewportReady')
            : null,
        maxLines: 1,
        overflow: TextOverflow.ellipsis,
        semanticsLabel: '현재 ${_currentPage + 1}쪽, 전체 ${info.pageCount}쪽',
      ),
    );
  }

  Widget _pageControls(NativeDocumentInfo info, {required bool active}) => Row(
    mainAxisAlignment: MainAxisAlignment.center,
    children: [
      IconButton(
        tooltip: '이전 쪽',
        onPressed: !_busy && _currentPage > 0
            ? () => _navigate(_currentPage - 1)
            : null,
        icon: const Icon(Icons.chevron_left),
      ),
      Flexible(child: _pageIndicator(info, active: active)),
      IconButton(
        tooltip: '다음 쪽',
        onPressed: !_busy && _currentPage + 1 < info.pageCount
            ? () => _navigate(_currentPage + 1)
            : null,
        icon: const Icon(Icons.chevron_right),
      ),
    ],
  );

  @override
  Widget build(BuildContext context) {
    final document = _document;
    final info = _title == null ? null : document?.info;
    final tablet = MediaQuery.sizeOf(context).shortestSide >= 600;
    final caps = document?.transport.capabilities ?? const {};
    final editing = info != null && !_busy;
    final error = _failure;
    final hidden = _chromeHidden && !MediaQuery.accessibleNavigationOf(context);
    final appBar = AppBar(
      primary: info == null,
      centerTitle: info == null ? true : null,
      title: Text(info == null ? 'RHWP' : '$_title${info.isDirty ? ' •' : ''}'),
      actions: [
        if (info != null) ...[
          PopupMenuButton<_ViewAction>(
            enabled: editing,
            tooltip: '보기',
            onSelected: _viewAction,
            icon: const Icon(Icons.visibility_outlined),
            itemBuilder: (_) => [
              for (final entry in const {
                _ViewAction.fitWidth: '쪽 너비 맞춤',
                _ViewAction.fitPage: '한 쪽 맞춤',
                _ViewAction.actualSize: '100%',
              }.entries)
                PopupMenuItem(
                  enabled: _displayedLayout != null,
                  value: entry.key,
                  child: Text(entry.value),
                ),
              if (caps['accessibilityPageSnapshots'] == true)
                const PopupMenuItem(
                  value: _ViewAction.readPage,
                  child: Text('현재 쪽 읽기'),
                ),
            ],
          ),
          if (!tablet && caps['workerTextSearch'] == true)
            IconButton(
              tooltip: '찾기 및 바꾸기',
              onPressed: editing ? _search : null,
              icon: const Icon(Icons.search),
            ),
          if (!tablet)
            IconButton(
              tooltip: '저장',
              onPressed: editing ? () => _fileAction(_FileAction.save) : null,
              icon: const Icon(Icons.save_outlined),
            ),
          PopupMenuButton<_EditAction>(
            enabled: editing,
            tooltip: '편집',
            onSelected: _editAction,
            icon: const Icon(Icons.edit_outlined),
            itemBuilder: (_) => [
              for (final entry in {
                if (supportsMobileObjectProperties(caps))
                  _EditAction.objectProperties: '개체 속성',
                _EditAction.undo: '실행 취소',
                _EditAction.redo: '다시 실행',
                _EditAction.selectAll: '모두 선택',
                _EditAction.copy: '복사',
                _EditAction.cut: '잘라내기',
                _EditAction.paste: '붙여넣기',
                if (caps['basicTextFormatting'] == true &&
                    caps['selectionFormatting'] == true)
                  _EditAction.format: '글자 및 문단 서식',
                if (caps['paragraphStyles'] == true)
                  _EditAction.paragraphStyle: '문단 양식',
                if (caps['pageSetup'] == true) _EditAction.pageSetup: '쪽 설정',
                if (caps['pageLayoutCommands'] == true) ...{
                  _EditAction.pageColumns: '다단 설정',
                  _EditAction.pageBreak: '쪽 나누기',
                  _EditAction.columnBreak: '단 나누기',
                },
                if (caps['insertDocumentReferences'] == true) ...{
                  _EditAction.hyperlink: '하이퍼링크',
                  _EditAction.bookmark: '책갈피',
                  _EditAction.footnote: '각주',
                },
                if (caps['headerFooterEdit'] == true) _EditAction.header: '머리말',
                if (caps['headerFooterEdit'] == true) _EditAction.footer: '꼬리말',
                if (caps['createTable'] == true) _EditAction.table: '표 삽입',
                if (caps['worker'] == true) _EditAction.symbol: '문자표',
                if (caps['insertEquation'] == true)
                  _EditAction.equation: '수식 삽입',
                if (caps['insertShape'] == true) _EditAction.shape: '도형 삽입',
                if (caps['insertPicture'] == true)
                  _EditAction.insertPicture: '그림 삽입',
                if (caps['pictureObjectProperties'] == true)
                  _EditAction.resizePicture: '그림 크기',
                if (caps['tableObjectProperties'] == true)
                  _EditAction.resizeTable: '표 속성',
              }.entries)
                PopupMenuItem(value: entry.key, child: Text(entry.value)),
            ],
          ),
        ],
        PopupMenuButton<Object>(
          enabled: !_busy,
          tooltip: '파일',
          onSelected: (action) {
            if (action is _FileAction) {
              unawaited(_fileAction(action));
            } else if (action == _AppAction.settings) {
              unawaited(
                Navigator.of(context).push<void>(
                  MaterialPageRoute(
                    builder: (_) =>
                        MobileSettingsPage(preferences: widget.preferences),
                  ),
                ),
              );
            } else if (action == _AppAction.about) {
              unawaited(
                showMobileAbout(
                  context,
                  widget.documents,
                  renderer: _pages.rendererStatus,
                ),
              );
            }
          },
          itemBuilder: (_) => [
            const PopupMenuItem(
              value: _FileAction.newDocument,
              child: Text('새 문서'),
            ),
            const PopupMenuItem(value: _FileAction.open, child: Text('문서 열기')),
            const PopupMenuItem(
              value: _FileAction.library,
              child: Text('내 문서'),
            ),
            if (info != null) ...[
              const PopupMenuItem(
                value: _FileAction.recent,
                child: Text('최근 문서'),
              ),
              const PopupMenuItem(
                value: _FileAction.saveAs,
                child: Text('다른 이름으로 저장'),
              ),
              const PopupMenuItem(
                value: _FileAction.exportCopy,
                child: Text('사본 내보내기'),
              ),
              if (supportsMobileMarkup(caps))
                const PopupMenuItem(
                  value: _FileAction.markup,
                  child: Text('HTML·Word로 내보내기'),
                ),
              if (caps['livePdfExport'] == true) ...[
                const PopupMenuItem(
                  value: _FileAction.pdf,
                  child: Text('PDF로 내보내기'),
                ),
                const PopupMenuItem(
                  value: _FileAction.print,
                  child: Text('인쇄'),
                ),
              ],
              const PopupMenuItem(
                value: _FileAction.close,
                child: Text('문서 닫기'),
              ),
            ],
            const PopupMenuDivider(),
            const PopupMenuItem(value: _AppAction.settings, child: Text('설정')),
            const PopupMenuItem(value: _AppAction.about, child: Text('앱 정보')),
          ],
        ),
      ],
    );
    return PopScope(
      canPop: info == null && !_busy,
      onPopInvokedWithResult: (popped, _) {
        if (popped) return;
        if (_objectInspector.isPresenting) {
          _queuedObjectInspector = null;
          _objectInspector.invalidate();
        } else if (editing) {
          unawaited(_fileAction(_FileAction.close));
        }
      },
      child: Scaffold(
        appBar: info == null ? appBar : null,
        body: SafeArea(
          child: Column(
            children: [
              if (_activity == _Activity.documentOperation)
                const LinearProgressIndicator(),
              if (error != null)
                Padding(
                  padding: const EdgeInsets.all(8),
                  child: Text(
                    error,
                    maxLines: 4,
                    overflow: TextOverflow.ellipsis,
                  ),
                ),
              if (info == null)
                Expanded(
                  child: Center(
                    child: SingleChildScrollView(
                      padding: const EdgeInsets.symmetric(horizontal: 16),
                      child: Column(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          const RhwpLogo(size: 88),
                          const SizedBox(height: 16),
                          FilledButton.icon(
                            onPressed: _busy
                                ? null
                                : () => _fileAction(_FileAction.open),
                            icon: const Icon(Icons.folder_open),
                            label: const Text('문서 열기'),
                          ),
                          TextButton.icon(
                            onPressed: _busy
                                ? null
                                : () => _fileAction(_FileAction.library),
                            icon: const Icon(Icons.folder_copy_outlined),
                            label: const Text('내 문서'),
                          ),
                          if (_recoveries.isNotEmpty)
                            TextButton(
                              onPressed: _busy
                                  ? null
                                  : () => _run(_restoreRecovery),
                              child: const Text('최근 복구 문서 열기'),
                            ),
                          if (_recents case final entries?
                              when entries.isNotEmpty)
                            SizedBox(
                              width: 480,
                              child: Column(
                                crossAxisAlignment: CrossAxisAlignment.stretch,
                                children: [
                                  const SizedBox(height: 24),
                                  Text(
                                    '최근 문서',
                                    style: Theme.of(context)
                                        .textTheme
                                        .titleMedium,
                                  ),
                                  for (final entry in entries)
                                    _recentTile(entry),
                                ],
                              ),
                            ),
                        ],
                      ),
                    ),
                  ),
                )
              else
                Expanded(
                  child: MobileDocumentChrome(
                    hidden: hidden,
                    appBar: appBar,
                    controls: tablet
                        ? MobileTabletToolbar(
                            onAction: _toolbarAction,
                            enabled: !_busy,
                            capabilities: caps,
                            disabledActions: {
                              if (!info.isDirty) MobileToolbarAction.save,
                              if (_currentPage == 0)
                                MobileToolbarAction.previousPage,
                              if (_currentPage + 1 >= info.pageCount)
                                MobileToolbarAction.nextPage,
                            },
                            pageIndicator: _pageIndicator(
                              info,
                              compact: true,
                              active: !hidden,
                            ),
                          )
                        : _pageControls(info, active: !hidden),
                    pageIndicator: _pageIndicator(
                      info,
                      compact: true,
                      active: hidden,
                    ),
                    onShow: _showChrome,
                    viewport: (height) => MobileObjectInspectorViewport(
                      inspector: _objectInspector,
                      viewport: (inspectorPresenting) => _viewport(
                        document!,
                        height,
                        inspectorPresenting: inspectorPresenting,
                      ),
                    ),
                  ),
                ),
            ],
          ),
        ),
      ),
    );
  }

  @override
  void dispose() {
    WidgetsBinding.instance.removeObserver(this);
    widget.documents.watchOpenRequests(null);
    _recoveryTimer?.cancel();
    _objectInspector.dispose();
    unawaited(_changes?.cancel());
    final lifecycle = _lifecycle;
    if (lifecycle != null) {
      lifecycle.dispose();
      unawaited(
        lifecycle.files.whenIdle.then((_) => lifecycle.document.dispose()),
      );
    }
    _pages.dispose();
    super.dispose();
  }
}

Future<void> _removePrivateFile(String path) async {
  try {
    await File(path).delete();
  } on FileSystemException {
    // Retaining a private copy is safer than treating cleanup as a save failure.
  }
}
