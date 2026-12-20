import { enclosedPua } from '../../core/enclosed-pua.ts';

// 일반 glyph replay의 문자 범위 계약. 조합/형식 문자와 복합 script는 계속 shaping 경로로 보낸다.
const COMPLEX_SHAPING_UNICODE_CATEGORY = /[\p{M}\p{Cf}\p{Emoji_Modifier}]/u;
const STANDALONE_PICTOGRAPH = /\p{Extended_Pictographic}/u;

export function textRequiresComplexShaping(text: string): boolean {
  for (const character of text) {
    const codePoint = character.codePointAt(0) ?? 0;
    const isOldHangul = (codePoint >= 0x1100 && codePoint <= 0x11ff)
      || (codePoint >= 0xa960 && codePoint <= 0xa97f)
      || (codePoint >= 0xd7b0 && codePoint <= 0xd7ff);
    if (isOldHangul || enclosedPua(codePoint)) continue;

    const nominalGlyphReplayIsSafe = codePoint <= 0x02ff
      || (codePoint >= 0x0370 && codePoint <= 0x058f)
      || (codePoint >= 0x1e00 && codePoint <= 0x1fff)
      || (codePoint >= 0x2000 && codePoint <= 0x2fff)
      || (codePoint >= 0x2e80 && codePoint <= 0xd7af)
      || (codePoint >= 0xe000 && codePoint <= 0xf8ff)
      || (codePoint >= 0xf900 && codePoint <= 0xfb06)
      || (codePoint >= 0xfe10 && codePoint <= 0xfe1f)
      || (codePoint >= 0xfe30 && codePoint <= 0xfe6f)
      || (codePoint >= 0xff00 && codePoint <= 0xffef)
      // Counting rods and tally marks are independent numeric glyphs.
      || (codePoint >= 0x1d360 && codePoint <= 0x1d378)
      || (codePoint >= 0x1d400 && codePoint <= 0x1d7ff)
      // 단독 그림문자는 명목 글리프로 그린다. VS·ZWJ·피부색 결합은 별도 shaping이 필요하다.
      || STANDALONE_PICTOGRAPH.test(character)
      // 기존 그림자 원형 기호는 Extended_Pictographic 속성이 없는 일반 기호다.
      || (codePoint >= 0x1f53e && codePoint <= 0x1f53f)
      // Wingdings bdash2의 단독 표시 기호. 아래 결합 문자 가드는 그대로 유지한다.
      || codePoint === 0x1f8ad
      // 보충 사설 사용 영역도 BMP 사설 영역과 같이 공급된 단일 글리프를 재생한다.
      // 결합 문자·변형 선택자·연결자는 아래 범주 검사에서 계속 보류한다.
      || (codePoint >= 0xf0000 && codePoint <= 0xffffd)
      || (codePoint >= 0x100000 && codePoint <= 0x10fffd)
      || (codePoint >= 0x20000 && codePoint <= 0x323af);
    if (!nominalGlyphReplayIsSafe || COMPLEX_SHAPING_UNICODE_CATEGORY.test(character)) {
      return true;
    }
  }
  return false;
}
