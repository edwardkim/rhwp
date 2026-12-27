// 관계형·고정형. 입력의 하한과 변경 이벤트 전후의 값을 검사한다.
// 주석 갱신 2026-12-27T15:30:07+09:00. 직전 파일 변경 2026-07-22T19:33:22+09:00 f1723d66c802323587f5c3dcf97c6d37c6e42880.
// 2026-12-27 Node 2건 통과. 편집 용지에서는 change 이후에도 -1과 -0.001이 유지됐다.
// 표·셀 속성의 기존 범위 제한은 유지한다. 입력 필드의 동작과 소스에 관한 검사이므로
// 문서의 쪽별 실루엣 측정은 적용하지 않는다.
// 보완본의 실행 근거는 mydocs/pr/assets/dragonnite1221-20261227/correction/README.md에 있다.

import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

// #2845의 보호 대상은 잘못된 값이 WASM으로 전달되지 않는 것이다.
// 편집 용지는 원 입력을 보존한 채 확인 시 거부한다(page-setup-confirm.test.ts).
// 표·셀 속성은 변경 시 범위 안으로 조정한다.

const rootDir = dirname(dirname(fileURLToPath(import.meta.url)));

function readNumberInputBody(relPath: string): string {
  const src = readFileSync(join(rootDir, relPath), 'utf8');
  const match = src.match(/private numberInput\(\): HTMLInputElement \{([\s\S]*?)\n  \}/);
  assert.ok(match, `${relPath}: numberInput() 정의를 찾을 수 없음`);
  return match![1];
}

test('편집 용지는 확인 전 change에서 음수를 명시적인 0으로 바꾸지 않는다', () => {
  const body = readNumberInputBody('src/ui/page-setup-dialog.ts');
  const createInput = new Function('document', body);
  const input = createInput({ createElement: () => Object.assign(new EventTarget(), { max: '' }) });
  assert.equal(input.type, 'number');
  assert.equal(input.min, '0');
  for (const value of ['-1', '-0.001', '', '0', '20.1']) {
    input.value = value;
    input.dispatchEvent(new Event('change'));
    assert.equal(input.value, value);
  }
});

test('table-cell-props-dialog.ts numberInput()은 change 시 min/max로 값을 clamp한다', () => {
  const body = readNumberInputBody('src/ui/table-cell-props-dialog.ts');
  assert.match(
    body,
    /addEventListener\('change'/,
    'numberInput()에 change 리스너가 있어야 함',
  );
  assert.match(
    body,
    /Math\.min\(max, Math\.max\(min, v\)\)/,
    'change 리스너가 min/max로 값을 clamp해야 함',
  );
});
