import 'package:flutter/material.dart';

const _languages = ['한글', '영문', '한자', '일어', '외국어', '기호', '사용자'];
const _metrics = {
  'ratio': (label: '장평 (%)', min: 50, max: 200),
  'spacing': (label: '자간 (%)', min: -50, max: 50),
  'relativeSize': (label: '상대 크기 (%)', min: 10, max: 250),
  'offset': (label: '글자 위치 (%)', min: -100, max: 100),
};

bool mobileCharacterSlotsSupported(Map<String, Object?> caps) =>
    caps['characterFontLanguageSlots'] == true ||
    caps['characterMetricsFormatting'] == true;

Future<Map<String, Object?>?> editMobileCharacterSlots(
  BuildContext context,
  Map formatting,
  Map<String, Object?> caps,
) {
  final fonts = formatting['fontNames'];
  final metrics = formatting['metrics'];
  final editFonts =
      caps['characterFontLanguageSlots'] == true &&
      fonts is List &&
      fonts.length == _languages.length;
  final editMetrics =
      caps['characterMetricsFormatting'] == true &&
      metrics is List &&
      metrics.length == _languages.length &&
      metrics.every((item) => item is Map);
  if (!editFonts && !editMetrics) return Future.value(null);
  return showDialog<Map<String, Object?>>(
    context: context,
    builder: (_) => _LanguageFormatting(
      fonts: editFonts ? fonts : null,
      metrics: editMetrics ? metrics : null,
    ),
  );
}

Object? _uniform(Object? value) => switch (value) {
  {'kind': 'uniform', 'value': final current} => current,
  _ => null,
};

class _LanguageFormatting extends StatefulWidget {
  const _LanguageFormatting({required this.fonts, required this.metrics});
  final List? fonts;
  final List? metrics;

  @override
  State<_LanguageFormatting> createState() => _LanguageFormattingState();
}

class _LanguageFormattingState extends State<_LanguageFormatting> {
  final _form = GlobalKey<FormState>();
  final _drafts = <int, Map<String, TextEditingController>>{};
  int _language = 0;

  Object? _initial(int index, String key) {
    if (key == 'fontName') return _uniform(widget.fonts?[index]);
    return _uniform((widget.metrics?[index] as Map?)?[key]);
  }

  Map<String, TextEditingController> _draft(int index) => _drafts.putIfAbsent(
    index,
    () => {
      for (final key in [
        if (widget.fonts != null) 'fontName',
        if (widget.metrics != null) ..._metrics.keys,
      ])
        key: TextEditingController(
          text: _initial(index, key)?.toString() ?? '',
        ),
    },
  );

  @override
  void dispose() {
    for (final fields in _drafts.values) {
      for (final input in fields.values) {
        input.dispose();
      }
    }
    super.dispose();
  }

  void _apply() {
    if (!_form.currentState!.validate()) return;
    final fonts = List<String?>.filled(_languages.length, null);
    final metrics = List.generate(_languages.length, (_) => <String, int>{});
    for (final draft in _drafts.entries) {
      for (final field in draft.value.entries) {
        final value = field.value.text.trim();
        if (value.isEmpty) continue;
        final initial = _initial(draft.key, field.key);
        if (field.key == 'fontName') {
          if (value != initial) fonts[draft.key] = value;
        } else {
          final metric = int.parse(value);
          if (metric != initial) metrics[draft.key][field.key] = metric;
        }
      }
    }
    Navigator.pop(context, {
      if (fonts.any((font) => font != null)) 'fontSlotNames': fonts,
      if (metrics.any((slot) => slot.isNotEmpty)) 'metricSlots': metrics,
    });
  }

  String? _validateFont(String? text) {
    final name = text?.trim() ?? '';
    if (name.runes.length > 64 ||
        name.runes.any((c) => c < 32 || c >= 127 && c <= 159)) {
      return '글꼴 이름은 제어 문자 없이 64자까지 입력할 수 있습니다.';
    }
    return null;
  }

  @override
  Widget build(BuildContext context) {
    final fields = _draft(_language);
    return AlertDialog(
      title: const Text('언어별 글자 모양'),
      scrollable: true,
      content: SizedBox(
        width: 410,
        child: Form(
          key: _form,
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            spacing: 8,
            children: [
              InputDecorator(
                decoration: const InputDecoration(labelText: '언어'),
                child: DropdownButtonHideUnderline(
                  child: DropdownButton<int>(
                    value: _language,
                    isExpanded: true,
                    items: [
                      for (final (index, label) in _languages.indexed)
                        DropdownMenuItem(value: index, child: Text(label)),
                    ],
                    onChanged: (index) {
                      if (index != null && _form.currentState!.validate()) {
                        setState(() => _language = index);
                      }
                    },
                  ),
                ),
              ),
              if (fields.containsKey('fontName'))
                TextFormField(
                  key: ValueKey('fontName-$_language'),
                  controller: fields['fontName'],
                  decoration: const InputDecoration(
                    labelText: '글꼴 이름',
                    hintText: '비우면 유지',
                  ),
                  validator: _validateFont,
                ),
              for (final entry in _metrics.entries)
                if (fields.containsKey(entry.key))
                  TextFormField(
                    key: ValueKey('${entry.key}-$_language'),
                    controller: fields[entry.key],
                    keyboardType: TextInputType.numberWithOptions(
                      signed: entry.value.min < 0,
                    ),
                    decoration: InputDecoration(
                      labelText: entry.value.label,
                      hintText: '비우면 유지',
                    ),
                    validator: (text) {
                      final value = text?.trim() ?? '';
                      if (value.isEmpty) return null;
                      final number = int.tryParse(value);
                      return number != null &&
                              (number == _initial(_language, entry.key) ||
                                  number >= entry.value.min &&
                                      number <= entry.value.max)
                          ? null
                          : '${entry.value.min}~${entry.value.max} 사이의 정수를 입력하세요.';
                    },
                  ),
            ],
          ),
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(context),
          child: const Text('취소'),
        ),
        FilledButton(onPressed: _apply, child: const Text('적용')),
      ],
    );
  }
}
