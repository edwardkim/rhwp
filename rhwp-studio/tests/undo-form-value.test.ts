import test from 'node:test';
import { engineMemberSource } from './support/source-guard.ts';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { stripTypeScriptTypes } from 'node:module';
import type { FormControlDelta } from '../src/engine/form-controls.ts';

// [Task #2374] 양식 값은 이미 바뀐 뒤에 기록만 한다. 기록하지 않으면 이후 스냅샷 undo 가 값을
// 바꾸기 전 문서를 복원해 양식 값을 잃는다. 실제 문서 왕복은 e2e/form-keyboard.test.mjs 가 본다.

// command.ts 는 매개변수 속성을 써서 Node 가 바로 읽지 못한다. 이 클래스만 옮겨 실행한다.
const source = readFileSync(new URL('../src/engine/command.ts', import.meta.url), 'utf8');
const start = source.indexOf('export class SetFormValueCommand');
const body = source.slice(start, source.indexOf('// ─── 스냅샷 기반 명령', start)).replace('export ', '');
const outputText = stripTypeScriptTypes(body, { mode: 'transform' });
const SetFormValueCommand = new Function(`${outputText}; return SetFormValueCommand;`)();

test('함께 바뀐 라디오 단추는 한 번에 되돌아가고, 셀 안 개체는 전체 주소로 되돌린다', () => {
  const cellPath: [number, number, number][] = [[2, 1, 0], [0, 3, 1]];
  const deltas: FormControlDelta[] = [
    { address: { section: 0, para: 4, control: 0, cellPath }, before: { value: 1 }, after: { value: 0 } },
    { address: { section: 0, para: 4, control: 1, cellPath }, before: { value: 0 }, after: { value: 1 } },
  ];
  const calls: unknown[] = [];
  const wasm = { applyFormControlValues: (values: unknown) => calls.push(values) };
  const pos = { sectionIndex: 0, paragraphIndex: 4, charOffset: 0 };
  const command = new SetFormValueCommand(deltas, pos);
  assert.deepEqual(command.undo(wasm as never), pos);
  assert.deepEqual(command.execute(wasm as never), pos);
  assert.deepEqual(calls, [
    deltas.map(({ address, before }) => ({ address, change: before })),
    deltas.map(({ address, after }) => ({ address, change: after })),
  ]);
  assert.equal(command.mergeWith(), null);
});

test('양식 값은 양식 모드에서도 남는 record 로 기록한다', () => {
  const handler = engineMemberSource('createFormControls').text;
  assert.match(handler, /setFormControl\([\s\S]{0,200}?deltas\.length === 0\) return;[\s\S]{0,120}?kind: 'record',\s*command: new SetFormValueCommand\(deltas/);
});
