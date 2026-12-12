import 'dart:math' as math;

import 'package:flutter/material.dart';

/// The document uses the available backing size throughout the bar animation.
/// Only its logical height changes when entering or leaving reading space.
class MobileDocumentChrome extends StatefulWidget {
  const MobileDocumentChrome({
    super.key,
    required this.hidden,
    required this.appBar,
    required this.controls,
    required this.pageIndicator,
    required this.onShow,
    required this.viewport,
  });

  final bool hidden;
  final AppBar appBar;
  final Widget controls, pageIndicator;
  final VoidCallback onShow;
  final Widget Function(double availableHeight) viewport;

  @override
  State<MobileDocumentChrome> createState() => _MobileDocumentChromeState();
}

class _MobileDocumentChromeState extends State<MobileDocumentChrome>
    with SingleTickerProviderStateMixin {
  late final _slide = AnimationController(
    vsync: this,
    value: widget.hidden ? 0 : 1,
    duration: const Duration(milliseconds: 160),
  );

  @override
  void didUpdateWidget(MobileDocumentChrome oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (widget.hidden == oldWidget.hidden) return;
    if (MediaQuery.disableAnimationsOf(context)) {
      _slide.value = widget.hidden ? 0 : 1;
    } else if (widget.hidden) {
      _slide.reverse();
    } else {
      _slide.forward();
    }
  }

  @override
  Widget build(BuildContext context) => LayoutBuilder(
    builder: (context, constraints) => ClipRect(
      child: CustomMultiChildLayout(
        delegate: _DocumentBarLayout(_slide, widget.hidden),
        children: [
          LayoutId(
            id: _Part.document,
            child: widget.viewport(constraints.maxHeight),
          ),
          LayoutId(
            id: _Part.bars,
            child: ExcludeSemantics(
              excluding: widget.hidden,
              child: ExcludeFocus(
                excluding: widget.hidden,
                child: IgnorePointer(
                  ignoring: widget.hidden,
                  child: Column(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      SizedBox(
                        height: widget.appBar.preferredSize.height,
                        child: widget.appBar,
                      ),
                      Material(
                        color: Theme.of(context).colorScheme.surface,
                        child: widget.controls,
                      ),
                    ],
                  ),
                ),
              ),
            ),
          ),
          if (widget.hidden)
            LayoutId(
              id: _Part.reveal,
              child: Material(
                color: Theme.of(context).colorScheme.surface,
                elevation: 2,
                borderRadius: BorderRadius.circular(24),
                child: Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Flexible(child: widget.pageIndicator),
                    IconButton(
                      tooltip: '상단 도구 표시',
                      icon: const Icon(Icons.expand_more),
                      onPressed: widget.onShow,
                    ),
                  ],
                ),
              ),
            ),
        ],
      ),
    ),
  );

  @override
  void dispose() {
    _slide.dispose();
    super.dispose();
  }
}

enum _Part { document, bars, reveal }

class _DocumentBarLayout extends MultiChildLayoutDelegate {
  _DocumentBarLayout(this.slide, this.hidden) : super(relayout: slide);

  final Animation<double> slide;
  final bool hidden;

  @override
  void performLayout(Size size) {
    final bar = layoutChild(
      _Part.bars,
      BoxConstraints.tightFor(width: size.width),
    );
    final height = math.min(size.height, bar.height);
    final y = height * Curves.easeOut.transform(slide.value);
    // Translate through intermediate frames with fixed layout constraints.
    // The final expanded layout also makes the very bottom of the page reachable.
    final reserve = !hidden && slide.isCompleted ? height : 0.0;
    layoutChild(
      _Part.document,
      BoxConstraints.tight(Size(size.width, size.height - reserve)),
    );
    positionChild(_Part.document, Offset(0, y));
    positionChild(_Part.bars, Offset(0, y - bar.height));
    if (hasChild(_Part.reveal)) {
      final button = layoutChild(_Part.reveal, BoxConstraints.loose(size));
      positionChild(
        _Part.reveal,
        Offset(math.max(0, size.width - button.width - 8), 4),
      );
    }
  }

  @override
  bool shouldRelayout(_DocumentBarLayout old) =>
      hidden != old.hidden || slide != old.slide;
}
