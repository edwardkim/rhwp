import { log } from '../core/log.ts';
import type { EventBus } from '@/core/event-bus';
import type { CommandRegistry } from './registry';
import type { CommandResult, CommandServices, EditorContext } from './types';

const FORM_MODE_BLOCKED_IDS = new Set([
  'edit:cut',
  'edit:paste',
  'edit:delete',
  'field:edit',
  'field:remove',
  // [#2361 리뷰] 편집 용지의 파일 메뉴/F7 변형. page:setup 은 'page:' prefix 로 차단되는데
  // 이 변형만 열려 있었다 — 양식 모드에선 snapshot 이 드롭되므로(입력-핸들러 게이트) 다이얼로그가
  // 열리면 확인이 무언 폐기된다. 두 진입점을 동일하게 차단해 정합.
  'file:page-setup',
]);

const FORM_MODE_BLOCKED_PREFIXES = [
  'format:',
  'insert:',
  'table:',
  'page:',
];

function isBlockedInFormMode(commandId: string, ctx: EditorContext): boolean {
  if (!ctx.isFormMode) return false;
  if (FORM_MODE_BLOCKED_IDS.has(commandId)) return true;
  return FORM_MODE_BLOCKED_PREFIXES.some(prefix => commandId.startsWith(prefix));
}

/** 통합 커맨드 디스패처: 메뉴/툴바/키보드 모든 입력의 단일 실행 경로 */
export class CommandDispatcher {
  constructor(
    private registry: CommandRegistry,
    private services: CommandServices,
    private eventBus: EventBus,
  ) {}

  /**
   * 커맨드 실행.
   * @returns true: 실행됨, false: 미등록 또는 비활성
   */
  dispatch(commandId: string, params?: Record<string, unknown>): boolean {
    return this.dispatchWithResult(commandId, params).ok;
  }

  /**
   * 커맨드 실행 — 실패 사유까지 돌려준다.
   *
   * `dispatch()` 와 **같은 경로**다. 두 벌로 갈라 두면 한쪽 게이트만 고치는 드리프트가 생기므로
   * `dispatch()` 는 이 메서드의 결과에서 `ok` 만 꺼낸다. 로그·이벤트 발행도 여기 한 곳이다.
   */
  dispatchWithResult(commandId: string, params?: Record<string, unknown>): CommandResult {
    const def = this.registry.get(commandId);
    if (!def) {
      log.warn(`[CommandDispatcher] 미등록 커맨드: ${commandId}`);
      return { ok: false, reason: 'unregistered' };
    }

    const ctx = this.services.getContext();
    if (isBlockedInFormMode(commandId, ctx)) {
      return { ok: false, reason: 'blocked-in-form-mode' };
    }
    if (def.canExecute && !def.canExecute(ctx)) {
      // canExecute 실패 — 비활성 상태
      return { ok: false, reason: 'disabled' };
    }

    try {
      def.execute(this.services, params);
      // 커맨드 실행 후 UI 상태 갱신 알림
      this.eventBus.emit('command-state-changed');
      return { ok: true };
    } catch (err) {
      log.error(`[CommandDispatcher] 커맨드 실행 실패: ${commandId}`, err);
      return { ok: false, reason: 'threw', message: err instanceof Error ? err.message : String(err) };
    }
  }

  /**
   * 커맨드가 현재 활성(실행 가능)인지 확인.
   * 메뉴/툴바의 enabled/disabled 상태 갱신에 사용.
   */
  isEnabled(commandId: string): boolean {
    const def = this.registry.get(commandId);
    if (!def) return false;
    const ctx = this.services.getContext();
    if (isBlockedInFormMode(commandId, ctx)) return false;
    if (!def.canExecute) return true;
    return def.canExecute(ctx);
  }
}
