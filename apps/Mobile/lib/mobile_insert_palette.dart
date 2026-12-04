import 'package:flutter/material.dart';

const _symbols = {
  '자주 쓰는 문자': '※·…―§¶†‡©®™℃℉₩€¥°±×÷≠≤≥①②③④⑤㉠㉡㉢○●□■△▲☆★✓→',
  '한글 자모': 'ㄱㄲㄳㄴㄵㄶㄷㄸㄹㄺㄻㄼㄽㄾㄿㅀㅁㅂㅃㅄㅅㅆㅇㅈㅉㅊㅋㅌㅍㅎㅏㅐㅑㅒㅓㅔㅕㅖㅗㅘㅙㅚㅛㅜㅝㅞㅟㅠㅡㅢㅣㆍㆎ',
  '문장 부호': '‘’“”「」『』〈〉《》〔〕【】〖〗〘〙·…‥―—–«»、。※§¶†‡',
  '숫자와 단위': '①②③④⑤⑥⑦⑧⑨⑩⑪⑫⑬⑭⑮㉠㉡㉢㉣㉤㉥㉦㉧㉨㉩ⓐⓑⓒⓓ㏂㏘℃℉㎜㎝㎞㎡㎥㎎㎏㎖ℓ‰₩€¥¢£',
  '수학': '±∓×÷∗·∕⁄≠≈≡≃≤≥≪≫∝∞√∛∑∏∫∬∮∂∆∇∠⊥∥∈∉∋∅∪∩⊂⊆⊃⊇∀∃¬∧∨⇒⇔αβγδεζηθλμπρσφψωΓΔΘΛΠΣΦΨΩ',
  '화살표와 도형': '←↑→↓↔↕↖↗↘↙↩↪⇒⇐⇔⇧⇨○●◎◉□■◇◆△▲▽▼☆★♡♥♠♣♧♢✓✔☐☑☒',
};

const _templates = {
  '구조': {
    '분수': '{} over {}',
    'x²': '{}^{}',
    'x₂': '{}_{}',
    '√': 'sqrt {}',
    '³√': 'root 3 of {}',
    'Σ': 'sum _{}^{}',
    '∫': 'int _{}^{}',
    '∬': 'dint _{}^{}',
    '∮': 'oint _{}^{}',
    '∏': 'prod _{}^{}',
    '()': 'LEFT ( {} RIGHT )',
    '[]': 'LEFT [ {} RIGHT ]',
    '{}': 'LEFT lbrace {} RIGHT rbrace',
    '⌈⌉': 'LEFT lceil {} RIGHT rceil',
    '⌊⌋': 'LEFT lfloor {} RIGHT rfloor',
    '||': 'LEFT | {} RIGHT |',
    '행렬': 'matrix { {} & {} # {} & {} }',
    'cases': 'cases { {} # {} }',
    'lim': 'lim _{} {}',
  },
  '그리스 문자': {
    'α': 'alpha',
    'β': 'beta',
    'γ': 'gamma',
    'δ': 'delta',
    'ε': 'epsilon',
    'ζ': 'zeta',
    'η': 'eta',
    'θ': 'theta',
    'ι': 'iota',
    'κ': 'kappa',
    'λ': 'lambda',
    'μ': 'mu',
    'ν': 'nu',
    'ξ': 'xi',
    'π': 'pi',
    'ρ': 'rho',
    'σ': 'sigma',
    'τ': 'tau',
    'υ': 'upsilon',
    'φ': 'phi',
    'χ': 'chi',
    'ψ': 'psi',
    'ω': 'omega',
    'Γ': 'Gamma',
    'Δ': 'Delta',
    'Θ': 'Theta',
    'Λ': 'Lambda',
    'Ξ': 'Xi',
    'Π': 'Pi',
    'Σ': 'Sigma',
    'Φ': 'Phi',
    'Ψ': 'Psi',
    'Ω': 'Omega',
  },
  '연산자': {
    '±': 'PLUSMINUS',
    '∓': 'MINUSPLUS',
    '×': 'times',
    '÷': 'div',
    '·': 'cdot',
    '≠': 'neq',
    '≤': 'leq',
    '≥': 'geq',
    '≈': 'approx',
    '≡': 'equiv',
    '∼': 'sim',
    '≅': 'cong',
    '∝': 'propto',
    '∞': 'inf',
    '∂': 'partial',
    '∅': 'emptyset',
    '∈': 'in',
    '∉': 'notin',
    '⊂': 'subset',
    '⊃': 'superset',
    '⊆': 'subseteq',
    '⊇': 'supseteq',
    '∪': 'union',
    '∩': 'inter',
    '∀': 'forall',
    '∃': 'exist',
    '¬': 'lnot',
    '∧': 'wedge',
    '∨': 'vee',
    '⊕': 'oplus',
    '⊗': 'otimes',
    '∴': 'therefore',
    '∵': 'because',
  },
  '화살표': {
    '←': 'larrow',
    '→': 'rarrow',
    '↑': 'uparrow',
    '↓': 'downarrow',
    '↔': 'lrarrow',
    '⇐': 'LARROW',
    '⇒': 'RARROW',
    '⇔': 'LRARROW',
    '↦': 'mapsto',
    '↗': 'nearrow',
    '↘': 'searrow',
  },
  '함수': {
    'sin': 'sin',
    'cos': 'cos',
    'tan': 'tan',
    'cot': 'cot',
    'sec': 'sec',
    'csc': 'csc',
    'arcsin': 'arcsin',
    'arccos': 'arccos',
    'arctan': 'arctan',
    'sinh': 'sinh',
    'cosh': 'cosh',
    'tanh': 'tanh',
    'log': 'log',
    'ln': 'ln',
    'exp': 'exp',
    'det': 'det',
    'max': 'max',
    'min': 'min',
    'gcd': 'gcd',
    'mod': 'mod',
  },
  '장식': {
    'â': 'hat {}',
    'ā': 'bar {}',
    'ã': 'tilde {}',
    'à': 'grave {}',
    'á': 'acute {}',
    'ȧ': 'dot {}',
    'ä': 'ddot {}',
    'a⃗': 'vec {}',
    'a̲': 'UNDERLINE {}',
    'a̅': 'OVERLINE {}',
  },
  '특수 기호': {
    'ℓ': 'ell',
    'ℏ': 'hbar',
    'ℵ': 'aleph',
    '⋯': 'cdots',
    '…': 'ldots',
    '⋮': 'vdots',
    '⋱': 'ddots',
    '△': 'triangle',
    '∠': 'angle',
    '⊥': 'bot',
    '°': 'deg',
    '†': 'dagger',
    '‡': 'ddagger',
    '★': 'star',
    '℃': 'CENTIGRADE',
    '′': 'prime',
  },
};

String _code(int rune) =>
    'U+${rune.toRadixString(16).toUpperCase().padLeft(4, '0')}';

final _nonPrinting = RegExp(
  r'[\p{Cc}\p{Cf}\p{Cs}\p{Cn}\p{Zl}\p{Zp}]',
  unicode: true,
);
final _mark = RegExp(r'\p{M}', unicode: true);
final _space = RegExp(r'\p{Zs}', unicode: true);

String? _findSymbol(String query) {
  final hex = RegExp(
    r'^(?:U\+|0x)([0-9a-f]{1,6})$|^([0-9a-f]{4,6})$',
    caseSensitive: false,
  ).firstMatch(query);
  final value = hex == null
      ? (query.runes.length == 1 ? query.runes.single : null)
      : int.parse((hex[1] ?? hex[2])!, radix: 16);
  if (value == null ||
      value > 0x10ffff ||
      (value >= 0xd800 && value <= 0xdfff)) {
    return null;
  }
  final symbol = String.fromCharCode(value);
  return _nonPrinting.hasMatch(symbol) ? null : symbol;
}

Future<String?> chooseInsertSymbol(BuildContext context) =>
    _openPalette(context, equation: false);

Future<String?> chooseEquationTemplate(BuildContext context) =>
    _openPalette(context, equation: true);

Future<String?> _openPalette(BuildContext context, {required bool equation}) =>
    Navigator.of(context).push<String>(
      MaterialPageRoute(
        fullscreenDialog: true,
        builder: (_) => _InsertPalette(equation: equation),
      ),
    );

class _InsertPalette extends StatefulWidget {
  const _InsertPalette({required this.equation});
  final bool equation;

  @override
  State<_InsertPalette> createState() => _InsertPaletteState();
}

class _InsertPaletteState extends State<_InsertPalette> {
  String _query = '';
  String? _group;
  final _search = TextEditingController();

  @override
  void dispose() {
    _search.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final groups = widget.equation ? _templates.keys : _symbols.keys;
    final group = _group ?? groups.first;
    final results = <({String label, String value, String hint})>[];
    if (widget.equation) {
      final q = _query.toLowerCase();
      for (final section in _templates.entries) {
        if (q.isEmpty && section.key != group) continue;
        for (final item in section.value.entries) {
          if (q.isNotEmpty &&
              !item.key.toLowerCase().contains(q) &&
              !item.value.toLowerCase().contains(q) &&
              !item.key.runes.any((rune) => _code(rune).toLowerCase() == q)) {
            continue;
          }
          results.add((label: item.key, value: item.value, hint: item.value));
        }
      }
    } else {
      final symbol = _findSymbol(_query);
      final runes = _query.isEmpty
          ? _symbols[group]!.runes
          : (symbol?.runes ?? const <int>[]);
      for (final rune in runes) {
        final value = String.fromCharCode(rune);
        final label = _mark.hasMatch(value)
            ? '◌$value'
            : _space.hasMatch(value)
            ? '공백'
            : value;
        results.add((label: label, value: value, hint: _code(rune)));
      }
    }
    return Scaffold(
      appBar: AppBar(title: Text(widget.equation ? '수식 서식' : '문자표')),
      body: SafeArea(
        child: Padding(
          padding: const EdgeInsets.symmetric(horizontal: 16),
          child: Column(
            children: [
              TextField(
                controller: _search,
                decoration: InputDecoration(
                  labelText: widget.equation
                      ? '이름, 명령 또는 U+ 코드'
                      : '문자 또는 U+ 코드',
                  prefixIcon: const Icon(Icons.search),
                ),
                onChanged: (value) => setState(() => _query = value.trim()),
              ),
              DropdownButton<String>(
                isExpanded: true,
                value: group,
                items: [
                  for (final key in groups)
                    DropdownMenuItem(value: key, child: Text(key)),
                ],
                onChanged: (value) => setState(() {
                  _group = value;
                  _search.clear();
                  _query = '';
                }),
              ),
              Expanded(
                child: results.isEmpty
                    ? const Center(child: Text('검색 결과가 없습니다.'))
                    : widget.equation
                    ? ListView.builder(
                        itemCount: results.length,
                        itemBuilder: (context, index) {
                          final item = results[index];
                          return ListTile(
                            title: Text(item.label),
                            subtitle: Text(item.hint),
                            onTap: () => Navigator.pop(context, item.value),
                          );
                        },
                      )
                    : GridView.builder(
                        gridDelegate:
                            const SliverGridDelegateWithMaxCrossAxisExtent(
                              maxCrossAxisExtent: 72,
                              mainAxisExtent: 56,
                            ),
                        itemCount: results.length,
                        itemBuilder: (context, index) {
                          final item = results[index];
                          return TextButton(
                            onPressed: () => Navigator.pop(context, item.value),
                            child: Text(
                              item.label,
                              semanticsLabel: '${item.label} ${item.hint}',
                              style: const TextStyle(fontSize: 20),
                            ),
                          );
                        },
                      ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
