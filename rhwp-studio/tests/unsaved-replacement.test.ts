import test from 'node:test';
import assert from 'node:assert/strict';

import { decideUnsavedReplacement } from '../src/command/unsaved-replacement.ts';

test('복구본을 남기면 확인 창 없이 문서를 바꾼다', async () => {
  let calls = 0;
  const decision = await decideUnsavedReplacement({
    allowLocalSave: true,
    preserver: async () => { calls += 1; return true; },
  });
  assert.equal(decision, 'preserved');
  assert.equal(calls, 1);
});

test('보호 문서처럼 복구본을 만들 수 없으면 확인 창으로 돌아간다', async () => {
  const decision = await decideUnsavedReplacement({
    allowLocalSave: true,
    preserver: async () => false,
  });
  assert.equal(decision, 'ask');
});

test('복구본 기록이 예외로 실패하면 확인 창으로 돌아가고 오류를 알린다', async () => {
  const errors: unknown[] = [];
  const decision = await decideUnsavedReplacement({
    allowLocalSave: true,
    preserver: async () => { throw new Error('quota'); },
    onPreserveError: (error) => errors.push(error),
  });
  assert.equal(decision, 'ask');
  assert.equal(errors.length, 1);
});

test('embed 프로파일은 보존기를 부르지 않고 확인 창을 유지한다', async () => {
  let calls = 0;
  const decision = await decideUnsavedReplacement({
    allowLocalSave: false,
    preserver: async () => { calls += 1; return true; },
  });
  assert.equal(decision, 'ask');
  assert.equal(calls, 0, 'embed 에서는 복구본으로 대신하지 않는다');
});

test('보존기가 등록되지 않았으면 확인 창을 띄운다', async () => {
  assert.equal(await decideUnsavedReplacement({ allowLocalSave: true, preserver: null }), 'ask');
});
