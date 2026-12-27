import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createServer } from 'vite';
import { balancedFrom, functionBodyFrom } from './support/source-guard.ts';

// [#3351] 메뉴 개체 조작의 undo/redo 캐럿이 조작과 무관한 자리로 착지하던 결함.
//
// 개체 선택(`enterPictureObjectSelectionDirect`)은 `cursor.position` 을 옮기지 않는다. 그래서
// 기록 시점에 `getCursorPosition()` 을 잡으면 **개체를 선택하기 직전 캐럿**이 남고, 문단 0 에서
// 스크롤해 문단 10 의 개체를 지우면 undo/redo 가 문서 상단으로 점프한다.
//
// 한컴 오피스 2024 실측(COM):
//  - `FindCtrl` 로 개체를 선택하면 캐럿이 앵커로 이동한다((0,0,16) → (0,10,5)).
//  - 그 뒤 캐럿을 다른 문단으로 옮기면 **개체 선택이 풀린다**(이후 Delete 가 개체를 못 지움).
//    즉 "캐럿은 딴 곳, 개체는 선택" 이라는 상태가 한컴에는 없다.
//  - 삭제 → Undo → Redo 내내 캐럿은 개체가 있던 문단((0,10,0))에 머문다.
//
// 한/글 2022 실측(마우스로 눌러 선택, 본문·표 칸 × 글자처럼 취급·떠 있음): 「가나[그림]다라」의
// 그림을 고르면 캐럿이 그림 바로 앞(2)으로 오고, 지우기·오려두기 뒤에도 그 자리에 남는다.
//
// 따라서 정답은 "개체가 놓인 자리" 다. 다음 문단으로 보내면 표 칸 안의 그림을 지운 캐럿이 표
// 밖으로 나간다. 여기서 고정하는 것은 Delete·메뉴·클릭 z순서가 모두 같은 자리를 쓴다는 것이다.

const rootDir = dirname(dirname(fileURLToPath(import.meta.url)));
const studioRoot = rootDir;
const src = (rel: string): string => readFileSync(join(rootDir, rel), 'utf8');

test('[#3351] 개체 자리 규칙은 한 곳에만 있다', () => {
  const cursor = src('src/engine/cursor.ts');

  // 선택 기반 조회는 ref 를 받는 규칙에 위임한다 — 복제하면 Delete 키 경로와 착지가 어긋난다.
  const bySelection = functionBodyFrom(cursor, 'positionOutsideSelectedPicture()');
  assert.match(bySelection, /this\.positionOutsideObject\(this\.selectedPictureRef\)/, '규칙을 위임해야 한다');

  // 커서를 실제로 옮기는 쪽도 같은 규칙을 쓴다.
  const move = functionBodyFrom(cursor, 'moveOutOfSelectedPicture()');
  assert.match(move, /this\.positionOutsideSelectedPicture\(\)/, '이동도 같은 규칙');
  assert.match(move, /this\.exitPictureObjectSelection\(\)/, '이동은 선택도 푼다(종전 동작)');
});

test('[#3351] 조회는 커서를 옮기지도 선택을 풀지도 않는다', () => {
  const cursor = src('src/engine/cursor.ts');
  const rule = functionBodyFrom(cursor, 'positionOutsideObject(ref: PictureSelectionRef)');
  const bySelection = functionBodyFrom(cursor, 'positionOutsideSelectedPicture()');
  for (const [name, body] of [['positionOutsideObject', rule], ['positionOutsideSelectedPicture', bySelection]] as const) {
    assert.doesNotMatch(body, /this\.position\s*=/, `${name} 는 커서를 옮기면 안 된다`);
    assert.doesNotMatch(body, /exitPictureObjectSelection/, `${name} 는 선택을 풀면 안 된다`);
  }
});

test('[#3351] 메뉴 개체 조작은 개체 자리를 기록한다', () => {
  const insert = src('src/command/commands/insert.ts');
  const body = functionBodyFrom(insert, 'function recordObjectMutation');
  assert.match(
    body,
    /getPositionOutsideSelectedPicture\(\)/,
    '개체 선택은 cursor.position 을 옮기지 않는다 — 그냥 읽으면 선택 직전 캐럿이 기록된다',
  );
});

test('[#3351] 클릭 z순서도 개체 자리를 기록한다', () => {
  const mouse = src('src/engine/input-handler-mouse.ts');
  const body = balancedFrom(mouse, 'function bringShapeToFront', '{');
  assert.match(
    body,
    /positionOutsideObject\(picHit\)/,
    '선택 진입 전이라 ref 로 위치를 구해야 한다',
  );
});

test('[#3351] 개체 자리 계산 — 실제 규칙 동작', async () => {
  const vite = await createServer({
    root: studioRoot,
    appType: 'custom',
    logLevel: 'silent',
    server: { middlewareMode: true },
  });
  try {
    const { CursorState } = await vite.ssrLoadModule('/src/engine/cursor.ts');
    const queried: unknown[][] = [];
    const wasm: any = {
      getControlLogicalPositions: (...args: unknown[]) => { queried.push(args); return [0, 2]; },
      getControlLogicalPositionsByPath: (...args: unknown[]) => { queried.push(args); return [3]; },
      getTableDimensionsByPath: (_s: number, ppi: number) => {
        if (ppi === 7) throw new Error('글상자');
        return { cellCount: 4 };
      },
    };
    const cursor = new CursorState(wasm) as any;

    // 본문: 마지막 문단이든 하나뿐인 문단이든 개체가 든 문단에 남는다.
    assert.deepEqual(
      cursor.positionOutsideObject({ sec: 0, ppi: 10, ci: 1, type: 'image' }),
      { sectionIndex: 0, paragraphIndex: 10, charOffset: 2 },
    );
    // 표 칸: 표 밖 문단이 아니라 그 칸에 남는다.
    const path = [{ controlIndex: 1, cellIndex: 2, cellParaIndex: 5 }];
    const inCell = {
      sectionIndex: 0, paragraphIndex: 5, charOffset: 3, parentParaIndex: 4,
      controlIndex: 1, cellIndex: 2, cellParaIndex: 5, cellPath: path,
    };
    assert.deepEqual(
      cursor.positionOutsideObject({ sec: 0, ppi: 4, ci: 0, type: 'image', cellPath: path }),
      inCell,
    );
    // 경로 없이 칸 번호만 든 참조도 같은 칸이다.
    assert.deepEqual(
      cursor.positionOutsideObject({
        sec: 0, ppi: 4, ci: 0, type: 'image', outerTableControlIdx: 1, cellIdx: 2, cellParaIdx: 5,
      }),
      inCell,
    );
    assert.deepEqual(queried, [
      [0, 10],
      [0, 4, JSON.stringify(path)],
      [0, 4, JSON.stringify(path)],
    ]);
    // 글상자 안 개체는 글상자 캐럿이다.
    assert.equal(
      cursor.positionOutsideObject({ sec: 0, ppi: 7, ci: 0, type: 'image', cellPath: path }).isTextBox,
      true,
    );
    // 머리말·각주 안의 개체는 그 편집 모드가 캐럿을 가진다.
    assert.equal(cursor.positionOutsideObject({
      sec: 0, ppi: 0, ci: 0, type: 'image',
      headerFooter: { kind: 'header', outerParaIdx: 0, outerControlIdx: 2 },
    }), null);
  } finally {
    await vite.close();
  }
});
