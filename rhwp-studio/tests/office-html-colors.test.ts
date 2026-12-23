import test from 'node:test';
import assert from 'node:assert/strict';
import { dropInvisibleColors } from '../src/engine/office-html-colors.ts';

// WebKit 이 다크 화면에서 색 없는 <p> 를 paste 사건에 넘기는 실제 형태(줄인 것).
const webkitDark =
  '<p style="caret-color: rgb(255, 255, 255); color: rgb(255, 255, 255); font-weight: 400;">' +
  'plain <span style="color: rgb(208, 0, 0);">red</span></p>';

test('다크 화면의 기본 글자색은 지우고 명시한 색은 둔다', () => {
  const out = dropInvisibleColors(webkitDark);
  assert.equal(
    out,
    '<p style="caret-color: rgb(255, 255, 255); font-weight: 400">plain <span style="color: rgb(208, 0, 0);">red</span></p>',
  );
});

test('반투명 흰색과 다크 페이지의 밝은 회색·어두운 배경을 지운다', () => {
  const out = dropInvisibleColors(
    '<span style="color: rgba(255, 255, 255, 0.847);">a</span>' +
      "<span style='font-family: &quot;A B&quot;; color: #e8e8e8; background-color: rgb(30, 30, 30);'>b</span>",
  );
  assert.ok(!/(^|[; "'])color:/.test(out), out);
  assert.ok(!out.includes('background'), out);
  assert.ok(out.includes('font-family: &quot;A B&quot;'), out);
});

test('보이는 색·밝은 유채색·밝은 배경은 건드리지 않는다', () => {
  const html =
    '<p style="color: rgb(0, 0, 0); background-color: rgb(255, 255, 255)">' +
    '<span style="color: #ffff00">y</span><span style="color: #888888">g</span></p>';
  assert.equal(dropInvisibleColors(html), html);
});

test('어두운 표 칸의 흰 글자는 남기고, 칸에만 적힌 색은 글에 넘긴다', () => {
  const inSpan = '<table><tr><td style="background:#000000"><span style="color:#ffffff">a</span></td></tr></table>';
  assert.equal(dropInvisibleColors(inSpan), inSpan);
  const onCell = dropInvisibleColors(
    '<table style="color: rgb(255, 255, 255)"><tr><td style="background-color: rgb(0, 0, 0)">a</td><td>b</td></tr></table>',
  );
  assert.ok(onCell.includes('<span style="color:rgb(255, 255, 255)">a</span></td>'), onCell);
  assert.ok(onCell.includes('<td>b</td>'), onCell);
  assert.ok(onCell.startsWith('<table style="">'), onCell);
});
