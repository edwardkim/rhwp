/**
 * #11253 — src 안에서 console.* 직접 호출 금지 계약.
 *
 * 개발자 진단은 `src/core/log.ts`의 전역 레벨 로거(log.*)를, 사용자 메시지는
 * `ui/toast.ts`·대화상자(i18n 필수)를 쓴다. console.*를 직접 호출하면 출력
 * 수준을 전역으로 제어할 수 없으므로 이 테스트가 재유입을 막는다.
 * 유일한 예외는 전달 계층인 src/core/log.ts 자신이다.
 */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';

const SRC_ROOT = fileURLToPath(new URL('../src', import.meta.url));
const ALLOWED = new Set(['core/log.ts']);
const PATTERN = /\bconsole\.(log|warn|error|info|debug|table|group|groupEnd|trace|dir)\s*\(/;

function* walk(dir: string): Generator<string> {
  for (const name of readdirSync(dir)) {
    const full = join(dir, name);
    if (statSync(full).isDirectory()) yield* walk(full);
    else if (name.endsWith('.ts') && !name.endsWith('.d.ts')) yield full;
  }
}

test('src 안에 console.* 직접 호출이 없어야 한다 (log.* 사용)', () => {
  const violations: string[] = [];
  for (const file of walk(SRC_ROOT)) {
    const rel = relative(SRC_ROOT, file).replaceAll('\\', '/');
    if (ALLOWED.has(rel)) continue;
    const lines = readFileSync(file, 'utf-8').split('\n');
    for (let i = 0; i < lines.length; i++) {
      if (PATTERN.test(lines[i])) violations.push(`src/${rel}:${i + 1}: ${lines[i].trim()}`);
    }
  }
  assert.deepEqual(violations, [], `console.* 직접 호출 금지 — src/core/log.ts의 log.*를 사용하세요:\n${violations.join('\n')}`);
});
