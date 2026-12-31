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
 * URL `?rhwp-dev=<0~5>`(숫자 다이얼, 5=debug+레이어) → URL `?rhwp-log=<level>`
 * → `localStorage['rhwp:log-level']` → 기본값
 * (Vite dev·프로덕션=warn, 그 외 환경(node 테스트 등)=debug).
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
/** 숫자 다이얼 매개변수: `?rhwp-dev=0~5`. 0=silent 1=error 2=warn 3=info
 *  4=debug 5=debug+디버깅 레이어(레이어 표시는 main.ts가 판정). */
const DIAL_URL_PARAM = 'rhwp-dev';
const DIAL_LEVELS: LogLevel[] = ['silent', 'error', 'warn', 'info', 'debug', 'debug'];

function isLogLevel(value: unknown): value is LogLevel {
  return typeof value === 'string' && value in ORDER;
}

/** `?rhwp-dev=N`(또는 `rhwp_dev`) 숫자 값 → 레벨. 범위 밖·비숫자는 null. */
export function logLevelFromDial(value: string | null | undefined): LogLevel | null {
  if (value == null || !/^[0-5]$/.test(value)) return null;
  return DIAL_LEVELS[Number(value)];
}

/** 현재 레벨의 출처 — 확장 설정(applyExternalDefaultLevel)의 적용 가능 여부 판정에 쓴다.
 *  'url'(다이얼·이름)과 'manual'(setLogLevel)은 외부 기본값이 덮지 못한다. */
type LogLevelSource = 'url' | 'localStorage' | 'external' | 'default' | 'manual';

function resolveInitialLevel(): { level: LogLevel; source: LogLevelSource } {
  // 1) URL 쿼리 — 새로고침 한 번으로 바꾸는 임시 전환.
  //    숫자 다이얼(rhwp-dev)이 이름 지정(rhwp-log)보다 우선한다.
  try {
    if (typeof location !== 'undefined' && location.search) {
      const params = new URLSearchParams(location.search);
      const fromDial = logLevelFromDial(params.get(DIAL_URL_PARAM) ?? params.get('rhwp_dev'));
      if (fromDial) return { level: fromDial, source: 'url' };
      const fromUrl = params.get(LEVEL_URL_PARAM);
      if (isLogLevel(fromUrl)) return { level: fromUrl, source: 'url' };
    }
  } catch { /* URL 접근 불가 환경(worker 일부) — 무시 */ }
  // 2) localStorage — 브라우저에 고정하는 전환
  try {
    if (typeof localStorage !== 'undefined') {
      const stored = localStorage.getItem(LEVEL_STORAGE_KEY);
      if (isLogLevel(stored)) return { level: stored, source: 'localStorage' };
    }
  } catch { /* privacy mode 등에서 접근이 throw — 무시 */ }
  // 3) 빌드 모드 기본값. `process.env.NODE_ENV`는 Vite가 빌드 시점에 리터럴로
  //    치환한다(프로덕션 'production', dev 서버 'development'). `import.meta`를
  //    쓰지 않는 이유: 테스트의 CommonJS 컴파일 경로(load-compiled-engine)에서
  //    구문 오류가 되기 때문이다.
  let mode: string | undefined;
  try { mode = process!.env!.NODE_ENV; } catch { mode = undefined; }
  // dev 서버도 warn — 기본 로딩 콘솔은 조용하게, 진단은 ?rhwp-dev=0~5·
  // ?rhwp-log=이름·rhwpLog.setLevel()로 올린다(2026-12-31 작업지시).
  if (mode === 'production' || mode === 'development') return { level: 'warn', source: 'default' };
  return { level: 'debug', source: 'default' }; // Vite 밖(node 테스트 등)은 전량 출력
}

const initial = resolveInitialLevel();
let currentLevel: LogLevel = initial.level;
let currentSource: LogLevelSource = initial.source;

export function getLogLevel(): LogLevel {
  return currentLevel;
}

/** 전역 레벨을 바꾼다. persist=true면 localStorage에 고정한다. */
export function setLogLevel(level: LogLevel, persist = false): void {
  if (!isLogLevel(level)) return;
  currentLevel = level;
  currentSource = 'manual';
  if (persist) {
    try { localStorage.setItem(LEVEL_STORAGE_KEY, level); } catch { /* 무시 */ }
  }
}

/**
 * 확장 옵션 설정(#11268) 같은 **외부 기본값** 적용 — 빌드 기본만 대체한다.
 * 우선순위: URL 다이얼·?rhwp-log > setLogLevel 수동 > localStorage 고정 >
 * **외부 설정** > 빌드 기본. localStorage 를 외부 설정보다 위에 두는 이유:
 * localStorage 고정은 반드시 의도적 콘솔 호출(`rhwpLog.setLevel(level, true)`)로만
 * 생기지만, 옵션 저장은 전체 키를 기록하므로 무관한 옵션 변경만으로도
 * viewerLogLevel 기본값이 "저장된 값"이 될 수 있기 때문이다(#11269 리뷰).
 * 적용 여부를 반환한다.
 */
export function applyExternalDefaultLevel(level: LogLevel): boolean {
  if (!isLogLevel(level)) return false;
  if (currentSource === 'url' || currentSource === 'manual' || currentSource === 'localStorage') return false;
  currentLevel = level;
  currentSource = 'external';
  return true;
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
  /** 자체 opt-in 스위치를 통과한 진단·대화형 개발 도구 전용(#11253 리뷰 보정).
   *  전역 레벨 게이트를 우회해 항상 콘솔에 낸다 — compareDbg(?compareDebug=1)나
   *  rhwpDev.help()처럼 "사용자가 명시적으로 켜거나 호출한" 출력에만 쓴다.
   *  일반 코드 경로에서는 금지. */
  print(...args: unknown[]): void;
  /** print의 console.table 판 — 전역 레벨 게이트 우회. */
  printTable(data: unknown, columns?: string[]): void;
  /** `[tag]` 접두가 자동으로 붙는 하위 로거. */
  scope(tag: string): Logger;
}

// ---------------------------------------------------------------------------
// 구독 — 디버깅 출력 레이어(#11253 `?rhwp-dev=1`) 등 레이어가 로그 스트림을 받는다.
// 콘솔 게이트(전역 레벨)와 독립적으로 모든 entry를 전달하고, 필터는 구독자 몫이다.
// 구독자가 없으면 발행 비용은 Set.size 확인 한 번뿐이다.
// ---------------------------------------------------------------------------

export type LogEntry =
  | { kind: 'log'; time: number; level: Exclude<LogLevel, 'silent'>; args: unknown[] }
  | { kind: 'stopwatch'; time: number; name: string; totalMs: number; laps: { label: string; ms: number }[] };

export type LogListener = (entry: LogEntry) => void;

const logListeners = new Set<LogListener>();

/** 로그 entry 구독. 반환된 함수로 해지한다. 구독자 예외는 삼킨다(진단이 본 흐름을 깨지 않게). */
export function onLogEntry(listener: LogListener): () => void {
  logListeners.add(listener);
  return () => { logListeners.delete(listener); };
}

function publish(entry: LogEntry): void {
  for (const listener of logListeners) {
    try { listener(entry); } catch { /* 구독자 예외 무시 */ }
  }
}

function emit(level: Exclude<LogLevel, 'silent'>, args: unknown[]): void {
  if (logListeners.size > 0) publish({ kind: 'log', time: Date.now(), level, args });
}

function makeLogger(prefix: string): Logger {
  const withPrefix = (args: unknown[]): unknown[] => (prefix ? [prefix, ...args] : args);
  return {
    // console.*는 호출 시점에 참조한다 — 테스트의 console.warn 몽키패치 스파이 호환.
    error: (...args) => { const a = withPrefix(args); emit('error', a); if (enabled('error')) console.error(...a); },
    warn: (...args) => { const a = withPrefix(args); emit('warn', a); if (enabled('warn')) console.warn(...a); },
    info: (...args) => { const a = withPrefix(args); emit('info', a); if (enabled('info')) console.log(...a); },
    debug: (...args) => { const a = withPrefix(args); emit('debug', a); if (enabled('debug')) console.debug(...a); },
    table: (data, columns) => { if (enabled('info')) console.table(data, columns); },
    print: (...args) => { const a = withPrefix(args); emit('info', a); console.log(...a); },
    printTable: (data, columns) => { console.table(data, columns); },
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
 * 구간 성능 측정. 생성 시점에 debug 레벨도 아니고 로그 구독자(디버깅 레이어)도
 * 없으면 no-op를 반환한다(오버헤드 0). 측정 중 레벨을 내려도 끝까지 측정한다.
 * 결과는 debug 레벨이면 콘솔에, 구독자에게는 레벨과 무관하게 entry로 전달한다.
 */
export function stopwatch(name: string): Stopwatch {
  if (!enabled('debug') && logListeners.size === 0) return NOOP_STOPWATCH;
  const t0 = performance.now();
  markSafe(`${name}:start`);
  let lapStart = t0;
  let lapIndex = 0;
  let prevMark = `${name}:start`;
  const rows: { label: string; ms: number }[] = [];
  return {
    lap(label: string): number {
      const now = performance.now();
      const ms = now - lapStart;
      lapIndex += 1;
      const lapMark = `${name}:${lapIndex}:${label}`;
      markSafe(lapMark);
      measureSafe(`${name} — ${label}`, prevMark, lapMark);
      prevMark = lapMark;
      rows.push({ label, ms: Math.round(ms * 10) / 10 });
      lapStart = now;
      return ms;
    },
    stop(): number {
      const now = performance.now();
      const total = now - t0;
      markSafe(`${name}:stop`);
      measureSafe(`${name} — 총계`, `${name}:start`, `${name}:stop`);
      const totalMs = Math.round(total * 10) / 10;
      if (logListeners.size > 0) {
        publish({ kind: 'stopwatch', time: Date.now(), name, totalMs, laps: [...rows] });
      }
      if (enabled('debug')) {
        console.log(`[stopwatch] ${name} 총 ${totalMs}ms`);
        if (rows.length > 0) console.table(rows.map((r) => ({ 구간: r.label, ms: r.ms })));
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
