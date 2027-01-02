import assert from 'node:assert/strict';
import test from 'node:test';
import {supplySweepSymbolFont} from '../export-wasm-png-for-sweep.mjs';
import {createPageTextFonts} from '../visual-sweep-font-registration.mjs';

test('기호 글꼴은 내장·명시 후보가 없을 때만 한 번 공급한다', () => {
  const explicit = [{families: ['Other', 'NOTO SANS SYMBOLS2']}];
  const urls = new Map();
  supplySweepSymbolFont(explicit, urls);
  assert.equal(explicit.length, 1);
  assert.equal(urls.size, 0);
  const faces = [];
  supplySweepSymbolFont(faces, urls);
  supplySweepSymbolFont(faces, urls);
  assert.equal(faces.length, 1);
  assert.deepEqual(faces[0].families, ['Noto Sans Symbols2']);
  assert.equal(urls.get(faces[0].url), faces[0]);
  assert.equal(faces[0].sourceKind, 'bundled');
});

function render(requests) {
  // 제한된 공급량에서 다른 쪽의 제목을 먼저 등록하면 본문 뒤 후보가 밀린다.
  const active = new Map();
  const owner = {clearTextFontFamily: family => active.delete(family)};
  const registry = createPageTextFonts(owner);
  let calls = 0;
  for (const [family, face] of [['Title', 1], ['Body', 2], ['Body', 3], ['Alias', 4]]) {
    registry.add(family, () => {
      calls++;
      if (active.has(family.toLowerCase()) || active.size < 2) {
        const key = family.toLowerCase();
        active.set(key, [...(active.get(key) ?? []), face]);
      }
    });
  }
  const plan = registry.plan(new Map(requests.map(([number, families]) => [number, new Set(families)])));
  const outputs = new Map();
  for (const number of plan.pages) {
    plan.select(number);
    outputs.set(number, [...active.values()].flat());
  }
  assert.throws(() => plan.select(999));
  return {outputs, calls};
}

test('선택 범위와 요청 순서에 관계없이 해당 쪽의 후보만 기존 공급 순서로 등록한다', () => {
  const body = [3, ['alias', 'body']];
  const single = render([body]).outputs.get(3);
  assert.deepEqual(single, [2, 3, 4]);
  for (const pages of [[[1, ['title']], body], [body, [1, ['title']]]]) {
    const {outputs} = render(pages);
    assert.deepEqual(outputs.get(1), [1]);
    assert.deepEqual(outputs.get(3), single);
  }
});

test('같은 공급 순서를 공유하고 빈 쪽에서는 앞 쪽의 프로그램을 남기지 않는다', () => {
  const {outputs, calls} = render([[1, ['body']], [2, []], [3, ['unknown', 'body']]]);
  assert.equal(calls, 2);
  assert.deepEqual(outputs.get(1), [2, 3]);
  assert.deepEqual(outputs.get(2), []);
  assert.deepEqual(outputs.get(3), [2, 3]);
});
