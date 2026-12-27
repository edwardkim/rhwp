import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { preferHtmlForCellPaste, unsupportedHwpJsonControls } from '../src/engine/hwpjson-paste-guard.ts';

const ctrl = (ci: number, co: string) => ({ cc: 11, ci, co });

test('코어가 아는 제어문자만 있으면 빈 배열', () => {
  const model = JSON.stringify({ bo: [{ ch: [ctrl(1_936_024_420, 'a'), ctrl(1_952_607_264, 'b'), { t: '글자' }] }] });
  assert.deepEqual(unsupportedHwpJsonControls(model), []);
});

test('누름틀(%clk)과 필드 끝은 코어가 안다', () => {
  // 한/글 2020 이 누름틀 문서를 복사할 때 싣는 ci=627272811("%clk")·157510763("	clk")
  const model = JSON.stringify({ bo: [{ ch: [ctrl(627_272_811, 'c'), { t: 'TGT_DPT' }, ctrl(157_510_763, 'd')] }] });
  assert.deepEqual(unsupportedHwpJsonControls(model), []);
});

test('모르는 필드(%hlk 하이퍼링크)가 있으면 그 ctrlId 를 돌려준다', () => {
  const hlk = (0x25 << 24) | (0x68 << 16) | (0x6c << 8) | 0x6b;   // "%hlk"
  const model = JSON.stringify({ bo: [{ ch: [ctrl(1_952_607_264, 'b'), { nested: [ctrl(hlk, 'c')] }] }] });
  assert.deepEqual(unsupportedHwpJsonControls(model), ['%hlk']);
});

test('그리기 개체 안의 ci(cc·co 없음)는 제어문자로 보지 않는다', () => {
  const model = JSON.stringify({ cs: { x: { rc: { ci: 1_234 } } } });
  assert.deepEqual(unsupportedHwpJsonControls(model), []);
});

test('첫 문단을 찾지 못한 모델은 표 칸 편집 명령을 열기 전에 HTML로 보낸다', () => {
  for (const ro of [undefined, {}, { hp: 'missing' }, { hp: 'p', p: null }, { hp: 'constructor' }]) {
    assert.equal(preferHtmlForCellPaste(JSON.stringify({ ro })), true);
  }
});

test('본문이 표 하나뿐인 문단인지 가린다', () => {
  const [section, table] = [ctrl(1_936_024_420, 'a'), ctrl(1_952_607_264, 'b')];
  const body = (ch: object[], np?: string) => JSON.stringify({ ro: { hp: 'p', p: { np, ru: [{ ch }] }, q: {} } });
  assert.equal(preferHtmlForCellPaste(body([section, table, { t: '' }])), true);
  assert.equal(preferHtmlForCellPaste(body([table, { t: '글' }])), false);
  assert.equal(preferHtmlForCellPaste(body([table, table])), false);
  assert.equal(preferHtmlForCellPaste(body([table], 'q')), false);
  assert.equal(preferHtmlForCellPaste(body([{ t: '글' }])), false);
});

test('JSON 이 아니면 null', () => {
  assert.equal(unsupportedHwpJsonControls('{깨진'), null);
});

test('글자 안 탭(cc=9)은 코어가 알고, 모르는 특수 문자는 cc 번호로 돌려준다', () => {
  const tab = { cc: 9, wi: 1820, le: 0, ty: 1 };
  assert.deepEqual(unsupportedHwpJsonControls(JSON.stringify({ x: { ch: [{ t: '가' }, tab] } })), []);
  const odd = { cc: 24 };
  assert.deepEqual(unsupportedHwpJsonControls(JSON.stringify({ x: { ch: [odd, tab] } })), ['cc:24']);
});

test('각주·미주·자동 번호·머리말·꼬리말·수식·책갈피·글자 겹치기·감추기를 코어로 보낸다(#9172)', () => {
  const ids = [1_718_493_216, 1_701_716_000, 1_635_020_399, 1_751_474_532, 1_718_579_060, 1_701_930_340, 1_651_469_165, 1_952_673_907, 1_885_825_124];
  const model = JSON.stringify({ bo: [{ ch: ids.map((ci, i) => ctrl(ci, `c${i}`)) }] });
  assert.deepEqual(unsupportedHwpJsonControls(model), []);
});


test('메모 시작과 끝을 포함한 실제 한컴 문서 모델을 허용한다(#9172)', () => {
  const model = JSON.stringify({ bo: [{ ch: [ctrl(623_209_829, 'm'), { t: '앵커' }, ctrl(2_452_837, 'e')] }] });
  assert.deepEqual(unsupportedHwpJsonControls(model), []);
});


test('실제 한/글 2020 클립보드의 양쪽·짝수·홀수 꼬리말을 허용한다(#9172)', () => {
  for (let apply = 0; apply < 3; apply++) {
    const url = new URL(`../../tests/fixtures/issue_9172/footer-${apply}-clipboard-2020.html`, import.meta.url);
    const html = readFileSync(url, 'utf8');
    const model = html.split('[data-hwpjson]')[1].split('-->')[0].trim();
    assert.deepEqual(unsupportedHwpJsonControls(model), []);
  }
});
