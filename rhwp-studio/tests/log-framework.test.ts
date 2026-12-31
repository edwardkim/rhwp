/**
 * #11253 — 로깅 프레임워크 계약: 전역 레벨 게이트, 구독 스트림(onLogEntry),
 * stopwatch의 레벨/구독 활성 조건과 entry 발행.
 */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  applyExternalDefaultLevel, getLogLevel, log, logLevelFromDial, onLogEntry, setLogLevel, stopwatch, type LogEntry,
} from '../src/core/log.ts';

function withLevel<T>(level: Parameters<typeof setLogLevel>[0], run: () => T): T {
  const previous = getLogLevel();
  setLogLevel(level);
  try { return run(); } finally { setLogLevel(previous); }
}

test('전역 레벨이 콘솔 출력을 게이트한다', () => {
  const calls: string[] = [];
  const previousLog = console.log;
  const previousWarn = console.warn;
  console.log = () => { calls.push('log'); };
  console.warn = () => { calls.push('warn'); };
  try {
    withLevel('warn', () => {
      log.info('숨어야 한다');
      log.warn('보여야 한다');
    });
  } finally {
    console.log = previousLog;
    console.warn = previousWarn;
  }
  assert.deepEqual(calls, ['warn']);
});

test('onLogEntry 구독은 콘솔 게이트와 무관하게 전체 스트림을 받고, 해지가 동작한다', () => {
  const seen: LogEntry[] = [];
  const unsubscribe = onLogEntry((entry) => seen.push(entry));
  try {
    withLevel('error', () => {
      log.debug('게이트 아래 지점', 42);
    });
  } finally {
    unsubscribe();
  }
  log.debug('해지 후 — 받으면 안 된다');
  assert.equal(seen.length, 1);
  const only = seen[0];
  assert.equal(only.kind, 'log');
  assert.equal(only.level, 'debug');
  assert.deepEqual(only.args, ['게이트 아래 지점', 42]);
});

test('scope 접두가 entry args에도 붙는다', () => {
  const seen: LogEntry[] = [];
  const unsubscribe = onLogEntry((entry) => seen.push(entry));
  try {
    withLevel('silent', () => log.scope('테스트모듈').warn('메시지'));
  } finally {
    unsubscribe();
  }
  assert.equal(seen.length, 1);
  assert.equal(seen[0].kind, 'log');
  assert.deepEqual((seen[0] as Extract<LogEntry, { kind: 'log' }>).args, ['[테스트모듈]', '메시지']);
});

test('stopwatch는 debug 미만+구독자 없음이면 no-op, 구독자가 있으면 레벨과 무관하게 측정한다', () => {
  // ① no-op 조건: 레벨을 내리고 구독자 없음 → lap/stop 모두 0
  withLevel('info', () => {
    const sw = stopwatch('noop-구간');
    sw.lap('아무것');
    assert.equal(sw.stop(), 0);
  });
  // ② 구독자 활성: 레벨이 info여도 측정하고 entry를 발행, 콘솔에는 내지 않는다
  const entries: LogEntry[] = [];
  const consoleCalls: unknown[] = [];
  const previousLog = console.log;
  console.log = (...args: unknown[]) => { consoleCalls.push(args); };
  const unsubscribe = onLogEntry((entry) => { if (entry.kind === 'stopwatch') entries.push(entry); });
  try {
    withLevel('info', () => {
      const sw = stopwatch('측정-구간');
      sw.lap('첫 구간');
      assert.ok(sw.stop() >= 0);
    });
  } finally {
    unsubscribe();
    console.log = previousLog;
  }
  assert.equal(entries.length, 1);
  const entry = entries[0] as Extract<LogEntry, { kind: 'stopwatch' }>;
  assert.equal(entry.name, '측정-구간');
  assert.equal(entry.laps.length, 1);
  assert.equal(entry.laps[0].label, '첫 구간');
  assert.ok(entry.totalMs >= entry.laps[0].ms);
  assert.equal(consoleCalls.length, 0, 'info 레벨에서는 콘솔 출력이 없어야 한다');
});

test('debug 레벨 stopwatch는 콘솔에도 총계를 낸다', () => {
  const consoleLines: string[] = [];
  const previousLog = console.log;
  const previousTable = console.table;
  console.log = (...args: unknown[]) => { consoleLines.push(args.map(String).join(' ')); };
  console.table = () => {};
  try {
    withLevel('debug', () => {
      const sw = stopwatch('콘솔-구간');
      sw.lap('구간1');
      sw.stop();
    });
  } finally {
    console.log = previousLog;
    console.table = previousTable;
  }
  assert.ok(consoleLines.some((line) => line.includes('[stopwatch] 콘솔-구간 총')));
});

test('?rhwp-dev 숫자 다이얼 0~5가 레벨로 해석된다', () => {
  assert.equal(logLevelFromDial('0'), 'silent');
  assert.equal(logLevelFromDial('1'), 'error');
  assert.equal(logLevelFromDial('2'), 'warn');
  assert.equal(logLevelFromDial('3'), 'info');
  assert.equal(logLevelFromDial('4'), 'debug');
  assert.equal(logLevelFromDial('5'), 'debug'); // 5 = debug + 디버깅 레이어(main.ts 판정)
  assert.equal(logLevelFromDial('6'), null);
  assert.equal(logLevelFromDial('-1'), null);
  assert.equal(logLevelFromDial('debug'), null);
  assert.equal(logLevelFromDial(''), null);
  assert.equal(logLevelFromDial(null), null);
});

test('print/printTable은 전역 레벨 게이트를 우회한다(자체 opt-in 채널 전용)', () => {
  const consoleCalls: string[] = [];
  const tableCalls: unknown[] = [];
  const previousLog = console.log;
  const previousTable = console.table;
  console.log = (...args: unknown[]) => { consoleCalls.push(args.map(String).join(' ')); };
  console.table = (data: unknown) => { tableCalls.push(data); };
  const seen: LogEntry[] = [];
  const unsubscribe = onLogEntry((entry) => seen.push(entry));
  try {
    withLevel('silent', () => {
      log.print('[compare] 우회 출력');
      log.printTable([{ a: 1 }]);
      log.scope('도구').print('접두 확인');
    });
  } finally {
    unsubscribe();
    console.log = previousLog;
    console.table = previousTable;
  }
  assert.deepEqual(consoleCalls, ['[compare] 우회 출력', '[도구] 접두 확인']);
  assert.equal(tableCalls.length, 1);
  // 레이어 구독 스트림에도 흐른다
  assert.equal(seen.filter((entry) => entry.kind === 'log').length, 2);
});

test('applyExternalDefaultLevel 은 기본 출처만 덮고, 수동 지정 뒤에는 거부한다 (#11268)', async () => {
  // 신선한 모듈 인스턴스(query 로 캐시 분리): location 없음 → 출처 'default'
  const fresh = await import('../src/core/log.ts?external-default-fresh');
  assert.equal(fresh.applyExternalDefaultLevel('info'), true);
  assert.equal(fresh.getLogLevel(), 'info');
  // 외부 설정은 반복 적용 가능(출처 'external' 은 명시 지정이 아니다)
  assert.equal(fresh.applyExternalDefaultLevel('debug'), true);
  assert.equal(fresh.getLogLevel(), 'debug');
  // 수동 지정 뒤에는 덮지 않는다
  fresh.setLogLevel('error');
  assert.equal(fresh.applyExternalDefaultLevel('info'), false);
  assert.equal(fresh.getLogLevel(), 'error');
  // 본 모듈(이 파일 위쪽에서 setLogLevel 을 썼으므로 출처 'manual')에서도 거부
  assert.equal(applyExternalDefaultLevel('debug'), false);
});
