// 비시각 검사. [#10834] 숨은 페이지는 그리지 않고 브라우저가 타이머도 늦추므로, 그리기를 기다리지 않는다.
// 기대값은 브라우저 규칙에서 온다: 숨은 페이지에서는 requestAnimationFrame이 불리지 않고 타이머는 늦게 온다.
import assert from 'node:assert/strict';
import test from 'node:test';
import { browserPaintWaitHost, waitForNextPaint, type PaintWaitHost } from '../src/core/next-paint.ts';

/** 프레임과 타이머가 스스로는 오지 않는 페이지. 검사가 직접 보낸다. */
function fakePage(hidden: boolean) {
  const frames: (() => void)[] = [];
  const timers: { callback: () => void; ms: number }[] = [];
  const listeners = new Set<() => void>();
  const state = { hidden };
  const host: PaintWaitHost = {
    isHidden: () => state.hidden,
    requestFrame: (callback) => { frames.push(callback); },
    setTimer: (callback, ms) => { timers.push({ callback, ms }); },
    onVisibilityChange(callback) {
      listeners.add(callback);
      return () => { listeners.delete(callback); };
    },
    nextTask: browserPaintWaitHost.nextTask,
  };
  return {
    host,
    frames,
    timers,
    listeners,
    setHidden(next: boolean) {
      state.hidden = next;
      for (const listener of [...listeners]) listener();
    },
  };
}

/** 프레임과 타이머 없이 끝났는지 본다. 이벤트 루프를 몇 번 넘겨도 안 끝나면 기다리는 것이다. */
async function settled(promise: Promise<void>): Promise<boolean> {
  let done = false;
  void promise.then(() => { done = true; });
  for (let turn = 0; turn < 5 && !done; turn++) await new Promise<void>(resolve => setImmediate(resolve));
  return done;
}

test('a hidden page does not wait for a frame or a timer', async () => {
  const page = fakePage(true);
  const wait = waitForNextPaint(page.host);
  assert.equal(await settled(wait), true, '프레임과 타이머가 오지 않아도 끝나야 한다');
  assert.equal(page.listeners.size, 0);
});

test('a hidden page still yields to the event loop once', async () => {
  const page = fakePage(true);
  let done = false;
  const wait = waitForNextPaint(page.host).then(() => { done = true; });
  for (let turn = 0; turn < 10; turn++) await Promise.resolve();
  assert.equal(done, false, '같은 작업 안에서 바로 이어 가지 않는다');
  assert.equal(await settled(wait), true);
});

test('a page hidden while waiting stops waiting', async () => {
  const page = fakePage(false);
  const wait = waitForNextPaint(page.host);
  assert.equal(await settled(wait), false, '보이는 동안에는 프레임이나 타이머를 기다린다');
  page.setHidden(true);
  assert.equal(await settled(wait), true, '숨으면 더 기다리지 않는다');
  assert.equal(page.listeners.size, 0, '끝나면 visibilitychange를 더 듣지 않는다');
});

test('a visible page waits for the second frame', async () => {
  const page = fakePage(false);
  const wait = waitForNextPaint(page.host);
  page.setHidden(false);
  assert.equal(await settled(wait), false, '보이는 채로 온 visibilitychange에는 끝나지 않는다');
  assert.equal(page.frames.length, 1);
  page.frames.shift()!();
  assert.equal(await settled(wait), false, '첫 프레임에서는 아직 그려지지 않았다');
  assert.equal(page.frames.length, 1);
  page.frames.shift()!();
  assert.equal(await settled(wait), true);
  assert.equal(page.listeners.size, 0, '끝나면 visibilitychange를 더 듣지 않는다');
});

test('a visible page stops waiting after 50 ms when no frame comes', async () => {
  const page = fakePage(false);
  const wait = waitForNextPaint(page.host);
  assert.deepEqual(page.timers.map(timer => timer.ms), [50]);
  assert.equal(await settled(wait), false);
  page.timers[0].callback();
  assert.equal(await settled(wait), true);
  assert.equal(page.listeners.size, 0, '끝나면 visibilitychange를 더 듣지 않는다');
});
