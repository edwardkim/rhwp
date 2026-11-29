import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:rhwp_native_reference/rhwp_native_flutter.dart';

void main() => runApp(const MobileApp());

class MobileApp extends StatelessWidget {
  const MobileApp({
    super.key,
    this.connect = NativeOwnerTransport.connectBundled,
  });

  final Future<NativeWorkerTransport> Function() connect;

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'RHWP',
      home: _SampleViewer(connect: connect),
    );
  }
}

enum _Sample {
  hwp('HWP 샘플', 'sample.hwp'),
  hwpx('HWPX 샘플', 'sample.hwpx');

  const _Sample(this.label, this.fileName);

  final String label;
  final String fileName;
}

class _SampleViewer extends StatefulWidget {
  const _SampleViewer({required this.connect});

  final Future<NativeWorkerTransport> Function() connect;

  @override
  State<_SampleViewer> createState() => _SampleViewerState();
}

class _SampleViewerState extends State<_SampleViewer> {
  NativeDocument? _document;
  _Sample? _selected;
  NativeDocumentInfo? _info;
  String? _failure;
  bool _loading = false;

  Future<void> _open(_Sample sample) async {
    setState(() {
      _loading = true;
      _failure = null;
    });
    try {
      final asset = await rootBundle.load('assets/smoke/${sample.fileName}');
      if (!mounted) return;
      final document =
          _document ?? await NativeDocument.connect(await widget.connect());
      if (!mounted) {
        await document.dispose();
        return;
      }
      _document = document;
      final info = await document.openBytes(
        asset.buffer.asUint8List(asset.offsetInBytes, asset.lengthInBytes),
      );
      if (!mounted) return;
      setState(() {
        _selected = sample;
        _info = info;
      });
    } catch (error) {
      if (mounted) {
        setState(() => _failure = '문서를 열 수 없습니다. $error');
      }
    } finally {
      if (mounted) setState(() => _loading = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final document = _document;
    final selected = _selected;
    final info = _info;
    final failure = _failure;
    return Scaffold(
      appBar: AppBar(title: const Text('RHWP')),
      body: SafeArea(
        child: Column(
          children: [
            Padding(
              padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
              child: Wrap(
                spacing: 8,
                runSpacing: 8,
                children: [
                  for (final sample in _Sample.values)
                    FilledButton.tonal(
                      onPressed: _loading ? null : () => _open(sample),
                      child: Text(sample.label),
                    ),
                ],
              ),
            ),
            if (_loading) const LinearProgressIndicator(),
            if (failure != null) Text(failure),
            if (selected != null && info != null)
              Text('${selected.label} · 1 / ${info.pageCount}'),
            Expanded(
              child: document != null && info != null
                  ? NativeDocumentView(document: document)
                  : const Center(child: Text('샘플 문서를 선택하세요.')),
            ),
          ],
        ),
      ),
    );
  }

  @override
  void dispose() {
    unawaited(_document?.dispose());
    super.dispose();
  }
}
