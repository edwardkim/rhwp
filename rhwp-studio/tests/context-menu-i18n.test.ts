import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import en from '../src/i18n/locales/en.ts';
import ko from '../src/i18n/locales/ko.ts';

// [#5852] 본문 우클릭 메뉴 문구는 커맨드 레지스트리 라벨이나 menu.context.* 키에서만 온다.
const sources = ['input-handler.ts', 'input-handler-mouse.ts']
  .map((name) => readFileSync(new URL(`../src/engine/${name}`, import.meta.url), 'utf8'));

test('우클릭 메뉴 label 에 한국어를 직접 쓰지 않는다', () => {
  const hardcoded = sources.flatMap((src) => src.match(/^.*\blabel: .*'[^'\n]*[가-힣][^'\n]*'.*$/gm) ?? []);
  assert.deepEqual(hardcoded, []);
});

test('menu.context.* 키는 ko·en 카탈로그에 모두 있고 영어 값에 한글이 없다', () => {
  const used = sources.flatMap((src) => [...src.matchAll(/t\('(menu\.context\.[^']+)'\)/g)].map((m) => m[1]));
  const keys = (catalog: object) => Object.keys(catalog).filter((key) => key.startsWith('menu.context.')).sort();
  assert.deepEqual([...new Set(used)].sort(), keys(ko));
  assert.deepEqual(keys(en), keys(ko));
  for (const key of keys(en)) assert.doesNotMatch((en as Record<string, string>)[key], /[가-힣]/, key);
});
