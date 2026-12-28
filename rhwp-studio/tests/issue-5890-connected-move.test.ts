// 관계형 — #5890 방향키 이동의 저널 순서와 소유권. 화면 좌표를 판정하지 않는다.
// 주석 갱신 2026-12-30T07:54:34+09:00. 대응 실물 검사 tests/cases/issue_5890_connected_move_undo.rs.
// 선행 측정 2026-12-02 한컴 2020 Print 96 DPI, 2px 이웃 raw 실루엣.
// 꺾은선 및 곡선 HWP·HWPX 각각 1쪽, 1쪽·전쪽 최저 Native 100.00%, fresh WASM 100.00%.
// mydocs/pr/assets/turbobit-20261202/pr-9745/comparison.tsv
import assert from 'node:assert/strict';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { createServer } from 'vite';

test('#5890 연결된 도형의 방향키 이동은 위치와 경로를 한 이력으로 교환한다', async t => {
  const vite = await createServer({
    root: fileURLToPath(new URL('..', import.meta.url)),
    appType: 'custom', logLevel: 'silent', server: { middlewareMode: true },
  });
  t.after(() => vite.close());
  const { moveSelectedPicture } = await vite.ssrLoadModule('/src/engine/input-handler-table.ts');
  const { CommandHistory } = await vite.ssrLoadModule('/src/engine/history.ts');
  const { WasmBridge } = await vite.ssrLoadModule('/src/core/wasm-bridge.ts');
  const bridge = new WasmBridge();
  bridge.doc = { moveConnectedObject: () => 10 };
  assert.equal(bridge.moveConnectedObject(0, 0, 2, -100, 5000, true), 10);
  assert.equal(bridge.moveConnectedObject(0, 0, 2, -100, 5000, false), undefined);
  assert.equal(bridge.moveConnectedObject(0, 0, 2, 0x8000_0000, 5000, true), undefined);
  const history = new CommandHistory();
  const ref = { type: 'shape', sec: 0, ppi: 0, ci: 2 };
  let refs = [ref];
  let journalCalls = 0;
  let attached = true;
  let failId: number | undefined;
  let updates = 0;
  let current = { horzOffset: 5000, route: 'manual' };
  const ids = new Map<number, typeof current>();
  const wasm = {
    snapshotCapacity: () => 32,
    getShapeProperties: () => ({ ...current, vertOffset: 5000, instanceId: 42 }),
    // 실제 그림 getter에는 도형의 instanceId·scInstId가 없다.
    getPictureProperties: () => ({ ...current, vertOffset: 5000 }),
    setShapeProperties(_s: number, _p: number, _c: number, props: { horzOffset: number }) {
      current = { ...current, horzOffset: props.horzOffset };
    },
    moveConnectedObject(_s: number, _p: number, _c: number, x: number) {
      if (!attached) return undefined;
      const id = journalCalls++;
      ids.set(id, current);
      current = { horzOffset: x, route: 'automatic' };
      return id;
    },
    updateConnectorsInSection() { updates++; },
    runInBatch: (fn: () => void) => fn(),
    swapPictureTransform(id: number) {
      if (id === failId) throw new Error('anchor changed');
      const saved = ids.get(id);
      assert.ok(saved);
      ids.set(id, current);
      current = saved;
    },
    discardPictureTransform(id: number) { assert.ok(ids.delete(id)); },
  };
  const input = {
    cursor: { getSelectedPictureRef: () => ref, getSelectedPictureRefs: () => refs },
    wasm, gridStepMm: 3,
    eventBus: { emit() {} }, renderPictureObjectSelection() {},
    executeOperation({ kind, command }: { kind: string; command: any }) {
      assert.equal(kind, 'record');
      history.recordWithoutExecute(command, wasm);
    },
  };
  t.mock.method(Date, 'now', () => 1000);
  const before = current;
  moveSelectedPicture.call(input, 'ArrowRight');
  assert.notEqual(current.horzOffset, before.horzOffset);
  moveSelectedPicture.call(input, 'ArrowLeft');
  const moved = current;
  assert.equal(moved.horzOffset, before.horzOffset);
  assert.notEqual(moved.route, before.route);
  assert.equal(updates, 0);
  assert.equal(ids.size, 2);
  for (let i = 0; i < 2; i++) {
    assert.ok(history.undo(wasm));
    assert.equal(history.canUndo(), false);
    assert.deepEqual(current, before);
    assert.ok(history.redo(wasm));
    assert.deepEqual(current, moved);
  }
  history.clear(wasm);
  assert.equal(ids.size, 0);
  // 여러 개체는 양 끝이 모두 움직인 다음에 한 번만 다시 잇는다.
  refs = [ref, { ...ref, ci: 5 }];
  moveSelectedPicture.call(input, 'ArrowRight');
  assert.equal(journalCalls, 2);
  assert.equal(updates, 1);
  history.clear(wasm);

  refs = [ref];
  ref.type = 'image';
  const beforePicture = current;
  moveSelectedPicture.call(input, 'ArrowRight');
  assert.equal(ids.size, 1);
  assert.equal(updates, 1);
  assert.ok(history.undo(wasm));
  assert.deepEqual(current, beforePicture);
  // 연결 없는 다른 편집이 Redo를 비울 때 그림 핸들도 해제된다.
  ref.type = 'shape';
  attached = false;
  moveSelectedPicture.call(input, 'ArrowRight');
  assert.equal(updates, 2);
  assert.equal(ids.size, 0);
  assert.equal(history.canRedo(), false);
  assert.equal(history.peekUndoTop()?.type, 'moveShape');
  history.clear(wasm);

  // 병합을 거꾸로 푸는 중 앞선 이동의 적용이 거절되면 방금 교환한 부분도 복구한다.
  attached = true;
  failId = journalCalls;
  moveSelectedPicture.call(input, 'ArrowRight');
  moveSelectedPicture.call(input, 'ArrowRight');
  const last = current;
  assert.throws(() => history.undo(wasm), /anchor changed/);
  assert.deepEqual(current, last);
  assert.equal(ids.size, 0);
});

test('#5890 연결 개체를 5,000회 옮겨도 오래된 이력의 변환 ID를 한도 전에 회수한다', async t => {
  const vite = await createServer({
    root: fileURLToPath(new URL('..', import.meta.url)),
    appType: 'custom', logLevel: 'silent', server: { middlewareMode: true },
  });
  t.after(() => vite.close());
  const { MoveConnectedObjectCommand } = await vite.ssrLoadModule('/src/engine/command.ts');
  const { CommandHistory } = await vite.ssrLoadModule('/src/engine/history.ts');
  const history = new CommandHistory();

  // reserve_transform_id의 4,096개 보관 한도를 모사한다. 값은 각 이동 직전의 상태다.
  const ids = new Map<number, number>();
  let current = 0;
  let peak = 0;
  const wasm = {
    snapshotCapacity: () => 100,
    runInBatch: (fn: () => void) => fn(),
    swapPictureTransform(id: number) {
      const saved = ids.get(id);
      assert.ok(saved !== undefined);
      ids.set(id, current);
      current = saved;
    },
    discardPictureTransform(id: number) { assert.ok(ids.delete(id)); },
  };
  for (let id = 1; id <= 5000; id++) {
    // 이동을 적용하고 ID를 받은 다음에 이력이 병합·축출된다.
    assert.ok(ids.size < 4096, id + '번째 이동 전 변환 ID 보관 한도 초과');
    ids.set(id, current);
    current = id;
    peak = Math.max(peak, ids.size);
    history.recordWithoutExecute(new MoveConnectedObjectCommand(0, 0, 2, [id], id * 100), wasm);
  }
  assert.equal(peak, 4001);
  assert.equal(ids.size, 4000);
  for (let expected = 4996; expected >= 1000; expected -= 4) {
    assert.ok(history.undo(wasm));
    assert.equal(current, expected);
  }
  assert.equal(history.canUndo(), false);
  for (let expected = 1004; expected <= 5000; expected += 4) {
    assert.ok(history.redo(wasm));
    assert.equal(current, expected);
  }
  assert.equal(history.canRedo(), false);
  history.clear(wasm);
  assert.equal(ids.size, 0);
});
