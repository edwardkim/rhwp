import test from 'node:test';
import assert from 'node:assert/strict';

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

test('AutosaveManager는 쉴 때 자동저장 간격 전에는 draft를 저장하지 않는다', async () => {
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
  await tick();

  assert.equal(saved.length, 0);
  await sleep(25);
  assert.equal(saved.length, 1);
  assert.equal(saved[0].dirtyReason, 'typing');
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

test('AutosaveManager는 보호 문서 차단도 idle debounce로 합친다', async () => {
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
    eventBus.emit('document-mutated', 'typing');
    eventBus.emit('document-changed', 'typing');
  }
  await tick();

  assert.deepEqual(saved, []);
  assert.deepEqual(deleted, []);
  assert.deepEqual(statuses, []);

  await sleep(25);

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

test('AutosaveManager.preserveCurrentDraft는 문서 전환 시 보존한 복구본을 지우지 않는다', async () => {
  const { store, saved, deleted } = createStore();
  const eventBus = new EventBus();
  const ids = ['draft-old', 'draft-new'];
  const manager = new AutosaveManager({
    exportBytes: () => new Uint8Array([7]),
    debounceMs: 60_000,
    minSaveIntervalMs: 0,
    idFactory: () => ids.shift() ?? 'draft-extra',
    store,
    logger: { debug() {}, warn() {} },
  });

  manager.connect(eventBus);
  await manager.beginDocument({ fileName: 'old.hwp', sourceFormat: 'hwp' });
  eventBus.emit('document-mutated', 'typing');
  assert.equal(await manager.preserveCurrentDraft(), true);
  assert.deepEqual(saved.map((d) => d.id), ['draft-old']);

  await manager.beginDocument({ fileName: 'new.hwp', sourceFormat: 'hwp' }, { discardPreviousDraft: true });
  assert.deepEqual(deleted, [], '보존한 복구본은 새 문서 시작으로 지워지지 않는다');
});

test('AutosaveManager.preserveCurrentDraft 뒤 문서 열기가 실패하면 현재 문서의 자동저장이 이어진다', async () => {
  const { store, saved } = createStore();
  const eventBus = new EventBus();
  let payload = 1;
  const manager = new AutosaveManager({
    exportBytes: () => new Uint8Array([payload]),
    debounceMs: 0,
    minSaveIntervalMs: 0,
    idFactory: () => 'draft-keep',
    store,
    logger: { debug() {}, warn() {} },
  });

  manager.connect(eventBus);
  await manager.beginDocument({ fileName: 'keep.hwp', sourceFormat: 'hwp' });
  eventBus.emit('document-mutated', 'typing');
  await tick();
  assert.equal(await manager.preserveCurrentDraft(), true);
  const before = saved.length;

  // 열기 실패: beginDocument 가 불리지 않은 채 사용자가 계속 편집한다.
  payload = 2;
  eventBus.emit('document-mutated', 'typing-after-failed-open');
  await tick();
  assert.equal(saved.length, before + 1, '이후 편집도 복구본에 계속 기록된다');
  assert.equal(saved.at(-1)?.id, 'draft-keep');
  assert.deepEqual([...(saved.at(-1)?.data ?? [])], [2]);
});

/** saveDraft 완료를 테스트가 직접 풀어 주는 저장소. 느린 IndexedDB 기록을 흉내 낸다. */
function createGatedStore() {
  const saved: AutosaveDraft[] = [];
  const gates: Array<() => void> = [];
  let gated = false;
  const store: AutosaveStoreLike = {
    async saveDraft(draft) {
      const copy = { ...draft, data: new Uint8Array(draft.data) };
      if (gated) await new Promise<void>((resolve) => gates.push(resolve));
      saved.push(copy);
    },
    async deleteDraft() {},
  };
  return {
    store,
    saved,
    hold() { gated = true; },
    releaseAll() { gated = false; for (const g of gates.splice(0)) g(); },
    pending: () => gates.length,
  };
}

test('AutosaveManager.preserveCurrentDraft는 기록 중 들어온 편집까지 복구본에 담는다', async () => {
  const gate = createGatedStore();
  const eventBus = new EventBus();
  let payload = 1;
  const manager = new AutosaveManager({
    exportBytes: () => new Uint8Array([payload]),
    debounceMs: 60_000,
    minSaveIntervalMs: 60_000,
    idFactory: () => 'draft-race',
    store: gate.store,
    logger: { debug() {}, warn() {} },
  });

  manager.connect(eventBus);
  await manager.beginDocument({ fileName: 'race.hwp', sourceFormat: 'hwp' });
  eventBus.emit('document-mutated', 'first-edit');

  gate.hold();
  const preserved = manager.preserveCurrentDraft();
  await tick();
  assert.equal(gate.pending(), 1, '첫 편집의 복구본 기록이 지연 중이다');

  // 기록이 끝나기 전에 글을 더 입력한다.
  payload = 2;
  eventBus.emit('document-mutated', 'second-edit');
  gate.releaseAll();

  assert.equal(await preserved, true);
  assert.deepEqual([...(gate.saved.at(-1)?.data ?? [])], [2], '마지막 입력까지 복구본에 남는다');
});

test('AutosaveManager.preserveCurrentDraft는 앞선 기록이 진행 중일 때도 마지막 편집을 담는다', async () => {
  const gate = createGatedStore();
  const eventBus = new EventBus();
  let payload = 1;
  const manager = new AutosaveManager({
    exportBytes: () => new Uint8Array([payload]),
    debounceMs: 0,
    minSaveIntervalMs: 60_000,
    idFactory: () => 'draft-race-idle',
    store: gate.store,
    logger: { debug() {}, warn() {} },
  });

  manager.connect(eventBus);
  await manager.beginDocument({ fileName: 'race.hwp', sourceFormat: 'hwp' });
  gate.hold();
  eventBus.emit('document-mutated', 'first-edit');
  await tick();
  assert.equal(gate.pending(), 1, '첫 편집의 자동 기록이 지연 중이다');

  payload = 2;
  eventBus.emit('document-mutated', 'second-edit');
  const preserved = manager.preserveCurrentDraft();
  await sleep(30);
  gate.releaseAll();

  assert.equal(await preserved, true);
  assert.deepEqual([...(gate.saved.at(-1)?.data ?? [])], [2]);
});

test('AutosaveManager.preserveCurrentDraft는 기록이 끝나지 않으면 보존 실패를 돌려준다', async () => {
  const gate = createGatedStore();
  const eventBus = new EventBus();
  const manager = new AutosaveManager({
    exportBytes: () => new Uint8Array([1]),
    debounceMs: 60_000,
    minSaveIntervalMs: 60_000,
    idFactory: () => 'draft-stuck',
    store: gate.store,
    logger: { debug() {}, warn() {} },
  });

  manager.connect(eventBus);
  await manager.beginDocument({ fileName: 'stuck.hwp', sourceFormat: 'hwp' });
  eventBus.emit('document-mutated', 'edit');
  gate.hold();
  void manager.flushNow('slow-write');
  await tick();

  // 앞선 기록이 대기 한도(약 2초)를 넘겨도 끝나지 않으면 저장 확인으로 돌아가야 한다.
  assert.equal(await manager.preserveCurrentDraft(), false);
  gate.releaseAll();
});

test('AutosaveManager는 보존 뒤 들어온 편집을 기다리지 않고 복구본에 다시 기록한다', async () => {
  const gate = createGatedStore();
  const eventBus = new EventBus();
  let payload = 1;
  const manager = new AutosaveManager({
    exportBytes: () => new Uint8Array([payload]),
    debounceMs: 60_000,
    minSaveIntervalMs: 60_000,
    idFactory: () => 'draft-after',
    store: gate.store,
    logger: { debug() {}, warn() {} },
  });

  manager.connect(eventBus);
  await manager.beginDocument({ fileName: 'after.hwp', sourceFormat: 'hwp' });
  eventBus.emit('document-mutated', 'edit');
  assert.equal(await manager.preserveCurrentDraft(), true);

  // 문서 전환을 기다리는 사이의 입력은 10분 주기를 기다리지 않고 곧바로 기록된다.
  payload = 3;
  eventBus.emit('document-mutated', 'late-edit');
  await tick();
  assert.deepEqual([...(gate.saved.at(-1)?.data ?? [])], [3]);
});
