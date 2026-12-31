/**
 * Studio 로깅 프레임워크 (#11253).
 *
 * ## 개발자/사용자 채널 구분 계약
 * - 이 모듈(log.*)은 **개발자 진단 전용**이다. 콘솔에만 출력하며 한국어 평문을
 *   허용한다(i18n 불요). src 안에서 console.*를 직접 호출하지 않는다
 *   (tests/no-direct-console.test.ts가 강제).
 * - **사용자가 보고 행동해야 하는 메시지**는 콘솔이 아니라 `ui/toast.ts`와
 *   대화상자가 유일한 경로다. 사용자 문구는 i18n `t()` 카탈로그를 거친다.
 *
 * ## 전역 레벨
 * silent < error < warn < info < debug. 결정 우선순위:
 * URL `?rhwp-log=<level>` → `localStorage['rhwp:log-level']` → 기본값
 * (Vite DEV=info, 프로덕션=warn, 그 외 환경(node 테스트 등)=debug).
 * 런타임 전환: `window.rhwpLog.setLevel('debug')` (현장 debug 수집용).
 *
 * ## stopwatch — 개발모드 구간 성능 측정 토대
 * `const sw = stopwatch('initDoc'); sw.lap('폰트 로딩'); …; sw.stop();`
 * performance.now() 기반 lap별 ms와 총계를 debug 레벨에 표로 출력하고,
 * performance.mark/measure 연동으로 DevTools Performance 타임라인에도 구간을
 * 남긴다. 생성 시점 레벨이 debug 미만이면 no-op 객체를 반환해 오버헤드가 없다.
 */

export type LogLevel = 'silent' | 'error' | 'warn' | 'info' | 'debug';

// Vite가 빌드 시 리터럴로 치환하는 식별자 — 브라우저 타입 환경에는 없다.
declare const process: { env?: { NODE_ENV?: string } } | undefined;

const ORDER: Record<LogLevel, number> = { silent: 0, error: 1, warn: 2, info: 3, debug: 4 };

const LEVEL_STORAGE_KEY = 'rhwp:log-level';
const LEVEL_URL_PARAM = 'rhwp-log';

function isLogLevel(value: unknown): value is LogLevel {
  return typeof value === 'string' && value in ORDER;
}

function resolveInitialLevel(): LogLevel {
  // 1) URL 쿼리 — 새로고침 한 번으로 바꾸는 임시 전환
  try {
    if (typeof location !== 'undefined' && location.search) {
      const fromUrl = new URLSearchParams(location.search).get(LEVEL_URL_PARAM);
      if (isLogLevel(fromUrl)) return fromUrl;
    }
  } catch { /* URL 접근 불가 환경(worker 일부) — 무시 */ }
  // 2) localStorage — 브라우저에 고정하는 전환
  try {
    if (typeof localStorage !== 'undefined') {
      const stored = localStorage.getItem(LEVEL_STORAGE_KEY);
      if (isLogLevel(stored)) return stored;
    }
  } catch { /* privacy mode 등에서 접근이 throw — 무시 */ }
  // 3) 빌드 모드 기본값. `process.env.NODE_ENV`는 Vite가 빌드 시점에 리터럴로
  //    치환한다(프로덕션 'production', dev 서버 'development'). `import.meta`를
  //    쓰지 않는 이유: 테스트의 CommonJS 컴파일 경로(load-compiled-engine)에서
  //    구문 오류가 되기 때문이다.
  let mode: string | undefined;
  try { mode = process!.env!.NODE_ENV; } catch { mode = undefined; }
  if (mode === 'production') return 'warn';
  if (mode === 'development') return 'info';
  return 'debug'; // Vite 밖(node 테스트 등)은 이행 전과 같은 전량 출력
}

let currentLevel: LogLevel = resolveInitialLevel();

export function getLogLevel(): LogLevel {
  return currentLevel;
}

/** 전역 레벨을 바꾼다. persist=true면 localStorage에 고정한다. */
export function setLogLevel(level: LogLevel, persist = false): void {
  if (!isLogLevel(level)) return;
  currentLevel = level;
  if (persist) {
    try { localStorage.setItem(LEVEL_STORAGE_KEY, level); } catch { /* 무시 */ }
  }
}

function enabled(level: Exclude<LogLevel, 'silent'>): boolean {
  return ORDER[currentLevel] >= ORDER[level];
}

export interface Logger {
  error(...args: unknown[]): void;
  warn(...args: unknown[]): void;
  info(...args: unknown[]): void;
  debug(...args: unknown[]): void;
  /** info 레벨 게이트의 console.table 전달. */
  table(data: unknown, columns?: string[]): void;
  /** `[tag]` 접두가 자동으로 붙는 하위 로거. */
  scope(tag: string): Logger;
}

function makeLogger(prefix: string): Logger {
  const withPrefix = (args: unknown[]): unknown[] => (prefix ? [prefix, ...args] : args);
  return {
    // console.*는 호출 시점에 참조한다 — 테스트의 console.warn 몽키패치 스파이 호환.
    error: (...args) => { if (enabled('error')) console.error(...withPrefix(args)); },
    warn: (...args) => { if (enabled('warn')) console.warn(...withPrefix(args)); },
    info: (...args) => { if (enabled('info')) console.log(...withPrefix(args)); },
    debug: (...args) => { if (enabled('debug')) console.debug(...withPrefix(args)); },
    table: (data, columns) => { if (enabled('info')) console.table(data, columns); },
    scope: (tag) => makeLogger(prefix ? `${prefix}[${tag}]` : `[${tag}]`),
  };
}

/** 기본 로거. 모듈별 접두는 `log.scope('WasmBridge')`. */
export const log: Logger = makeLogger('');

// ---------------------------------------------------------------------------
// stopwatch
// ---------------------------------------------------------------------------

export interface Stopwatch {
  /** 직전 구간을 label로 마감하고 다음 구간을 시작한다. 반환: 구간 ms. */
  lap(label: string): number;
  /** 측정을 끝내고 lap 표와 총계를 debug 레벨에 출력한다. 반환: 총 ms. */
  stop(): number;
}

const NOOP_STOPWATCH: Stopwatch = { lap: () => 0, stop: () => 0 };

function markSafe(name: string): void {
  try { performance.mark(name); } catch { /* mark 미지원 환경 — 무시 */ }
}

function measureSafe(name: string, startMark: string, endMark: string): void {
  try { performance.measure(name, startMark, endMark); } catch { /* 무시 */ }
}

/**
 * 구간 성능 측정. 생성 시점 레벨이 debug 미만이면 no-op를 반환한다(오버헤드 0).
 * 측정 중 레벨을 내려도 이미 만든 stopwatch는 끝까지 측정한다.
 */
export function stopwatch(name: string): Stopwatch {
  if (!enabled('debug')) return NOOP_STOPWATCH;
  const t0 = performance.now();
  markSafe(`${name}:start`);
  let lapStart = t0;
  let lapIndex = 0;
  let prevMark = `${name}:start`;
  const rows: { 구간: string; ms: number }[] = [];
  return {
    lap(label: string): number {
      const now = performance.now();
      const ms = now - lapStart;
      lapIndex += 1;
      const lapMark = `${name}:${lapIndex}:${label}`;
      markSafe(lapMark);
      measureSafe(`${name} — ${label}`, prevMark, lapMark);
      prevMark = lapMark;
      rows.push({ 구간: label, ms: Math.round(ms * 10) / 10 });
      lapStart = now;
      return ms;
    },
    stop(): number {
      const now = performance.now();
      const total = now - t0;
      markSafe(`${name}:stop`);
      measureSafe(`${name} — 총계`, `${name}:start`, `${name}:stop`);
      if (enabled('debug')) {
        console.log(`[stopwatch] ${name} 총 ${Math.round(total * 10) / 10}ms`);
        if (rows.length > 0) console.table(rows);
      }
      return total;
    },
  };
}

// 현장 debug 수집용 전역 노출 — 프로덕션에서도 사용자가 콘솔에서 레벨을 올릴 수 있다.
declare global {
  interface Window {
    rhwpLog?: { setLevel: typeof setLogLevel; getLevel: typeof getLogLevel };
  }
}
if (typeof window !== 'undefined') {
  window.rhwpLog = { setLevel: setLogLevel, getLevel: getLogLevel };
}
