/**
 * 외부 HTML 붙여넣기에서 흰 종이에 안 보이게 될 색을 걷어 낸다.
 *
 * WebKit 은 paste 사건의 text/html 을 다시 직렬화하면서 문서 기본 글자색을 인라인한다.
 * 다크 화면에서는 색 지정이 없던 글도 `color: rgb(255,255,255)` 가 된다. 다크 페이지를 복사한
 * HTML 은 어두운 배경까지 싣는데, 코어는 표 칸이 아닌 배경을 옮기지 않아 글만 밝게 남는다.
 * 그래서 어두운 칸 밖에서는 밝은 무채색 글자색과 어두운 배경을 지운다. 그 밖의 색은 그대로 둔다.
 */

type Rgb = [number, number, number];

interface Level {
  name: string;
  darkCell: boolean;
  /** 코어가 읽지 않는 요소(td·table·div 등)에 적혀 따로 넘겨줘야 하는 밝은 색. */
  carried: string | null;
}

const TAG = /<(\/?)([a-zA-Z][\w:-]*)((?:[^<>"']|"[^"]*"|'[^']*')*)>/g;
const STYLE = /(\sstyle\s*=\s*)("[^"]*"|'[^']*')/i;
const VOID = new Set(['br', 'img', 'meta', 'hr', 'input', 'col', 'link', 'wbr']);
/** 코어가 style 의 글자색을 안쪽 글에 이어 주는 요소. */
const CORE_READS = new Set(['p', 'span', 'li', 'b', 'strong', 'i', 'em', 'u']);

function parseColor(value: string): Rgb | null {
  const css = value.replace(/!important/i, '').trim().toLowerCase();
  if (css === 'white') return [255, 255, 255];
  if (css === 'black') return [0, 0, 0];
  const hex = /^#([0-9a-f]{3}|[0-9a-f]{6})\b/.exec(css)?.[1];
  if (hex) {
    const full = hex.length === 3 ? [...hex].map((c) => c + c).join('') : hex;
    return [0, 2, 4].map((i) => parseInt(full.slice(i, i + 2), 16)) as Rgb;
  }
  const parts = /rgba?\(([^)]*)\)/.exec(css)?.[1].split(/[\s,/]+/).filter(Boolean).map(Number);
  if (!parts || parts.length < 3 || parts.some(Number.isNaN) || parts[3] === 0) return null;
  return [parts[0], parts[1], parts[2]];
}

function luminance(rgb: Rgb): number {
  const [r, g, b] = rgb.map((v) => {
    const c = v / 255;
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

/** 흰 종이와의 대비가 1.75 에 못 미치는 무채색. 노랑 같은 유채색은 뜻 있는 색으로 본다. */
function fadesOnPaper(value: string): boolean {
  const rgb = parseColor(value);
  if (!rgb) return false;
  return Math.max(...rgb) - Math.min(...rgb) <= 48 && 1.05 / (luminance(rgb) + 0.05) < 1.75;
}

/** 검은 글자가 읽히지 않는 배경. */
function isDarkBackground(value: string): boolean {
  const rgb = parseColor(value);
  return !!rgb && (luminance(rgb) + 0.05) / 0.05 < 4.5;
}

/** `&quot;` 의 `;` 에서는 끊지 않고 style 을 선언 단위로 나눈다. */
function declarations(style: string): { property: string; value: string; raw: string }[] {
  return (style.match(/(?:&#?\w+;|[^;])+/g) ?? []).map((raw) => {
    const colon = raw.indexOf(':');
    return {
      property: raw.slice(0, Math.max(colon, 0)).trim().toLowerCase(),
      value: raw.slice(colon + 1).trim(),
      raw,
    };
  });
}

export function dropInvisibleColors(html: string): string {
  const stack: Level[] = [];
  let out = '';
  let index = 0;

  const text = (chunk: string): string => {
    const top = stack[stack.length - 1];
    if (!top?.darkCell || !top.carried || !chunk.trim()) return chunk;
    return `<span style="color:${top.carried}">${chunk}</span>`;
  };

  for (const match of html.matchAll(TAG)) {
    const [tag, slash, rawName, attrs] = match;
    out += text(html.slice(index, match.index));
    index = match.index + tag.length;
    const name = rawName.toLowerCase();

    if (slash) {
      const open = stack.map((level) => level.name).lastIndexOf(name);
      if (open >= 0) stack.length = open;
      out += tag;
      continue;
    }

    const style = STYLE.exec(attrs);
    const decls = style ? declarations(style[2].slice(1, -1)) : [];
    const color = decls.filter((d) => d.property === 'color').pop()?.value ?? null;
    const isBackground = (property: string) => property === 'background-color' || property === 'background';
    const parent = stack[stack.length - 1];
    const darkCell =
      !!parent?.darkCell ||
      ((name === 'td' || name === 'th') &&
        decls.some((d) => isBackground(d.property) && isDarkBackground(d.value)));

    let carried = parent?.carried ?? null;
    if (color !== null) {
      carried = !CORE_READS.has(name) && fadesOnPaper(color) ? color.replace(/"/g, '') : null;
    }
    if (!VOID.has(name) && !attrs.trimEnd().endsWith('/')) stack.push({ name, darkCell, carried });

    if (darkCell) {
      out += tag;
      continue;
    }
    const kept = decls.filter(
      (d) =>
        !(d.property === 'color' && fadesOnPaper(d.value)) &&
        !(isBackground(d.property) && isDarkBackground(d.value)),
    );
    let next = attrs;
    if (style && kept.length !== decls.length) {
      const quote = style[2][0];
      const body = kept.map((d) => d.raw.trim()).join('; ');
      next = attrs.replace(STYLE, () => `${style[1]}${quote}${body}${quote}`);
    }
    if (name === 'font') {
      next = next.replace(/\scolor\s*=\s*("[^"]*"|'[^']*'|[^\s>]+)/i, (attr, value: string) =>
        fadesOnPaper(value.replace(/["']/g, '')) ? '' : attr,
      );
    }
    out += `<${rawName}${next}>`;
  }
  return out + text(html.slice(index));
}
