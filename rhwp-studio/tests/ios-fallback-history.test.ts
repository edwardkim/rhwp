import test from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

test('#3415 iOS 키보드 폴백의 확정 음절·Backspace·Undo/Redo를 본문과 HF/FN에서 보존한다', () => {
  const result = spawnSync(process.execPath, ['--experimental-transform-types', '--no-warnings',
    fileURLToPath(new URL('./support/ios-fallback-history.runner.mjs', import.meta.url))], { encoding: 'utf8' });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /IOS_FALLBACK_HISTORY_OK/);
});
