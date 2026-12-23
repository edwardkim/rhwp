import test from 'node:test';
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import koCatalog from '../src/i18n/locales/ko.ts';
import enCatalog from '../src/i18n/locales/en.ts';
import { setLocale } from '../src/i18n/core.ts';
import { formatDiffTitle } from '../src/compare/diff-display-label.ts';

const ko: Record<string, string> = koCatalog;
const en: Record<string, string> = enCatalog;
const root = fileURLToPath(new URL('../', import.meta.url));

test('한·영 카탈로그 키와 자리표시자는 일치해야 한다', () => {
  assert.deepEqual(Object.keys(ko).sort(), Object.keys(en).sort());
  for (const key of Object.keys(ko)) {
    assert.ok(en[key].trim(), `Empty English translation: ${key}`);
    const placeholders = (s: string) => [...s.matchAll(/\{\w+\}/g)].map(m => m[0]).sort();
    assert.deepEqual(placeholders(en[key]), placeholders(ko[key]), key);
  }
});

function sourceFiles(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap(
    entry => entry.isDirectory() ? sourceFiles(join(dir, entry.name)) : [join(dir, entry.name)],
  );
}

test('메뉴·툴바와 정적 번역 호출의 키는 두 카탈로그에 있어야 한다', () => {
  const html = readFileSync(join(root, 'index.html'), 'utf8');
  for (const match of html.matchAll(/data-i18n(?:-[\w-]+)?="([^"]+)"/g)) {
    assert.ok(match[1] in ko && match[1] in en, `Missing markup translation: ${match[1]}`);
  }
  // Menu labels are display text. Exclude icon/shortcut spans and dynamic containers.
  for (const match of html.matchAll(/<span\b([^>]*\bclass="[^"]*\bmd-label\b[^"]*"[^>]*)>([^<]*)<\/span>/g)) {
    if (/[가-힣]/.test(match[2])) {
      assert.ok(/\bdata-i18n(?:-lines)?="/.test(match[1]), `Untranslated menu label: ${match[2]}`);
    }
  }
  for (const file of sourceFiles(join(root, 'src')).filter(x => /\.tsx?$/.test(x) && !x.includes('/i18n/locales/'))) {
    const source = readFileSync(file, 'utf8');
    if (!/from\s*['"][^'"]*i18n\/index/.test(source)) continue;
    for (const match of source.matchAll(/\b(?:t|i18nText|uiText)\(\s*['"]([\w.-]+)['"]\s*(?=[,)])/g)) {
      assert.ok(match[1] in ko && match[1] in en, `${file}: missing translation ${match[1]}`);
    }
  }
});

test('비교 결과의 표시 제목만 영어로 바꾸고 원본 제목은 유지한다', () => {
  const raw = '표 텍스트 변경(구조변경 동반, 3셀)';
  try {
    setLocale('en');
    assert.equal(formatDiffTitle(raw), 'Table: Text changed (With structural changes, 3 cells)');
    assert.equal(formatDiffTitle('문단 추가 (구역 0, 문단 2)'), 'Paragraph added (Section 0, paragraph 2)');
    setLocale('ko');
    assert.equal(formatDiffTitle(raw), raw);
  } finally {
    setLocale('ko');
  }
});
