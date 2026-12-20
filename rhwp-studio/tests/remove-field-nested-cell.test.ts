import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

// 중첩 표의 커서는 controlIndex/cellIndex 에 바깥 표의 값을 담는다. 누름틀 지우기가 그 값을 쓰면
// 안쪽 칸의 누름틀을 찾지 못하거나 바깥 칸을 고친다. 조회·활성화와 같은 조건으로 cellPath 를 넘긴다.

const rootDir = dirname(dirname(fileURLToPath(import.meta.url)));
const bridge = readFileSync(join(rootDir, 'src/core/wasm-bridge.ts'), 'utf8');

function method(name: string): string {
  const start = bridge.indexOf(`\n  ${name}(`);
  assert.notEqual(start, -1, `${name} 없음`);
  return bridge.slice(start, bridge.indexOf('\n  }\n', start));
}

test('중첩 표의 누름틀 지우기는 cellPath 를 받는 API 로 간다', () => {
  const condition = "if ((pos.cellPath?.length ?? 0) > 1 && pos.parentParaIndex !== undefined) {";
  const body = method('removeFieldAt');
  const byPath = body.indexOf('removeFieldAtByPath(');
  assert.ok(body.includes(condition));
  assert.ok(byPath > body.indexOf(condition));
  assert.ok(byPath < body.indexOf('removeFieldAtInCell('), '바깥 표 좌표보다 먼저 판단한다');
  assert.ok(method('getFieldInfoAt').includes(condition), '조회와 같은 조건');
});
