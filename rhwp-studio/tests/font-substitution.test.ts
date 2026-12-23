// 관계형: 승인된 로컬 face·공개 공급·문서 대체의 선택 순서와 중복 제거를 검사한다.
// 주석 갱신: 2026-12-23 16:38 KST. 직전 파일 변경: 5feccb130e0f695de0046d994c060130fa3e928e (2026-11-06 09:56:59 +09:00). 실물 페이지의 px 위치나 시각 일치율을 고정하지 않는다.
import test from 'node:test';
import assert from 'node:assert/strict';

import { getDetectedOSFonts } from '../src/core/font-loader.ts';
import {
  fontFamilyChainForDisplay,
  fontFamilyWithFallback,
  ordinaryTextFontFamilies,
  resolveFont,
} from '../src/core/font-substitution.ts';

test('resolveFont는 기존 웹 대체 글꼴 해소를 유지한다', () => {
  assert.equal(resolveFont('휴먼명조', 0, 0), 'HY신명조');
  assert.equal(resolveFont('신명 중고딕', 0, 0), 'HY중고딕');
});

test('fontFamilyChainForDisplay는 미승인 로컬 글꼴명을 웹 대체 글꼴보다 앞에 두지 않는다', () => {
  const chain = fontFamilyChainForDisplay('휴먼명조', 0, 0);

  assert.match(chain, /^"HY신명조"/);
  assert.doesNotMatch(chain, /"휴먼명조"/);
  assert.match(chain, /"Noto Serif KR"/);
  assert.match(chain, /, serif, "Segoe UI Emoji", "Noto Emoji", "Noto Color Emoji"$/);
});

test('fontFamilyChainForDisplay는 확인된 로컬 글꼴을 웹 대체 글꼴보다 앞에 둔다', () => {
  const chain = fontFamilyChainForDisplay('휴먼명조', 0, 0, {
    confirmedLocalFonts: ['휴먼명조'],
  });

  assert.match(chain, /^"휴먼명조", "HY신명조"/);
  assert.match(chain, /"Noto Serif KR"/);
  assert.match(chain, /, serif, "Segoe UI Emoji", "Noto Emoji", "Noto Color Emoji"$/);
});

test('fontFamilyChainForDisplay는 등록 웹폰트도 시스템 fallback을 붙인다', () => {
  const chain = fontFamilyChainForDisplay('함초롬바탕', 0, 0);

  assert.match(chain, /^"함초롬바탕"/);
  assert.match(chain, /"Noto Serif KR"/);
  assert.match(chain, /, serif, "Segoe UI Emoji", "Noto Emoji", "Noto Color Emoji"$/);
});

test('fontFamilyChainForDisplay는 중복 없이 generic font를 그대로 처리한다', () => {
  assert.equal(fontFamilyChainForDisplay('serif', 0, 0), 'serif');
  assert.equal(
    fontFamilyChainForDisplay('없는글꼴', 0, 0),
    '"Malgun Gothic", "Apple SD Gothic Neo", "Noto Sans KR", "Pretendard", "Noto Sans Symbols2", "함초롬바탕", "D2Coding", sans-serif, "Segoe UI Emoji", "Noto Emoji", "Noto Color Emoji"',
  );
  assert.equal(
    fontFamilyChainForDisplay('없는글꼴', 0, 0, { confirmedLocalFonts: ['없는글꼴'] }),
    '"없는글꼴", "Malgun Gothic", "Apple SD Gothic Neo", "Noto Sans KR", "Pretendard", "Noto Sans Symbols2", "함초롬바탕", "D2Coding", sans-serif, "Segoe UI Emoji", "Noto Emoji", "Noto Color Emoji"',
  );
});

test('fontFamilyWithFallback 기존 helper는 동일한 fallback 계열을 사용한다', () => {
  assert.equal(
    fontFamilyWithFallback('굴림체'),
    '"굴림체", "GulimChe", "D2Coding", "Noto Sans Mono", "Noto Sans Symbols2", "함초롬바탕", monospace, "Segoe UI Emoji", "Noto Emoji", "Noto Color Emoji"',
  );
});

test('KoPub바탕체 weight face는 고정폭이 아니라 비례폭 serif로 분류한다', () => {
  for (const fontName of [
    'KoPub바탕체 Light',
    'KoPub바탕체 Medium',
    'KoPub바탕체 Bold',
    'KoPubBatang Light',
    'KoPubBatang Medium',
    'KoPubBatang Bold',
  ]) {
    const chain = fontFamilyChainForDisplay(fontName, 0, 0);
    assert.match(chain, new RegExp(`^"${fontName}", "Batang"`, 'u'), fontName);
    assert.match(chain, /"Noto Serif KR"/u, fontName);
    assert.match(chain, /, serif, "Segoe UI Emoji"/u, fontName);
    assert.doesNotMatch(chain, /monospace/u, fontName);
  }
});

test('정부상징은 확인된 원본, 확인된 successor, 문서 대체 face 순서를 따른다', () => {
  // 관계형 공급 계약: 실물 페이지의 px 고정 검사가 아니다.
  // #4800의 원본 우선은 유지한다. 무관한 Government_16040911 웹 공급을
  // 제거했으므로, 설치되지 않은 원본 이름을 등록 웹폰트처럼 선두에 두지 않는다.
  const legacy = '정부상징 부처명_16040911';
  const documentFallbackFamilies = ['한컴바탕'];

  const exact = fontFamilyChainForDisplay(legacy, 1, 0, {
    confirmedLocalFonts: [legacy, '대한민국정부상징체 R'],
    documentFallbackFamilies,
  });
  assert.match(exact, /^"정부상징 부처명_16040911", "대한민국정부상징체 R", "한컴바탕"/u);

  const successor = fontFamilyChainForDisplay(legacy, 1, 0, {
    confirmedLocalFonts: ['대한민국정부상징체 R'],
    documentFallbackFamilies,
  });
  assert.match(successor, /^"대한민국정부상징체 R", "한컴바탕"/u);
  assert.doesNotMatch(successor, /"정부상징 부처명_16040911"/u);

  const documentSubstitute = fontFamilyChainForDisplay(legacy, 1, 0, {
    confirmedLocalFonts: [],
    documentFallbackFamilies,
  });
  assert.match(documentSubstitute, /^"한컴바탕"/u);
  assert.doesNotMatch(documentSubstitute, /"정부상징 부처명_16040911"|Government_16040911/u);
});

test('ROKG successor는 정부상징 legacy 이름에만 적용한다', () => {
  const chain = fontFamilyChainForDisplay('일반 제목체', 1, 0, {
    confirmedLocalFonts: ['ROKG'],
  });

  assert.doesNotMatch(chain, /ROKG/u);
});

test('stand-in 웹폰트만 있는 legacy 이름은 설치된 치환 대상 face를 앞에 둔다', () => {
  // `한양중고딕`은 studio 공급 카탈로그에 있어 resolveFont가 그대로 돌려준다.
  // 그 공급은 번들 Noto Sans KR stand-in이므로 설치 face `HY중고딕`이 먼저 와야 한다.
  const installed = fontFamilyChainForDisplay('한양중고딕', 0, 0, {
    confirmedLocalFonts: ['HY중고딕'],
  });
  assert.match(installed, /^"HY중고딕", "한양중고딕", "Malgun Gothic"/u);
  assert.match(installed, /, sans-serif, "Segoe UI Emoji"/u);
});

test('치환 대상이 설치돼 있지 않으면 legacy 이름의 기존 체인을 유지한다', () => {
  const chain = fontFamilyChainForDisplay('한양중고딕', 0, 0, {
    confirmedLocalFonts: [],
  });

  assert.equal(
    chain,
    '"한양중고딕", "Malgun Gothic", "Apple SD Gothic Neo", "Noto Sans KR", "Pretendard", "Noto Sans Symbols2", "함초롬바탕", "D2Coding", sans-serif, "Segoe UI Emoji", "Noto Emoji", "Noto Color Emoji"',
  );
});

test('명시적으로 빈 local face 목록은 이전 OS 감지 결과를 사용하지 않는다', () => {
  const detected = getDetectedOSFonts() as Set<string>;
  detected.add('HY중고딕');
  detected.add('HYGothic-Medium');
  try {
    // 저장된 사용자 감지가 없으면 과거 OS 존재 관측을 승인으로 취급하지 않는다.
    assert.doesNotMatch(fontFamilyChainForDisplay('HYGothic-Medium', 0, 0), /^"HYGothic-Medium"/u);
    const chain = fontFamilyChainForDisplay('한양중고딕', 0, 0, {
      confirmedLocalFonts: [],
    });
    assert.doesNotMatch(chain, /HY중고딕/u);
  } finally {
    detected.delete('HY중고딕');
    detected.delete('HYGothic-Medium');
  }
});

test('요청 이름 자체가 설치돼 있으면 치환 대상을 앞에 두지 않는다', () => {
  const chain = fontFamilyChainForDisplay('굴림', 0, 0, {
    confirmedLocalFonts: ['굴림', '새굴림'],
  });

  assert.match(chain, /^"굴림"/u);
});


test('일반 글리프 후보는 문서 순서를 유지하고 본문과 generic 뒤에 그림문자 글꼴을 준비한다', () => {
  const candidates = ordinaryTextFontFamilies('"함초롬바탕", "Document Substitute"');
  assert.deepEqual(candidates.slice(0, 2), ['함초롬바탕', 'Document Substitute']);
  assert.ok(candidates.indexOf('Noto Serif KR') < candidates.indexOf('Segoe UI Emoji'));
  assert.deepEqual(candidates.slice(-4), ['serif', 'Segoe UI Emoji', 'Noto Emoji', 'Noto Color Emoji']);
  const chain = ordinaryTextFontFamilies(fontFamilyWithFallback('함초롬바탕'));
  assert.equal(chain.length, new Set(chain).size);
  assert.deepEqual(ordinaryTextFontFamilies(''), []);
});
