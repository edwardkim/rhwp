// 글자처럼 취급한 그림이 있는 문단의 단어 이동을 실제 WASM 과 Studio 커서로 확인한다.
// 주석 갱신: 2026-12-27 10:38 KST. 새 파일이라 직전 변경이 없다.
import test from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');

test('글자처럼 취급한 그림이 있는 문단의 단어 이동은 한/글과 같은 자리에서 멈춘다', t => {
  if (!existsSync(join(root, '../pkg/rhwp_bg.wasm'))) {
    t.skip('fresh WASM 필요');
    return;
  }
  const result = spawnSync(process.execPath, ['--experimental-transform-types', '--no-warnings',
    join(root, 'tests/support/word-move-inline-wasm.runner.mjs')], { encoding: 'utf8' });
  assert.ifError(result.error);
  assert.equal(result.status, 0, `${result.stdout}\n${result.stderr}`);
  assert.match(result.stdout, /WORD_MOVE_INLINE_OK/);
});
