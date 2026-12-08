import test from 'node:test';
import assert from 'node:assert/strict';

import {
  parseLocalBodyTextReplaceResult,
} from '../src/core/local-text-replace-result.ts';

test('stable local result는 pending page-local effect로 정규화된다', () => {
  assert.deepEqual(parseLocalBodyTextReplaceResult(
    '{"ok":true,"charOffset":4,"documentPaginationPending":true,"flowChanged":false}',
  ), {
    ok: true,
    charOffset: 4,
    documentPaginationPending: true,
    flowChanged: false,
  });
});

test('완료된 flow boundary result는 pending 없이 허용된다', () => {
  assert.deepEqual(parseLocalBodyTextReplaceResult(
    '{"ok":true,"charOffset":4,"documentPaginationPending":false,"flowChanged":true}',
  ), {
    ok: true,
    charOffset: 4,
    documentPaginationPending: false,
    flowChanged: true,
  });
});

test('settled single-page body edits can identify the affected page', () => {
  const settled = { ok: true, charOffset: 4, documentPaginationPending: false, flowChanged: false };
  assert.deepEqual(parseLocalBodyTextReplaceResult(JSON.stringify({ ...settled, affectedPageIndex: 0 })), {
    ...settled, affectedPageIndex: 0,
  });
  for (const affectedPageIndex of [-1, 0.5, '0']) {
    assert.deepEqual(parseLocalBodyTextReplaceResult(JSON.stringify({ ...settled, affectedPageIndex })), settled);
  }
  for (const unsettled of [{ documentPaginationPending: true }, { flowChanged: true }]) {
    assert.deepEqual(
      parseLocalBodyTextReplaceResult(JSON.stringify({ ...settled, ...unsettled, affectedPageIndex: 0 })),
      { ...settled, ...unsettled },
    );
  }
});

test('a cached legacy response containing only a focus rectangle cannot certify a settled page', () => {
  const result = {
    ok: true, charOffset: 4, documentPaginationPending: false, flowChanged: false,
    focusedPagePatch: { pageIndex: 1, x: 0, y: 0, width: 10, height: 5 },
  };
  assert.deepEqual(parseLocalBodyTextReplaceResult(JSON.stringify(result)), result);
});

test('a page hint does not override a contradictory body pagination state', () => {
  assert.throws(() => parseLocalBodyTextReplaceResult(JSON.stringify({
    ok: true, charOffset: 4, documentPaginationPending: true, flowChanged: true, affectedPageIndex: 0,
  })), /local body text replace/);
});

test('모순되거나 불완전한 local result는 거부한다', () => {
  assert.throws(() => parseLocalBodyTextReplaceResult(
    '{"ok":true,"charOffset":4,"documentPaginationPending":true,"flowChanged":true}',
  ));
  assert.throws(() => parseLocalBodyTextReplaceResult('{"ok":true}'));
});

test('stable local result의 focusedPagePatch 를 정규화한다', () => {
  assert.deepEqual(parseLocalBodyTextReplaceResult(
    '{"ok":true,"charOffset":4,"documentPaginationPending":true,"flowChanged":false,'
    + '"focusedPagePatch":{"pageIndex":0,"x":10,"y":20,"width":30,"height":12}}',
  ), {
    ok: true,
    charOffset: 4,
    documentPaginationPending: true,
    flowChanged: false,
    focusedPagePatch: { pageIndex: 0, x: 10, y: 20, width: 30, height: 12 },
  });
});

test('깨진 focusedPagePatch 는 무시하고 국소 조판 신호는 유지한다', () => {
  assert.deepEqual(parseLocalBodyTextReplaceResult(
    '{"ok":true,"charOffset":4,"documentPaginationPending":true,"flowChanged":false,'
    + '"focusedPagePatch":{"pageIndex":0,"x":10,"y":20,"width":0,"height":12}}',
  ), {
    ok: true,
    charOffset: 4,
    documentPaginationPending: true,
    flowChanged: false,
  });
});
