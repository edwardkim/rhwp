import test from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');

test('#7444 실제 WASM과 Studio history: 본문·셀 인라인 개체 선택·입력·삭제·undo/redo', t => {
  if (!existsSync(join(root, '../pkg/rhwp_bg.wasm'))) {
    t.skip('fresh WASM 필요');
    return;
  }
  const result = spawnSync(process.execPath, ['--experimental-transform-types', '--no-warnings',
    join(root, 'tests/support/cell-caret-wasm.runner.mjs')], { encoding: 'utf8' });
  assert.ifError(result.error);
  assert.equal(result.status, 0, `${result.stdout}\n${result.stderr}`);
  assert.match(result.stdout, /CELL_CARET_WASM_OK/);
  assert.match(result.stdout, /BODY_CARET_WASM_OK/);
});
