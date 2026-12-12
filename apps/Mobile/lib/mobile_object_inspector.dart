import 'dart:async';
import 'dart:math' as math;

import 'package:flutter/material.dart';

typedef MobileObjectFormClose<T> = void Function([T? result]);

class MobileObjectInspectorController extends ChangeNotifier {
  ({Key key, WidgetBuilder builder, VoidCallback cancel})? _request;
  bool _valid = false;
  bool _visible = false;
  bool _disposed = false;

  bool get isPresenting => _request != null;
  bool get isValid => _valid;

  void begin() {
    assert(!_visible);
    _valid = true;
  }

  Future<T?> _present<T>(
    Widget Function(BuildContext, MobileObjectFormClose<T>) builder,
  ) {
    if (_disposed || !_valid) return Future<T?>.value();
    assert(!isPresenting);
    final result = Completer<T?>();
    final key = UniqueKey();

    void close([T? value]) {
      if (_request?.key != key) return;
      _request = null;
      if (!_disposed) notifyListeners();
      // Some forms own controllers in the presenter. Let the fields detach
      // before the caller disposes them or opens the next inspector form.
      final binding = WidgetsBinding.instance;
      binding.addPostFrameCallback(
        (_) => result.complete(_valid ? value : null),
      );
      binding.ensureVisualUpdate();
    }

    _request = (
      key: key,
      builder: (context) => builder(context, close),
      cancel: close,
    );
    _visible = true;
    notifyListeners();
    return result.future;
  }

  void invalidate() {
    _valid = false;
    _request?.cancel();
  }

  void end() {
    final wasVisible = _visible;
    _visible = false;
    if (isPresenting) {
      invalidate();
    } else {
      _valid = false;
      if (wasVisible && !_disposed) notifyListeners();
    }
  }

  @override
  void dispose() {
    _disposed = true;
    end();
    super.dispose();
  }
}

Future<T?> presentMobileObjectForm<T>(
  BuildContext context, {
  MobileObjectInspectorController? inspector,
  required Widget Function(BuildContext, MobileObjectFormClose<T>, bool side)
  builder,
}) async {
  if (inspector != null) {
    return inspector._present<T>(
      (context, close) => builder(context, close, true),
    );
  }
  final navigator = Navigator.of(context, rootNavigator: true);
  final route = DialogRoute<T>(
    context: context,
    themes: InheritedTheme.capture(from: context, to: navigator.context),
    builder: (context) =>
        builder(context, ([value]) => Navigator.of(context).pop(value), false),
  );
  try {
    return await navigator.push(route);
  } finally {
    await route.completed;
  }
}

class MobileObjectInspectorViewport extends StatelessWidget {
  const MobileObjectInspectorViewport({
    super.key,
    required this.inspector,
    required this.viewport,
  });

  final MobileObjectInspectorController inspector;
  final Widget Function(bool inspectorPresenting) viewport;

  static const _preferredPanelWidth = 392.0;
  static const _minimumPanelWidth = 280.0;
  static const _minimumDocumentWidth = 300.0;
  static const _minimumDockWidth = _minimumPanelWidth + _minimumDocumentWidth;

  static bool prefersDock(BuildContext context) {
    final size = MediaQuery.sizeOf(context);
    final usableWidth = size.width - MediaQuery.paddingOf(context).horizontal;
    return Theme.of(context).platform == TargetPlatform.android &&
        size.shortestSide >= 600 &&
        usableWidth >= _minimumDockWidth;
  }

  @override
  Widget build(BuildContext context) => LayoutBuilder(
    builder: (context, constraints) => ListenableBuilder(
      listenable: inspector,
      builder: (context, _) {
        final width = constraints.maxWidth;
        final docked = width >= _minimumDockWidth;
        final panelWidth = math.min(
          _preferredPanelWidth,
          docked ? width - _minimumDocumentWidth : width,
        );
        final show = inspector._visible;
        final request = inspector._request;
        final colors = Theme.of(context).colorScheme;
        return Stack(
          children: [
            Positioned.fill(
              right: show && docked ? panelWidth : 0,
              child: viewport(inspector.isPresenting),
            ),
            if (show)
              Positioned(
                top: 0,
                bottom: 0,
                right: 0,
                width: panelWidth,
                child: Material(
                  key: const ValueKey<String>('mobileObjectInspector'),
                  elevation: docked ? 0 : 6,
                  color: colors.surface,
                  child: DecoratedBox(
                    decoration: BoxDecoration(
                      border: Border(
                        left: BorderSide(color: colors.outlineVariant),
                      ),
                    ),
                    child: request == null
                        ? const SizedBox.expand()
                        : KeyedSubtree(
                            key: request.key,
                            child: Builder(builder: request.builder),
                          ),
                  ),
                ),
              ),
          ],
        );
      },
    ),
  );
}

class MobileObjectForm extends StatelessWidget {
  const MobileObjectForm({
    super.key,
    required this.side,
    required this.title,
    required this.content,
    this.actions = const [],
    this.dialogScrollsTitle = false,
    required this.onClose,
  });

  final bool side;
  final Widget title, content;
  final List<Widget> actions;
  final bool dialogScrollsTitle;
  final VoidCallback onClose;

  @override
  Widget build(BuildContext context) {
    if (!side) {
      return AlertDialog(
        title: title,
        scrollable: dialogScrollsTitle,
        content: dialogScrollsTitle
            ? content
            : SingleChildScrollView(child: content),
        actions: actions,
      );
    }
    final heading = Padding(
      padding: const EdgeInsetsDirectional.only(start: 16, end: 4),
      child: Row(
        children: [
          Expanded(
            child: Semantics(
              header: true,
              child: DefaultTextStyle.merge(
                style: Theme.of(context).textTheme.titleMedium!,
                child: title,
              ),
            ),
          ),
          IconButton(
            tooltip: '속성 패널 닫기',
            onPressed: onClose,
            icon: const Icon(Icons.close),
          ),
        ],
      ),
    );
    final body = Padding(padding: const EdgeInsets.all(16), child: content);
    final footer = [
      if (actions.isNotEmpty) ...[
        const Divider(height: 1),
        Padding(
          padding: const EdgeInsets.all(12),
          child: Wrap(
            alignment: WrapAlignment.end,
            spacing: 8,
            runSpacing: 8,
            children: actions,
          ),
        ),
      ],
    ];
    return FocusTraversalGroup(
      // Keep the same form mounted and its controls reachable when resizing
      // the window or when the on-screen keyboard leaves little height.
      child: SingleChildScrollView(
        primary: false,
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [heading, const Divider(height: 1), body, ...footer],
        ),
      ),
    );
  }
}
