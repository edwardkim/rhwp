import test from 'node:test';
import assert from 'node:assert/strict';
import { setImmediate } from 'node:timers/promises';

import { DocumentDirtyState } from '../src/core/document-dirty-state.ts';
import { EventBus } from '../src/core/event-bus.ts';
import { AutosaveManager, type AutosaveStoreLike } from '../src/recovery/autosave-manager.ts';
import type { AutosaveDraft } from '../src/recovery/autosave-store.ts';

function tick(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, 0));
}

function sleep(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

function createStore() {
  const saved: AutosaveDraft[] = [];
  const deleted: string[] = [];
  const store: AutosaveStoreLike = {
    async saveDraft(draft) {
      saved.push({ ...draft, data: new Uint8Array(draft.data) });
    },
    async deleteDraft(id) {
      deleted.push(id);
    },
  };
  return { store, saved, deleted };
}

test('AutosaveManager는 dirty 이벤트 후 현재 문서를 draft로 저장한다', async () => {
  const { store, saved } = createStore();
  const eventBus = new EventBus();
  const manager = new AutosaveManager({
    exportBytes: () => new Uint8Array([1, 2, 3, 4]),
    debounceMs: 0,
    minSaveIntervalMs: 0,
    now: () => 1_000,
    idFactory: () => 'draft-a',
    store,
    logger: { debug() {}, warn() {} },
  });

  manager.connect(eventBus);
  await manager.beginDocument({ fileName: 'a.hwp', sourceFormat: 'hwp' });
  eventBus.emit('document-mutated', 'typing');
  await tick();

  assert.equal(saved.length, 1);
  assert.equal(saved[0].id, 'draft-a');
  assert.equal(saved[0].fileName, 'a.hwp');
  assert.equal(saved[0].sourceFormat, 'hwp');
  assert.equal(saved[0].savedAt, 1_000);
  assert.equal(saved[0].dirtyReason, 'typing');
  assert.deepEqual([...saved[0].data], [1, 2, 3, 4]);
});

test('AutosaveManager는 clean 전환 시 현재 draft를 삭제한다', async () => {
  const { store, saved, deleted } = createStore();
  const eventBus = new EventBus();
  const dirtyState = new DocumentDirtyState(eventBus);
  const manager = new AutosaveManager({
    exportBytes: () => new Uint8Array([5]),
    debounceMs: 0,
    minSaveIntervalMs: 0,
    idFactory: () => 'draft-clean',
    store,
    logger: { debug() {}, warn() {} },
  });

  manager.connect(eventBus);
  await manager.beginDocument({ fileName: 'clean.hwp', sourceFormat: 'hwp' });
  dirtyState.markDirty('typing');
  await tick();
  assert.equal(saved.length, 1);

  dirtyState.markClean('save');
  await tick();
  assert.deepEqual(deleted, ['draft-clean']);
});

test('AutosaveManager는 새 문서 세션 시작 시 이전 draft를 정리하고 새 id를 사용한다', async () => {
  const { store, saved, deleted } = createStore();
  let nextId = 0;
  const manager = new AutosaveManager({
    exportBytes: () => new Uint8Array([9]),
    debounceMs: 0,
    minSaveIntervalMs: 0,
    idFactory: () => `draft-${++nextId}`,
    store,
    logger: { debug() {}, warn() {} },
  });

  await manager.beginDocument({ fileName: 'old.hwp', sourceFormat: 'hwp' });
  await manager.flushNow('typing');
  assert.equal(saved[0].id, 'draft-1');

  await manager.beginDocument(
    { fileName: 'new.hwp', sourceFormat: 'hwp' },
    { discardPreviousDraft: true },
  );
  await manager.flushNow('typing');

  assert.deepEqual(deleted, ['draft-1']);
  assert.equal(saved[1].id, 'draft-2');
  assert.equal(saved[1].fileName, 'new.hwp');
});

test('AutosaveManager는 쉴 때 자동저장 간격 전에는 draft를 저장하지 않는다', async (t) => {
  // 타이머 만료와 마지막 입력 이후의 경과 시간을 같은 시계로 확인한다.
  t.mock.timers.enable({ apis: ['Date', 'setTimeout'], now: 1_000 });
  const { store, saved } = createStore();
  const eventBus = new EventBus();
  const manager = new AutosaveManager({
    exportBytes: () => new Uint8Array([1]),
    schedule: {
      recoveryEnabled: false,
      idleEnabled: true,
      idleDelayMs: 20,
    },
    idFactory: () => 'draft-idle',
    store,
    logger: { debug() {}, warn() {} },
  });

  manager.connect(eventBus);
  await manager.beginDocument({ fileName: 'idle.hwp', sourceFormat: 'hwp' });
  eventBus.emit('document-mutated', 'typing');
  t.mock.timers.tick(19);
  await setImmediate();

  assert.equal(saved.length, 0);
  t.mock.timers.tick(1);
  await setImmediate();
  assert.equal(saved.length, 1);
  assert.equal(saved[0].dirtyReason, 'typing');
});

test('AutosaveManager는 입력과 탐색이 끝난 뒤에만 유휴 저장한다', async () => {
  const { store, saved } = createStore();
  const target = new EventTarget();
  const manager = new AutosaveManager({
    exportBytes: () => new Uint8Array([1]),
    schedule: { recoveryEnabled: true, recoveryIntervalMs: 30, idleEnabled: true, idleDelayMs: 40 },
    store,
    logger: { debug() {}, warn() {} },
  });
  const stop = manager.trackActivity(target);
  try {
    await manager.beginDocument({ fileName: 'active.hwp', sourceFormat: 'hwp' });
    target.dispatchEvent(new Event('wheel'));
    await sleep(45);
    assert.equal(saved.length, 0, '변경하지 않은 문서는 저장하지 않는다');
    manager.schedule('typing');
    for (let i = 0; i < 5; i++) {
      target.dispatchEvent(new Event('pointermove'));
      await sleep(15);
      assert.equal(saved.length, 0, '주기 시간이 지나도 계속 작업하면 저장하지 않는다');
    }
    await sleep(60);
    assert.equal(saved.length, 1, '마지막 작업 이후 유휴 시간이 지나면 한 번 저장한다');
  } finally {
    stop();
    manager.dispose();
  }
});

test('AutosaveManager는 긴 동기 명령과 IME·비동기 조판 시간을 유휴로 계산하지 않는다', async (t) => {
  t.mock.timers.enable({ apis: ['Date', 'setTimeout'], now: 1_000 });
  const { store, saved } = createStore();
  const target = new EventTarget();
  let busy = false;
  const manager = new AutosaveManager({
    exportBytes: () => new Uint8Array([1]),
    schedule: { recoveryEnabled: false, idleEnabled: true, idleDelayMs: 30 },
    isDocumentBusy: () => busy,
    store,
    logger: { debug() {}, warn() {} },
  });
  const stop = manager.trackActivity(target);
  try {
    await manager.beginDocument({ fileName: 'long-edit.hwp', sourceFormat: 'hwp' });
    target.addEventListener('keydown', () => {
      manager.schedule('bold');
      // Advance only the clock during the synchronous command; timers cannot run yet.
      t.mock.timers.setTime(Date.now() + 50);
    }, { once: true });
    target.dispatchEvent(new Event('keydown'));
    t.mock.timers.tick(0);
    t.mock.timers.tick(10);
    await setImmediate();
    assert.equal(saved.length, 0, '명령 자체가 30ms를 넘겨도 종료 직후 저장하지 않는다');
    target.dispatchEvent(new Event('compositionstart'));
    t.mock.timers.tick(0);
    t.mock.timers.tick(60);
    await setImmediate();
    assert.equal(saved.length, 0, 'IME 조합 중 저장하지 않는다');
    busy = true;
    target.dispatchEvent(new Event('compositionend'));
    t.mock.timers.tick(0);
    t.mock.timers.tick(60);
    await setImmediate();
    assert.equal(saved.length, 0, '비동기 조판 중 저장하지 않는다');
    busy = false;
    target.dispatchEvent(new Event('input'));
    t.mock.timers.tick(0);
    t.mock.timers.tick(10);
    await setImmediate();
    assert.equal(saved.length, 0, '작업 완료 후에도 유휴 간격을 지킨다');
    t.mock.timers.tick(19);
    await setImmediate();
    assert.equal(saved.length, 0, '유휴 간격 직전에는 저장하지 않는다');
    t.mock.timers.tick(1);
    await setImmediate();
    assert.equal(saved.length, 1);
  } finally {
    stop();
    manager.dispose();
  }
});

test('AutosaveManager는 복구용 주기 저장을 별도 타이머로 예약한다', async () => {
  const { store, saved } = createStore();
  const eventBus = new EventBus();
  const manager = new AutosaveManager({
    exportBytes: () => new Uint8Array([2]),
    schedule: {
      recoveryEnabled: true,
      recoveryIntervalMs: 20,
      idleEnabled: false,
    },
    idFactory: () => 'draft-recovery',
    store,
    logger: { debug() {}, warn() {} },
  });

  manager.connect(eventBus);
  await manager.beginDocument({ fileName: 'recovery.hwp', sourceFormat: 'hwp' });
  eventBus.emit('document-mutated', 'typing');
  await tick();

  assert.equal(saved.length, 0);
  await sleep(25);
  assert.equal(saved.length, 1);
  assert.equal(saved[0].dirtyReason, 'recovery-interval');
});

test('AutosaveManager는 저장 상태 콜백을 보낸다', async () => {
  const { store } = createStore();
  const states: string[] = [];
  const manager = new AutosaveManager({
    exportBytes: () => new Uint8Array([3, 4]),
    schedule: {
      recoveryEnabled: false,
      idleEnabled: false,
    },
    idFactory: () => 'draft-status',
    store,
    logger: { debug() {}, warn() {} },
    onStatus(status) {
      states.push(status.state);
      if (status.state === 'saved') {
        assert.equal(status.byteLength, 2);
      }
    },
  });

  await manager.beginDocument({ fileName: 'status.hwp', sourceFormat: 'hwp' });
  await manager.flushNow('manual');

  assert.deepEqual(states, ['saving', 'saved']);
});

test('AutosaveManager는 저장 진행 중 discard가 끼어들면 저장 완료로 부활한 draft를 재삭제한다', async () => {
  const ops: string[] = [];
  let signalSaveEntered: () => void = () => {};
  const saveEntered = new Promise<void>((resolve) => {
    signalSaveEntered = resolve;
  });
  let resolveSave: () => void = () => {};
  const store: AutosaveStoreLike = {
    async saveDraft(draft) {
      signalSaveEntered();
      await new Promise<void>((resolve) => {
        resolveSave = resolve;
      });
      ops.push(`save:${draft.id}`);
    },
    async deleteDraft(id) {
      ops.push(`delete:${id}`);
    },
  };
  const manager = new AutosaveManager({
    exportBytes: () => new Uint8Array([1]),
    schedule: { recoveryEnabled: false, idleEnabled: false },
    idFactory: () => 'draft-race',
    store,
    logger: { debug() {}, warn() {} },
  });

  await manager.beginDocument({ fileName: 'race.hwp', sourceFormat: 'hwp' });
  const flushPromise = manager.flushNow('typing');
  await saveEntered; // 저장이 IndexedDB put 대기 중인 시점
  const discardPromise = manager.discardCurrentDraft('host-save');
  await discardPromise;
  resolveSave(); // put 완료 — draft 부활 시점
  await flushPromise;

  // discard 후 완료된 저장은 draft를 부활시키므로 반드시 재삭제되어야 한다
  assert.deepEqual(ops, ['delete:draft-race', 'save:draft-race', 'delete:draft-race']);
});

test('AutosaveManager는 discard 없는 정상 flush에서는 draft를 삭제하지 않는다', async () => {
  const { store, saved, deleted } = createStore();
  const manager = new AutosaveManager({
    exportBytes: () => new Uint8Array([6]),
    schedule: { recoveryEnabled: false, idleEnabled: false },
    idFactory: () => 'draft-plain',
    store,
    logger: { debug() {}, warn() {} },
  });

  await manager.beginDocument({ fileName: 'plain.hwp', sourceFormat: 'hwp' });
  await manager.flushNow('typing');

  assert.equal(saved.length, 1);
  assert.deepEqual(deleted, []);
});

test('AutosaveManager는 대기 중인 저장이 없으면 설정 변경만으로 draft를 저장하지 않는다', async () => {
  const { store, saved } = createStore();
  const manager = new AutosaveManager({
    exportBytes: () => new Uint8Array([7]),
    schedule: {
      recoveryEnabled: true,
      recoveryIntervalMs: 5,
      idleEnabled: true,
      idleDelayMs: 5,
    },
    idFactory: () => 'draft-settings',
    store,
    logger: { debug() {}, warn() {} },
  });

  await manager.beginDocument({ fileName: 'settings.hwp', sourceFormat: 'hwp' });
  manager.updateSchedule({ idleDelayMs: 1, recoveryIntervalMs: 1 });
  await sleep(10);

  assert.equal(saved.length, 0);
});

test('AutosaveManager는 보호 문서에서 평문 draft를 저장하지 않는다', async () => {
  const { store, saved } = createStore();
  const statuses: string[] = [];
  let exportCalls = 0;
  const manager = new AutosaveManager({
    exportBytes: () => {
      exportCalls += 1;
      return new Uint8Array([1, 2, 3, 4]);
    },
    isRecoveryBlocked: () => true,
    debounceMs: 0,
    minSaveIntervalMs: 0,
    now: () => 1_000,
    idFactory: () => 'draft-protected',
    store,
    onStatus: (status) => statuses.push(status.state),
  });

  await manager.beginDocument({ fileName: 'secret.hwp', sourceFormat: 'hwp' });
  await manager.flushNow('recovery-interval');

  assert.deepEqual(saved, []);
  assert.equal(exportCalls, 0);
  assert.ok(statuses.includes('blocked'));
});

test('AutosaveManager는 보호 문서 차단도 idle debounce로 합친다', async (t) => {
  t.mock.timers.enable({ apis: ['Date', 'setTimeout'], now: 1_000 });
  const { store, saved, deleted } = createStore();
  const eventBus = new EventBus();
  const statuses: string[] = [];
  let exportCalls = 0;
  const manager = new AutosaveManager({
    exportBytes: () => {
      exportCalls += 1;
      return new Uint8Array([1]);
    },
    isRecoveryBlocked: () => true,
    schedule: {
      recoveryEnabled: false,
      idleEnabled: true,
      idleDelayMs: 20,
    },
    idFactory: () => 'draft-protected-debounce',
    store,
    onStatus: (status) => statuses.push(status.state),
  });

  manager.connect(eventBus);
  await manager.beginDocument({ fileName: 'secret.hwp', sourceFormat: 'hwp' });
  for (let idx = 0; idx < 20; idx += 1) {
    t.mock.timers.tick(1);
    eventBus.emit('document-mutated', 'typing');
    eventBus.emit('document-changed', 'typing');
  }
  t.mock.timers.tick(19);
  await setImmediate();

  assert.deepEqual(saved, []);
  assert.deepEqual(deleted, []);
  assert.deepEqual(statuses, []);

  t.mock.timers.tick(1);
  await setImmediate();

  assert.deepEqual(saved, []);
  assert.deepEqual(deleted, ['draft-protected-debounce']);
  assert.equal(exportCalls, 0);
  assert.deepEqual(statuses, ['blocked']);
});

test('AutosaveManager는 자동저장이 꺼진 보호 문서에서 차단 알림도 예약하지 않는다', async () => {
  const { store, saved, deleted } = createStore();
  const eventBus = new EventBus();
  const statuses: string[] = [];
  let exportCalls = 0;
  const manager = new AutosaveManager({
    exportBytes: () => {
      exportCalls += 1;
      return new Uint8Array([1]);
    },
    isRecoveryBlocked: () => true,
    schedule: {
      recoveryEnabled: false,
      idleEnabled: false,
      idleDelayMs: 0,
    },
    idFactory: () => 'draft-protected-disabled',
    store,
    onStatus: (status) => statuses.push(status.state),
  });

  manager.connect(eventBus);
  await manager.beginDocument({ fileName: 'secret.hwp', sourceFormat: 'hwp' });
  eventBus.emit('document-mutated', 'typing');
  eventBus.emit('document-changed', 'typing');
  await sleep(5);

  assert.deepEqual(saved, []);
  assert.deepEqual(deleted, []);
  assert.equal(exportCalls, 0);
  assert.deepEqual(statuses, []);
});

test('AutosaveManager는 보호 상태로 바뀌면 남아 있던 draft를 폐기한다', async () => {
  const { store, saved, deleted } = createStore();
  let blocked = false;
  const manager = new AutosaveManager({
    exportBytes: () => new Uint8Array([1, 2, 3, 4]),
    isRecoveryBlocked: () => blocked,
    debounceMs: 0,
    minSaveIntervalMs: 0,
    now: () => 1_000,
    idFactory: () => 'draft-becomes-protected',
    store,
  });

  await manager.beginDocument({ fileName: 'doc.hwp', sourceFormat: 'hwp' });
  await manager.flushNow('recovery-interval');
  assert.equal(saved.length, 1);

  // 암호가 설정되어 보호 문서가 된 뒤에는 기존 평문 draft가 남지 않아야 한다.
  blocked = true;
  await manager.flushNow('recovery-interval');

  assert.equal(saved.length, 1);
  assert.ok(deleted.includes('draft-becomes-protected'));
});

test('AutosaveManager는 보호 해제 후 다시 draft를 저장한다', async () => {
  const { store, saved } = createStore();
  let blocked = true;
  const manager = new AutosaveManager({
    exportBytes: () => new Uint8Array([9, 9]),
    isRecoveryBlocked: () => blocked,
    debounceMs: 0,
    minSaveIntervalMs: 0,
    now: () => 2_000,
    idFactory: () => 'draft-unprotected',
    store,
  });

  await manager.beginDocument({ fileName: 'doc.hwp', sourceFormat: 'hwp' });
  await manager.flushNow('recovery-interval');
  assert.deepEqual(saved, []);

  blocked = false;
  await manager.flushNow('recovery-interval');
  assert.equal(saved.length, 1);
  assert.equal(saved[0]?.id, 'draft-unprotected');
});

test('문서가 교체되면 늦게 도착한 워커 바이트를 보호·저장하지 않는다', async () => {
  const { store, saved } = createStore();
  let complete!: (bytes: Uint8Array) => void;
  let protectedDrafts = 0;
  const manager = new AutosaveManager({
    store, idFactory: () => 'test',
    exportBytes: () => new Promise(resolve => { complete = resolve; }),
    protectDraft: async draft => { protectedDrafts++; return draft; },
  });
  await manager.beginDocument({ fileName: 'first.hwpx', sourceFormat: 'hwpx' });
  const pending = manager.flushNow();
  await manager.beginDocument({ fileName: 'second.hwpx', sourceFormat: 'hwpx' });
  complete(new Uint8Array([42]));
  await pending;
  assert.equal(protectedDrafts, 0);
  assert.equal(saved.length, 0);
  manager.dispose();
});
