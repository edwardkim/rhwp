import test from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

test('머리말·꼬리말 편집 중 Tab은 포커스를 넘기지 않고 탭 문자를 넣는다', (t) => {
  if (!process.allowedNodeEnvironmentFlags.has('--experimental-transform-types')) {
    t.skip('이 행위 러너는 --experimental-transform-types를 지원하는 Node에서 실행한다');
    return;
  }
  const runner = fileURLToPath(new URL('./support/header-footer-tab-insert.runner.mjs', import.meta.url));
  const result = spawnSync(process.execPath, ['--experimental-transform-types', '--no-warnings', runner], {
    encoding: 'utf8',
  });
  assert.equal(result.status, 0, `머리말·꼬리말 Tab 행위 검증 실패:\n${result.stdout}\n${result.stderr}`);
  assert.match(result.stdout, /HEADER_FOOTER_TAB_INSERT_OK/);
});
