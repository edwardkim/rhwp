import test from 'node:test';
import assert from 'node:assert/strict';

import { pageSpanCovers, visibleSelectionRange as compute } from '../src/engine/visible-selection-range.ts';

/** 쪽마다 문단 30개가 든 200쪽 문서 */
const PAGES = 200;
const PER_PAGE = 30;
const pageStart = (page: number) => ({ sectionIndex: 0, paragraphIndex: page * PER_PAGE });
const at = (paragraphIndex: number, charOffset = 0, sectionIndex = 0) => ({ sectionIndex, paragraphIndex, charOffset });
type Compute = Parameters<typeof compute>;
/** 문단이 쪽 순서대로 놓인 문서. 순서가 어긋나는 배치는 firstPageOf 를 따로 준다. */
const visibleSelectionRange = (start: Compute[0], end: Compute[1], visible: Compute[2], count: Compute[3],
  startOf: Compute[4], firstPageOf: Compute[5] = () => count) => compute(start, end, visible, count, startOf, firstPageOf);
const first = at(0);
const last = at(PAGES * PER_PAGE - 1, 12);

test('긴 선택은 보이는 쪽 앞뒤 2쪽의 문단만 계산한다', () => {
  const asked: number[] = [];
  const { range, pages } = visibleSelectionRange(first, last, [100, 101], PAGES, page => {
    asked.push(page);
    return pageStart(page);
  });
  assert.deepEqual(range, { start: at(97 * PER_PAGE), end: at(104 * PER_PAGE + 1) });
  assert.deepEqual(pages, { from: 98, to: 103 });
  assert.deepEqual(asked, [97, 98, 99, 100, 101, 102, 103, 104], '쪽 시작도 주변 쪽만 조회한다');
});

test('어느 쪽을 보든 담았다고 한 쪽의 문단은 모두 계산 범위에 든다', () => {
  for (let page = 0; page < PAGES; page++) {
    const visible = page + 1 < PAGES ? [page, page + 1] : [page];
    const { range, pages } = visibleSelectionRange(first, last, visible, PAGES, pageStart);
    assert.ok(range && pages && pageSpanCovers(pages, visible), `${page}쪽`);
    assert.ok(range.start.paragraphIndex <= pages.from * PER_PAGE, `${page}쪽 시작`);
    assert.ok(range.end.paragraphIndex > (pages.to + 1) * PER_PAGE - 1 || range.end === last, `${page}쪽 끝`);
  }
});

test('문서 처음·끝에서는 선택의 원래 끝점을 그대로 쓴다', () => {
  const top = visibleSelectionRange(first, last, [0], PAGES, pageStart);
  assert.equal(top.range?.start, first);
  assert.deepEqual(top.pages, { from: 0, to: 2 });
  const bottom = visibleSelectionRange(first, last, [PAGES - 1], PAGES, pageStart);
  assert.equal(bottom.range?.end, last);
  assert.deepEqual(bottom.pages, { from: PAGES - 3, to: PAGES - 1 });
});

test('선택이 화면 주변에 다 들어오면 좁히지 않는다', () => {
  const start = at(100 * PER_PAGE + 1, 4);
  const end = at(101 * PER_PAGE + 2, 3);
  assert.deepEqual(visibleSelectionRange(start, end, [100, 101], PAGES, pageStart), { range: { start, end }, pages: null });
  const paragraph = at(5, 9000);
  assert.equal(visibleSelectionRange(at(5), paragraph, [100], PAGES, pageStart).pages, null, '한 문단 선택');
});

test('선택이 화면 밖이면 그릴 것이 없고, 스크롤해 돌아올 때를 위해 쪽 범위를 남긴다', () => {
  for (const [start, end] of [[at(0), at(300, 3)], [at(5000), at(5900, 3)]]) {
    assert.deepEqual(visibleSelectionRange(start, end, [100], PAGES, pageStart), { range: null, pages: { from: 98, to: 102 } });
  }
});

test('여러 쪽에 걸친 문단이 위 경계에 걸리면 통째로 담는다', () => {
  const longTable = (page: number) => ({ sectionIndex: 0, paragraphIndex: page < 100 ? page : page <= 110 ? 100 : page - 10 });
  const { range } = visibleSelectionRange(at(0), at(180, 1), [102], PAGES, longTable);
  assert.deepEqual(range, { start: at(99), end: at(101) });
});

test('밀린 표의 뒤 문단이 앞 쪽을 먼저 채웠으면 그 문단들까지 담는다', () => {
  // 102쪽에 안 들어간 표(문단 3060)는 103쪽에 놓이고, 뒤 문단 3061~3063·3065 가 102쪽의 남은 자리를 채운다.
  const placed = new Map([[3061, 102], [3062, 102], [3065, 102]]);
  const asked: number[] = [];
  const { range, pages } = visibleSelectionRange(first, last, [100], PAGES,
    page => pageStart(page === 103 ? 102 : page), paragraph => {
      asked.push(paragraph);
      return paragraph === 3063 ? null : placed.get(paragraph) ?? 104;
    });
  assert.deepEqual(range?.end, at(3066));
  assert.deepEqual(pages, { from: 98, to: 102 });
  assert.deepEqual(asked, Array.from({ length: 13 }, (_, i) => 3061 + i), '연달아 8문단이 뒤 쪽이면 멈춘다');
});

test('앞 쪽을 채운 문단을 찾다가 선택 끝에 닿으면 선택의 끝점을 쓴다', () => {
  const end = at(3063, 4);
  const { range } = visibleSelectionRange(first, end, [100], PAGES,
    page => pageStart(page === 103 ? 102 : page), () => 102);
  assert.equal(range?.end, end);
});

test('이웃 구역의 쪽은 경계로 쓰지 않는다', () => {
  // 100쪽부터 두 번째 구역
  const twoSections = (page: number) => page < 100
    ? pageStart(page) : { sectionIndex: 1, paragraphIndex: (page - 100) * PER_PAGE };
  const end = at(100 * PER_PAGE - 1, 5);
  assert.deepEqual(visibleSelectionRange(first, end, [98, 99], PAGES, twoSections),
    { range: { start: at(95 * PER_PAGE), end }, pages: { from: 96, to: PAGES - 1 } });
  const start = at(0, 0, 1);
  const sectionEnd = at(3000 - 1, 5, 1);
  assert.deepEqual(visibleSelectionRange(start, sectionEnd, [100, 101], PAGES, twoSections),
    { range: { start, end: at(4 * PER_PAGE + 1, 0, 1) }, pages: { from: 0, to: 103 } });
  assert.deepEqual(visibleSelectionRange(start, sectionEnd, [50], PAGES, twoSections),
    { range: null, pages: { from: 47, to: 53 } }, '주변이 모두 다른 구역이면 계산하지 않는다');
});

test('쪽의 경계를 믿을 수 없으면 종전처럼 선택 전체를 계산한다', () => {
  const whole = { range: { start: first, end: last }, pages: null };
  const cases: Array<[string, readonly number[], number, Compute[4]]> = [
    ['보이는 쪽을 모름', [], PAGES, pageStart],
    ['재조판으로 쪽이 줄어 보이는 쪽이 쪽 수를 넘음', [100, 101], 101, pageStart],
    ['쪽의 시작 문단을 모름', [100], PAGES, page => page === 101 ? null : pageStart(page)],
    ['쪽 순서와 문단 순서가 어긋남', [100], PAGES, page => pageStart(page === 101 ? 90 : page)],
    ['빈 쪽은 문단 0 으로 나옴', [100], PAGES, page => pageStart(page === 103 ? 0 : page)],
  ];
  for (const [name, visible, count, start] of cases) {
    assert.deepEqual(visibleSelectionRange(first, last, visible, count, start), whole, name);
  }
});

test('보이는 쪽이 하나라도 계산한 범위를 벗어나면 다시 계산한다', () => {
  const span = { from: 98, to: 103 };
  assert.equal(pageSpanCovers(span, [98, 99]), true);
  assert.equal(pageSpanCovers(span, [103]), true);
  assert.equal(pageSpanCovers(span, [97, 98]), false);
  assert.equal(pageSpanCovers(span, [103, 104]), false);
  assert.equal(pageSpanCovers(span, []), false);
});
