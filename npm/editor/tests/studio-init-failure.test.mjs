import test from 'node:test';
import assert from 'node:assert/strict';

import { RhwpEditor } from '../index.js';

test('_waitReady는 Studio 초기화 실패를 재시도 없이 그대로 전달한다', async () => {
  let asked = 0;
  const failure = Object.assign(new Error('Studio initialization failed: Failed to fetch'), {
    code: 'STUDIO_INIT_FAILED',
  });
  const editor = new RhwpEditor({}, { request: () => { asked += 1; return Promise.reject(failure); } });
  await assert.rejects(editor._waitReady(), (error) => error === failure);
  assert.equal(asked, 1);
});

test('_waitReady는 응답이 아직 없는 Studio에는 다시 묻는다', async () => {
  let asked = 0;
  const editor = new RhwpEditor({}, {
    request: () => {
      asked += 1;
      return asked === 1 ? Promise.reject(new Error('Request timeout: ready')) : Promise.resolve(true);
    },
  });
  await editor._waitReady();
  assert.equal(asked, 2);
});
