import { enclosedPua, enclosedPuaInnerText } from '../../core/enclosed-pua.ts';

// Rust composer/pua_surface.inc.rs의 pua_overlap_digit, pua_overlap_number_border와 같은 순서.
// 테두리 번호 1~4는 각각 원, 반전 원, 사각형, 반전 사각형이다.
const OVERLAP_TENS_BASES = [0xF0288, 0xF029C, 0xF02B9, 0xF02D6] as const;

export function decodeOverlapNumber(chars: readonly string[]): { text: string; border: number } | null {
  const groups = ['', '', ''];
  let border = 1;
  for (const [index, ch] of chars.entries()) {
    const cp = ch.codePointAt(0) ?? 0;
    const block = OVERLAP_TENS_BASES.findIndex(base => cp > base && cp <= base + 19);
    if (block >= 0) {
      if (index === 0) border = block + 1;
      const offset = cp - OVERLAP_TENS_BASES[block];
      if (offset <= 9) groups[0] += offset;
      else groups[1] += offset - 10;
    } else if (cp >= 0xF0491 && cp <= 0xF0499) {
      groups[0] += cp - 0xF0490;
    } else if (cp >= 0xF049A && cp <= 0xF04A3) {
      groups[1] += cp - 0xF049A;
    } else if (cp >= 0xF04A4 && cp <= 0xF04AD) {
      groups[2] += cp - 0xF04A4;
    } else {
      // 자리별 조합이 우선이다. 그 밖의 단일 네모 숫자는 글꼴에서 PUA를
      // 찾지 않고 Canvas2D의 boxed_pua_char_overlap_semantics와 같이 그린다.
      const glyph = chars.length === 1 ? enclosedPua(cp) : null;
      if (glyph?.kind === 'boxedNumber') return { text: enclosedPuaInnerText(glyph), border: 3 };
      return null;
    }
  }
  return chars.length ? { text: groups.join(''), border } : null;
}
