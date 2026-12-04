// 한컴 셀 블록 자동 채우기(A) 규칙. WASM/DOM 의존이 없는 순수 로직이다.
//
// 한컴 도움말(표 자동 채우기):
// - 블록의 칸이 줄보다 많거나 같으면 줄(가로) 방향, 줄이 더 많으면 칸(세로) 방향으로 채운다.
// - 각 줄의 첫 칸부터 처음 빈 칸 앞까지를 규칙으로 보고 나머지 칸을 덮어쓴다.
// - 줄의 첫 칸이 비어 있으면 앞 줄의 규칙을 이어 간다.
// - 숫자 하나만 있으면 같은 값을 되풀이한다. 숫자가 섞인 글자는 내장 목록에 있으면 그 목록을,
//   없으면 숫자를 늘리고 앞뒤 글자는 그대로 둔다. 규칙이 없으면 값을 차례로 되풀이한다.
// - 블록의 첫 칸이 비어 있으면 채우지 않는다.

/** 내장 목록. 순환한다. 앞에 있는 목록이 먼저 맞춰진다. */
export const AUTO_FILL_LISTS: readonly (readonly string[])[] = [
  ['일', '월', '화', '수', '목', '금', '토'],
  ['일요일', '월요일', '화요일', '수요일', '목요일', '금요일', '토요일'],
  ['갑', '을', '병', '정', '무', '기', '경', '신', '임', '계'],
  ['자', '축', '인', '묘', '진', '사', '오', '미', '신', '유', '술', '해'],
  ['甲', '乙', '丙', '丁', '戊', '己', '庚', '辛', '壬', '癸'],
  ['子', '丑', '寅', '卯', '辰', '巳', '午', '未', '申', '酉', '戌', '亥'],
  ['日', '月', '火', '水', '木', '金', '土'],
  ['가', '나', '다', '라', '마', '바', '사', '아', '자', '차', '카', '타', '파', '하'],
  ['ㄱ', 'ㄴ', 'ㄷ', 'ㄹ', 'ㅁ', 'ㅂ', 'ㅅ', 'ㅇ', 'ㅈ', 'ㅊ', 'ㅋ', 'ㅌ', 'ㅍ', 'ㅎ'],
  ['일', '이', '삼', '사', '오', '육', '칠', '팔', '구', '십'],
  ['하나', '둘', '셋', '넷', '다섯', '여섯', '일곱', '여덟', '아홉', '열'],
  ['一', '二', '三', '四', '五', '六', '七', '八', '九', '十'],
  ['봄', '여름', '가을', '겨울'],
  ['동', '서', '남', '북'],
  [...'①②③④⑤⑥⑦⑧⑨⑩⑪⑫⑬⑭⑮⑯⑰⑱⑲⑳'],
  [...'⑴⑵⑶⑷⑸⑹⑺⑻⑼⑽⑾⑿⒀⒁⒂⒃⒄⒅⒆⒇'],
  [...'ⅠⅡⅢⅣⅤⅥⅦⅧⅨⅩ'],
  [...'ⅰⅱⅲⅳⅴⅵⅶⅷⅸⅹ'],
  [...'㉠㉡㉢㉣㉤㉥㉦㉧㉨㉩㉪㉫㉬㉭'],
  [...'㉮㉯㉰㉱㉲㉳㉴㉵㉶㉷㉸㉹㉺㉻'],
  [...'ⓐⓑⓒⓓⓔⓕⓖⓗⓘⓙⓚⓛⓜⓝⓞⓟⓠⓡⓢⓣⓤⓥⓦⓧⓨⓩ'],
  [...'ABCDEFGHIJKLMNOPQRSTUVWXYZ'],
  [...'abcdefghijklmnopqrstuvwxyz'],
  [...'ΑΒΓΔΕΖΗΘΙΚΛΜΝΞΟΠΡΣΤΥΦΧΨΩ'],
  [...'αβγδεζηθικλμνξοπρστυφχψω'],
];

/** 값을 하나씩 내는 채우기 규칙. */
export type AutoFillRule = () => string;

const NUMBER_RE = /^(.*?)(-?)(\d+(?:\.\d+)?)(\D*)$/;

interface NumberParts {
  prefix: string; value: number; decimals: number; width: number; suffix: string;
  /** "007" 처럼 앞자리를 0 으로 채웠다. */
  padded: boolean;
}

function parseNumber(text: string): NumberParts | null {
  const m = NUMBER_RE.exec(text);
  if (!m) return null;
  const [, prefix, sign, digits, suffix] = m;
  // 앞 글자가 숫자로 끝나면(예: "1-2") 음수 부호가 아니라 구분자다.
  const negative = sign === '-' && !/\d$/.test(prefix);
  const p = negative ? prefix : prefix + sign;
  const dot = digits.indexOf('.');
  const int = dot < 0 ? digits : digits.slice(0, dot);
  return {
    prefix: p,
    value: Number(digits) * (negative ? -1 : 1),
    decimals: dot < 0 ? 0 : digits.length - dot - 1,
    width: int.length,
    suffix,
    padded: int.length > 1 && int.startsWith('0'),
  };
}

function formatNumber(parts: NumberParts, value: number, padded: boolean): string {
  const negative = value < 0;
  let body = Math.abs(value).toFixed(parts.decimals);
  if (padded) {
    const [int, frac] = body.split('.');
    body = int.padStart(parts.width, '0') + (frac !== undefined ? `.${frac}` : '');
  }
  return `${parts.prefix}${negative ? '-' : ''}${body}${parts.suffix}`;
}

function listRule(seeds: string[]): AutoFillRule | null {
  for (const list of AUTO_FILL_LISTS) {
    const at = seeds.map((s) => list.indexOf(s));
    if (at.some((i) => i < 0)) continue;
    const n = list.length;
    const step = at.length >= 2 ? (at[at.length - 1] - at[at.length - 2] + n) % n || n : 1;
    // 모든 이웃 간격이 같아야 그 목록의 규칙이다.
    let ok = true;
    for (let i = 1; i < at.length; i++) {
      if (((at[i] - at[i - 1] + n) % n || n) !== step) { ok = false; break; }
    }
    if (!ok) continue;
    let cur = at[at.length - 1];
    return () => { cur = (cur + step) % n; return list[cur]; };
  }
  return null;
}

function numberRule(seeds: string[]): AutoFillRule | null {
  const parts = seeds.map(parseNumber);
  if (parts.some((p) => p === null)) return null;
  const ps = parts as NumberParts[];
  const last = ps[ps.length - 1];
  // 앞뒤 글자가 모두 같아야 한 수열이다.
  if (ps.some((p) => p.prefix !== last.prefix || p.suffix !== last.suffix)) return null;
  const pure = last.prefix === '' && last.suffix === '';
  let step: number;
  if (ps.length >= 2) {
    step = last.value - ps[ps.length - 2].value;
    for (let i = 1; i < ps.length; i++) {
      if (Math.abs(ps[i].value - ps[i - 1].value - step) > 1e-9) return null;
    }
  } else {
    // 숫자 하나는 그대로 되풀이, 글자가 섞인 숫자 하나는 1씩 늘린다.
    step = pure ? 0 : 1;
  }
  const decimals = Math.max(...ps.map((p) => p.decimals));
  const padded = ps.some((p) => p.padded);
  const shape = { ...last, decimals };
  let cur = last.value;
  return () => {
    cur = Math.round((cur + step) * 10 ** decimals) / 10 ** decimals;
    return formatNumber(shape, cur, padded);
  };
}

/** 시작 값들로 채우기 규칙을 만든다. 값이 없으면 null. */
export function makeAutoFillRule(seeds: string[]): AutoFillRule | null {
  if (seeds.length === 0) return null;
  const rule = listRule(seeds) ?? numberRule(seeds);
  if (rule) return rule;
  let i = -1;
  return () => { i = (i + 1) % seeds.length; return seeds[i]; };
}

/**
 * 줄마다 칸 글자 목록(`null` 은 빈 칸)을 받아 덮어쓸 값을 낸다.
 * 반환: 줄마다 칸 번호 → 새 글자. 채우지 않으면(첫 칸이 비었으면) null.
 */
export function planAutoFill(lines: (string | null)[][]): Map<number, string>[] | null {
  const first = lines[0]?.[0];
  if (first === null || first === undefined || first === '') return null;
  let rule: AutoFillRule | null = null;
  return lines.map((line) => {
    const out = new Map<number, string>();
    let k = 0;
    if (line[0] !== null && line[0] !== '') {
      const seeds: string[] = [];
      while (k < line.length && line[k] !== null && line[k] !== '') seeds.push(line[k++] as string);
      rule = makeAutoFillRule(seeds);
    }
    for (; k < line.length; k++) {
      if (rule) out.set(k, rule());
    }
    return out;
  });
}
