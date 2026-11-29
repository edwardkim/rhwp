import 'package:flutter/painting.dart';
import 'package:flutter/services.dart';

import 'native_ime.dart';

/// UTF-16 text exposed on the platform accessibility node. Each paragraph
/// keeps its original Native scalar address, including a bounded IME window.
class NativeSemanticText {
  NativeSemanticText._(this.value, this._parts);
  final TextEditingValue value;
  final List<({String text, Map position})> _parts;

  factory NativeSemanticText.fromIme(NativeImeSnapshot snapshot) {
    final context = snapshot.expected['context']! as Map;
    return NativeSemanticText._(snapshot.value, [
      (
        text: snapshot.value.text,
        position: {
          ...context['position']! as Map,
          'scalarOffset': context['absoluteStartScalar'],
        },
      ),
    ]);
  }

  // Native permits a range within a section body or within one table cell.
  // The final cell step's paragraph identifies the leaf text, not the cell.
  static bool sameContainer(Map a, Map b) {
    if (a['section'] != b['section']) return false;
    final ap = a['cellPath'] as List, bp = b['cellPath'] as List;
    if (ap.length != bp.length) return false;
    if (ap.isEmpty) return true;
    if (a['paragraph'] != b['paragraph']) return false;
    for (var i = 0; i < ap.length; i++) {
      final x = ap[i] as Map, y = bp[i] as Map;
      if (x['control'] != y['control'] ||
          x['cell'] != y['cell'] ||
          (i + 1 < ap.length && x['paragraph'] != y['paragraph'])) {
        return false;
      }
    }
    return true;
  }

  static bool samePosition(Map a, Map b) =>
      a['scalarOffset'] == b['scalarOffset'] &&
      sameContainer(a, b) &&
      _paragraph(a) == _paragraph(b);

  static int _paragraph(Map p) {
    final path = p['cellPath'] as List;
    return (path.isEmpty ? p : path.last)['paragraph'] as int;
  }

  /// A missing endpoint or truncated internal paragraph cannot be represented
  /// faithfully on the platform text node.
  static NativeSemanticText? fromSelection(List nodes, Map anchor, Map focus) {
    if (!sameContainer(anchor, focus)) return null;
    final a = _paragraph(anchor), f = _paragraph(focus);
    final first = a < f ? a : f, last = a > f ? a : f;
    final parts = <({String text, Map position})>[];
    final text = StringBuffer();
    int? base, extent;
    for (final node in nodes.whereType<Map>()) {
      final start = node['start'], end = node['end'];
      if (start is! Map ||
          end is! Map ||
          !sameContainer(anchor, start) ||
          _paragraph(start) != first + parts.length) {
        continue;
      }
      final paragraph = _paragraph(start);
      final content = node['text'] as String;
      if ((node['textComplete'] != true && paragraph != last) ||
          start['scalarOffset'] != 0 ||
          end['scalarOffset'] != content.runes.length) {
        return null;
      }
      if (parts.isNotEmpty) text.write('\n');
      int? offset(Map p) {
        final scalar = p['scalarOffset'] as int;
        return scalar < 0 || scalar > (end['scalarOffset'] as int)
            ? null
            : text.length + scalarToUtf16(content, scalar);
      }

      if (paragraph == a) base = offset(anchor);
      if (paragraph == f) extent = offset(focus);
      parts.add((text: content, position: start));
      text.write(content);
      if (paragraph == last) break;
    }
    if (base == null || extent == null) return null;
    return NativeSemanticText._(
      TextEditingValue(
        text: text.toString(),
        selection: TextSelection(baseOffset: base, extentOffset: extent),
      ),
      parts,
    );
  }

  Map<String, Object?> positionAt(int offset) {
    checkNativeTextBoundary(value.text, offset);
    var remaining = offset;
    for (final p in _parts) {
      if (remaining <= p.text.length) {
        return {
          ...Map<String, Object?>.from(p.position),
          'scalarOffset':
              (p.position['scalarOffset'] as int) +
              p.text.substring(0, remaining).runes.length,
        };
      }
      remaining -= p.text.length + 1;
    }
    throw const FormatException('Selection outside accessible text.');
  }

  int nextOffset({required bool forward, required bool word}) {
    final offset = value.selection.extentOffset, text = value.text;
    if (!word) {
      final boundary = CharacterBoundary(text);
      return forward
          ? boundary.getTrailingTextBoundaryAt(offset) ?? text.length
          : boundary.getLeadingTextBoundaryAt(offset - 1) ?? 0;
    }
    final painter = TextPainter(
      text: TextSpan(text: text),
      textDirection: TextDirection.ltr,
    )..layout();
    try {
      // Read the same ICU word boundaries used by Flutter editable text. Move
      // to the start of the adjacent word, stepping over whitespace runs.
      final current = painter.getWordBoundary(TextPosition(offset: offset));
      var at = forward ? current.end : current.start - 1;
      while (at >= 0 && at < text.length) {
        final range = painter.getWordBoundary(TextPosition(offset: at));
        if (!range.isValid || range.isCollapsed) break;
        if (range.textInside(text).trim().isNotEmpty) return range.start;
        at = forward ? range.end : range.start - 1;
      }
      return forward ? text.length : 0;
    } finally {
      painter.dispose();
    }
  }
}
