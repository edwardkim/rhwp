import test from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

test('입력을 되돌리면 파일에 저장된 줄 배치까지 돌아온다 (자식 프로세스)', () => {
  const runner = fileURLToPath(new URL('./support/undo-stored-line-layout.runner.mjs', import.meta.url));
  const result = spawnSync(process.execPath, ['--experimental-transform-types', '--no-warnings', runner], { encoding: 'utf8' });
  assert.equal(result.status, 0, `러너가 비정상 종료했습니다.\n${result.stdout}\n${result.stderr}`);
  assert.match(result.stdout, /UNDO_STORED_LINE_LAYOUT_OK/);
});
