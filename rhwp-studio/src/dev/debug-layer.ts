/**
 * 디버깅 출력 레이어 (#11253).
 *
 * `?rhwp-dev=1`(또는 `?mode=dev`)로 열리는 개발자 전용 표면이다. main.ts가
 * 매개변수를 감지했을 때만 lazy import하므로, 매개변수가 없으면 이 chunk는
 * 로드되지 않는다. 프로덕션 빌드에도 포함해 현장 진단에 쓴다(window.rhwpLog와
 * 같은 취지). 사용자 UI가 아니므로 i18n 카탈로그를 거치지 않는다(C2 채널 계약).
 *
 * 표시: ① 진단(1초 폴링 — 렌더 backend·decisionKey·표면 LRU 통계)
 *       ② stopwatch 최근 측정 ③ 로그 테일(전역 레벨과 무관한 전체 스트림,
 *       레이어 자체 필터) ④ 전역 로그 레벨 전환 버튼.
 *
 * 레벨 버튼은 **세션 한정**이다(localStorage 고정 금지 — 고정하면 레이어 없는
 * 기본 로딩까지 영구 적용되는 함정). 영구 고정이 필요하면 콘솔에서
 * `rhwpLog.setLevel('debug', true)`를 명시 호출하고, 고정이 감지되면 헤더에
 * '고정 해제' 버튼이 나타난다.
 */

import { getLogLevel, onLogEntry, setLogLevel, type LogEntry, type LogLevel } from '../core/log.ts';
import type { CanvasView } from '../view/canvas-view';

const LOG_TAIL_MAX = 100;
const STOPWATCH_MAX = 5;
const POLL_MS = 1000;
const LEVELS: Exclude<LogLevel, 'silent'>[] = ['error', 'warn', 'info', 'debug'];
const LEVEL_COLOR: Record<string, string> = {
  error: '#ff7b72', warn: '#e3b341', info: '#9ecbff', debug: '#8b949e',
};

export interface DebugLayerDeps {
  getCanvasView: () => Pick<CanvasView, 'debugDiagnostics'> | null | undefined;
}

export interface DebugLayerHandle {
  dispose(): void;
}

function fmt(value: unknown): string {
  if (typeof value === 'string') return value;
  if (value instanceof Error) return `${value.name}: ${value.message}`;
  try { return JSON.stringify(value); } catch { return String(value); }
}

function el<K extends keyof HTMLElementTagNameMap>(
  tag: K, style: Partial<CSSStyleDeclaration>, text?: string,
): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  Object.assign(node.style, style);
  if (text !== undefined) node.textContent = text;
  return node;
}

export function installDebugLayer(deps: DebugLayerDeps): DebugLayerHandle {
  const logTail: LogEntry[] = [];
  const stopwatches: Extract<LogEntry, { kind: 'stopwatch' }>[] = [];
  let tailFilter: Exclude<LogLevel, 'silent'> = 'debug';
  let collapsed = false;

  const root = el('div', {
    position: 'fixed', right: '12px', bottom: '12px', width: '400px', maxHeight: '55vh',
    display: 'flex', flexDirection: 'column', overflow: 'hidden',
    background: 'rgba(16,18,22,0.93)', color: '#d4d8de', borderRadius: '8px',
    border: '1px solid #3a3f46', font: '11px/1.45 ui-monospace, monospace',
    zIndex: '20500', boxShadow: '0 4px 18px rgba(0,0,0,0.45)',
  });
  root.id = 'rhwp-debug-layer';

  // ── 헤더: 제목 · 레벨 버튼 · 접기 · 닫기 ──────────────────────────────
  const header = el('div', {
    display: 'flex', alignItems: 'center', gap: '6px', padding: '6px 8px',
    background: '#1b1f26', cursor: 'default', flexShrink: '0',
  });
  header.appendChild(el('span', { fontWeight: '700', color: '#79c0ff' }, 'rhwp dev'));
  const levelBox = el('span', { display: 'inline-flex', gap: '2px', marginLeft: '4px' });
  const levelButtons = new Map<string, HTMLButtonElement>();
  for (const level of LEVELS) {
    const button = el('button', {
      font: 'inherit', padding: '1px 5px', borderRadius: '4px', cursor: 'pointer',
      border: '1px solid #3a3f46', background: 'transparent', color: '#9da5b0',
    }, level);
    button.addEventListener('click', () => { setLogLevel(level); refreshLevelButtons(); });
    levelButtons.set(level, button);
    levelBox.appendChild(button);
  }
  header.appendChild(levelBox);
  const unpinButton = el('button', {
    font: 'inherit', padding: '1px 5px', borderRadius: '4px', cursor: 'pointer',
    border: '1px solid #7a5230', background: 'transparent', color: '#e3b341',
  }, '고정 해제');
  unpinButton.title = 'localStorage의 레벨 고정(rhwp:log-level)을 지운다 — 다음 로딩부터 기본값';
  unpinButton.addEventListener('click', () => {
    try { localStorage.removeItem('rhwp:log-level'); } catch { /* 무시 */ }
    refreshLevelButtons();
  });
  header.appendChild(unpinButton);
  const spacer = el('span', { flex: '1' });
  header.appendChild(spacer);
  const collapseButton = el('button', {
    font: 'inherit', border: 'none', background: 'transparent', color: '#9da5b0', cursor: 'pointer',
  }, '접기');
  const closeButton = el('button', {
    font: 'inherit', border: 'none', background: 'transparent', color: '#9da5b0', cursor: 'pointer',
  }, '닫기');
  header.appendChild(collapseButton);
  header.appendChild(closeButton);
  root.appendChild(header);

  function refreshLevelButtons(): void {
    const current = getLogLevel();
    for (const [level, button] of levelButtons) {
      const active = level === current;
      button.style.background = active ? '#2d4f7c' : 'transparent';
      button.style.color = active ? '#e6edf3' : '#9da5b0';
    }
    let pinned: string | null = null;
    try { pinned = localStorage.getItem('rhwp:log-level'); } catch { /* 무시 */ }
    unpinButton.style.display = pinned ? '' : 'none';
    unpinButton.textContent = `고정 해제(${pinned ?? ''})`;
  }

  // ── 본문: 진단 · stopwatch · 로그 테일 ────────────────────────────────
  const body = el('div', { overflow: 'auto', padding: '6px 8px', display: 'flex', flexDirection: 'column', gap: '6px' });
  const diagSection = el('div', { whiteSpace: 'pre-wrap' });
  const swSection = el('div', { whiteSpace: 'pre-wrap', borderTop: '1px solid #2a2f36', paddingTop: '4px' });
  const tailHeader = el('div', { borderTop: '1px solid #2a2f36', paddingTop: '4px', color: '#79c0ff' });
  const tailFilterBox = el('span', { marginLeft: '6px', display: 'inline-flex', gap: '2px' });
  tailHeader.textContent = '로그';
  for (const level of LEVELS) {
    const button = el('button', {
      font: 'inherit', padding: '0 4px', borderRadius: '3px', cursor: 'pointer',
      border: '1px solid #3a3f46', background: 'transparent', color: '#9da5b0',
    }, `${level}↑`);
    button.addEventListener('click', () => { tailFilter = level; renderTail(); renderTailFilter(); });
    button.dataset.level = level;
    tailFilterBox.appendChild(button);
  }
  tailHeader.appendChild(tailFilterBox);
  const tailSection = el('div', { whiteSpace: 'pre-wrap', overflowWrap: 'anywhere' });
  body.appendChild(diagSection);
  body.appendChild(swSection);
  body.appendChild(tailHeader);
  body.appendChild(tailSection);
  root.appendChild(body);

  function renderTailFilter(): void {
    for (const button of tailFilterBox.children) {
      const active = (button as HTMLElement).dataset.level === tailFilter;
      (button as HTMLElement).style.background = active ? '#2d4f7c' : 'transparent';
    }
  }

  const ORDER: Record<string, number> = { error: 1, warn: 2, info: 3, debug: 4 };

  function renderTail(): void {
    tailSection.textContent = '';
    for (const entry of logTail) {
      if (entry.kind !== 'log' || ORDER[entry.level] > ORDER[tailFilter]) continue;
      const line = el('div', { color: LEVEL_COLOR[entry.level] ?? '#d4d8de' });
      const clock = new Date(entry.time).toLocaleTimeString('ko-KR', { hour12: false });
      line.textContent = `${clock} ${entry.level.padEnd(5)} ${entry.args.map(fmt).join(' ')}`;
      tailSection.appendChild(line);
    }
    tailSection.scrollTop = tailSection.scrollHeight;
  }

  function renderStopwatches(): void {
    if (stopwatches.length === 0) { swSection.textContent = 'stopwatch — 측정 없음'; return; }
    const lines = ['stopwatch(최근)'];
    for (const sw of stopwatches) {
      const laps = sw.laps.map((lap) => `${lap.label} ${lap.ms}ms`).join(' · ');
      lines.push(`  ${sw.name} 총 ${sw.totalMs}ms${laps ? ` — ${laps}` : ''}`);
    }
    swSection.textContent = lines.join('\n');
  }

  function renderDiagnostics(): void {
    const view = deps.getCanvasView();
    if (!view) { diagSection.textContent = '진단 — canvasView 준비 전'; return; }
    try {
      const diag = view.debugDiagnostics();
      const lru = diag.surfaceLru;
      const mp = (pixels: number): string => `${(pixels / 1_000_000).toFixed(1)}MP`;
      diagSection.textContent = [
        `backend ${diag.renderBackend} · ${diag.pageCount}쪽`,
        `decision ${diag.rendererDecisionKey ?? '(없음)'}`,
        `표면 LRU ${lru.entryCount}개 ${mp(lru.totalAccountedPixels)}/${mp(lru.pixelBudget)}`
          + ` · 적중 ${lru.hits} 미스 ${lru.misses} 축출 ${lru.evictions}`
          + ` 거부 ${lru.rejected} 무효화 ${lru.invalidations}`,
      ].join('\n');
    } catch (error) {
      diagSection.textContent = `진단 실패: ${fmt(error)}`;
    }
  }

  const unsubscribe = onLogEntry((entry) => {
    if (entry.kind === 'stopwatch') {
      stopwatches.unshift(entry);
      if (stopwatches.length > STOPWATCH_MAX) stopwatches.pop();
      renderStopwatches();
      return;
    }
    logTail.push(entry);
    if (logTail.length > LOG_TAIL_MAX) logTail.shift();
    renderTail();
  });

  const pollTimer = setInterval(() => { renderDiagnostics(); refreshLevelButtons(); }, POLL_MS);

  collapseButton.addEventListener('click', () => {
    collapsed = !collapsed;
    body.style.display = collapsed ? 'none' : 'flex';
    collapseButton.textContent = collapsed ? '펴기' : '접기';
  });

  function dispose(): void {
    clearInterval(pollTimer);
    unsubscribe();
    root.remove();
  }
  closeButton.addEventListener('click', dispose);

  refreshLevelButtons();
  renderTailFilter();
  renderDiagnostics();
  renderStopwatches();
  renderTail();
  document.body.appendChild(root);
  return { dispose };
}
