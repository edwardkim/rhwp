import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { functionBodyFrom } from './support/source-guard.ts';

// [#10353] 글상자를 그린 직후 친 글자가 글상자에 들어가지 않던 결함.
//
// 그린 도형을 모두 개체 선택 상태(`enterPictureObjectSelectionDirect`)로 두면, 개체 선택 중
// keydown 은 Escape·Enter·Delete·복사/잘라내기/붙여넣기·화살표만 받으므로 글자가 글상자로
// 가지 않는다. 한컴은 글상자를 그리면 곧바로 그 안에 글을 쓰는 상태가 된다.
// 여기서 고정하는 것: 글상자는 바로 글상자 편집으로 들어가고, 다른 도형은 개체 선택 그대로.

const rootDir = dirname(dirname(fileURLToPath(import.meta.url)));
const src = (rel: string): string => readFileSync(join(rootDir, rel), 'utf8');

test('[#10353] 그린 글상자는 곧바로 글상자 편집으로 들어간다', () => {
  const body = functionBodyFrom(src('src/engine/input-handler-placement.ts'), 'export function finishTextboxPlacement(this: InputHandler, _e: MouseEvent): void');
  const textbox = body.indexOf('if (result.ok && isTextbox)');
  assert.ok(textbox >= 0, '글상자 갈래가 있어야 한다');
  const editing = body.indexOf('this.enterTextboxEditing(sec, result.paraIdx, result.controlIdx)', textbox);
  const others = body.indexOf('} else if (result.ok)', textbox);
  assert.ok(editing > textbox && editing < others, '글상자 갈래는 글상자 편집으로 들어간다');
  const branch = body.slice(textbox, editing);
  assert.match(branch, /this\.exitPictureObjectSelectionIfNeeded\(\)/, '이전 개체 선택을 먼저 해제한다');
  assert.match(branch, /exitTableObjectSelection\(\)/, '이전 표 선택을 먼저 해제한다');
  assert.ok(body.indexOf('enterPictureObjectSelectionDirect', others) > others, '다른 도형은 개체 선택 그대로');
});
