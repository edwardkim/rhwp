/**
 * 대화 조립 — 설정·키(AiContext), 문서(PluginHost), 엔진(runAgent)을 잇는다.
 *
 * 한 번에 한 질문만 처리한다. 문서가 바뀌면 진행 중인 질문을 끊고 대화를 새로 시작한다 —
 * 이전 문서의 내용이 새 문서의 대화에 섞이지 않게 하기 위해서다.
 */
import { log } from '../../core/log.ts';
import type { PluginHost } from '@/plugin/types';
import { StudioCommandError } from '../../core/command-error.ts';
import type { AiContext } from '../ai-context.ts';
import type { AiProviderId } from '../provider/models.ts';
import type { AiProvider, AiToolCall, AiToolResult } from '../provider/types.ts';
import { addUsage, AiProviderError } from '../provider/types.ts';
import { READ_TOOL_DEFS, executeReadTool, type ToolHost } from '../tools/read-tools.ts';
import { createBoundaryId, wrapDocumentContent } from '../tools/untrusted.ts';
import {
  COMMAND_TOOL_DEFS,
  isCommandTool,
  listAllowedCommands,
  prepareCommand,
  selectText,
  type CommandHost,
} from '../tools/command-tools.ts';
import {
  WRITE_TOOL_DEFS,
  WriteRefused,
  isWriteTool,
  prepareWrite,
  type WriteHost,
  type WriteProposal,
} from '../tools/write-tools.ts';
import { runAgent, type AgentCallbacks, type AgentRunResult } from './agent-loop.ts';
import { ChatSession } from './chat-session.ts';
import { AI_SYSTEM_PROMPT } from './system-prompt.ts';
import { captureLayout, EditLayoutReview, reviewPageImages, type CapturePage, type LayoutSnapshot } from './layout-review.ts';

export type ProviderFactory = (apiKey: string, provider: AiProviderId) => Promise<AiProvider>;

/** 읽기 → 쓰기 → 명령 통로 순서를 고정한다(요청 접두가 같아야 캐시가 유지된다). */
export const AI_TOOL_DEFS = [...READ_TOOL_DEFS, ...WRITE_TOOL_DEFS, ...COMMAND_TOOL_DEFS];

/** 대화를 새로 시작한 까닭 — 화면 안내 문구를 고른다. */
export type ChatResetReason = 'document' | 'provider';

export type ProposalOutcome = 'applied' | 'rejected' | 'stopped' | 'failed';

/** 화면이 제안을 보이고 사용자의 선택을 받는 자리. */
export interface ProposalPresenter {
  /**
   * 제안 카드를 띄운다. `autoApply` 면 묻지 않고 곧바로 승인으로 끝난다.
   * `decision` 은 승인이면 true. `signal` 이 끊기면 false 로 끝나야 한다.
   */
  present(proposal: WriteProposal, options: { autoApply: boolean; signal: AbortSignal }): {
    decision: Promise<boolean>;
    settle(outcome: ProposalOutcome, message?: string): void;
  };
}

/** 문서 해제·편집 모드 차단 — 플러그인 호스트가 `DOCUMENT_RELEASED` 로 던진다. */
function isDocumentReleased(error: unknown): boolean {
  return (error as { code?: unknown } | null)?.code === 'DOCUMENT_RELEASED';
}

/** 고른 제공자의 adapter 는 처음 질문할 때 불러온다. */
const defaultProviderFactory: ProviderFactory = async (apiKey, provider) => {
  const { createProvider } = await import('../provider/registry.ts');
  return createProvider(provider, apiKey);
};

export class ChatController {
  /**
   * 대화를 새로 시작할 때 이력을 비우지 않고 **새 인스턴스로 바꾼다**. 끊긴 질문이 뒤늦게
   * 덧붙이는 칸은 옛 이력으로 가므로 새 대화를 어지럽히지 않는다.
   */
  private current = new ChatSession();
  private readonly ctx: AiContext;
  private readonly host: PluginHost;
  private readonly providerFactory: ProviderFactory;
  private readonly capturePage?: CapturePage;
  private running: AbortController | null = null;
  private resetListeners = new Set<(reason: ChatResetReason) => void>();
  /**
   * 지금 이력을 만든 제공자. 이력의 assistant 칸은 제공자 원형이라 다른 제공자에 보낼 수 없다 —
   * 설정에서 제공자가 바뀌면 대화를 새로 시작한다.
   */
  private sessionProvider: AiProviderId | null = null;
  private presenter: ProposalPresenter | null = null;
  /** AI 가 스스로 새 문서를 만드는 중인가 — 그 교체로는 대화를 끊지 않는다. */
  private ownSwap = false;
  /** 사용자가 카드에서 「이번 응답 모두 적용」을 골랐는가. 질문 하나가 끝나면 풀린다. */
  private applyRestOfRun = false;

  constructor(
    ctx: AiContext,
    host: PluginHost,
    providerFactory: ProviderFactory = defaultProviderFactory,
    capturePage?: CapturePage,
  ) {
    this.ctx = ctx;
    this.host = host;
    this.providerFactory = providerFactory;
    this.capturePage = capturePage;
    host.onDocumentSwap(() => {
      if (!this.ownSwap) this.reset();
    });
    ctx.onChange(() => {
      if (this.sessionProvider !== null && this.sessionProvider !== ctx.settings.provider) this.reset('provider');
    });
  }

  /** 쓰기 제안을 보일 화면을 붙인다. 없으면 쓰기 도구는 거절된다. */
  setPresenter(presenter: ProposalPresenter | null): void {
    this.presenter = presenter;
  }

  get session(): ChatSession {
    return this.current;
  }

  get busy(): boolean {
    return this.running !== null;
  }

  /** 질문 하나를 끝까지 처리한다. 진행 중이면 거절한다. */
  async ask(text: string, callbacks: AgentCallbacks = {}): Promise<AgentRunResult> {
    if (this.running) throw new Error('이미 답변을 만드는 중입니다.');
    const settings = this.ctx.settings;
    const apiKey = this.ctx.keyStore.getKey(settings.provider);
    if (!apiKey) throw new AiProviderError({ reason: 'auth' });

    const abort = new AbortController();
    this.running = abort;
    this.sessionProvider = settings.provider;
    this.applyRestOfRun = false;
    try {
      const provider = await this.providerFactory(apiKey, settings.provider);
      const toolHost: ToolHost = this.host;
      const review = new EditLayoutReview();
      const result = await runAgent({
        provider,
        session: this.session,
        tools: AI_TOOL_DEFS,
        system: AI_SYSTEM_PROMPT,
        model: settings.model,
        effort: settings.effort,
        executeTool: (call, boundaryId, signal) => {
          if (isWriteTool(call.name)) return this.executeWrite(call, boundaryId, signal, review, (host) => prepareWrite(host, call));
          if (isCommandTool(call.name)) return this.executeCommandTool(call, boundaryId, signal, review);
          return executeReadTool(toolHost, call, boundaryId);
        },
        createBoundaryId: () => createBoundaryId(),
      }, text, abort.signal, callbacks);
      if (abort.signal.aborted) return result;
      const report = review.report();
      const pages = review.visualPages();
      if (pages && result.status === 'done' && this.ctx.hasConsent()) {
        const visual = await reviewPageImages(
          provider, settings, pages, this.capturePage, abort.signal,
          /\p{Script=Hangul}/u.test(text), callbacks.onLayoutReviewStart,
        );
        if (abort.signal.aborted) return result;
        report.visual = visual.visual;
        if (visual.usage) result.usage = addUsage(result.usage, visual.usage);
      }
      if (report.warnings.length || report.visual) result.layoutReview = report;
      return result;
    } finally {
      if (this.running === abort) this.running = null;
    }
  }

  /**
   * 쓰기 도구 하나 — 제안을 만들고, 사용자가 승인하면 트랜잭션 한 번으로 적용한다.
   * 결과 문구는 모델이 읽는다. 문서에서 온 글은 경계로 감싼다.
   */
  /** 명령 통로: 목록·선택은 바로 하고, 실행은 쓰기와 같은 승인 흐름을 탄다. */
  private executeCommandTool(call: AiToolCall, boundaryId: string, signal: AbortSignal, review: EditLayoutReview): AiToolResult | Promise<AiToolResult> {
    const commandHost: CommandHost = this.host;
    if (call.name === 'run_command') return this.executeWrite(call, boundaryId, signal, review, () => prepareCommand(commandHost, call));
    try {
      const value = call.name === 'list_commands' ? listAllowedCommands(commandHost) : selectText(commandHost, call);
      return { id: call.id, content: wrapDocumentContent(value, boundaryId), isError: false };
    } catch (error) {
      if (error instanceof WriteRefused) return { id: call.id, content: error.message, isError: true };
      if (isDocumentReleased(error)) return { id: call.id, content: 'No document is open.', isError: true };
      log.error('[AI] 명령 도구 실패', call.name, error);
      return { id: call.id, content: 'The command tool failed.', isError: true };
    }
  }

  private async executeWrite(
    call: AiToolCall,
    boundaryId: string,
    signal: AbortSignal,
    review: EditLayoutReview,
    prepare: (host: WriteHost) => WriteProposal,
  ): Promise<AiToolResult> {
    const fail = (content: string): AiToolResult => ({ id: call.id, content, isError: true });
    const writeHost: WriteHost = {
      read: (fn) => this.host.read(fn),
      transaction: (label, fn) => this.host.transaction(label, fn),
      createBlankDocument: async () => {
        this.ownSwap = true;
        try {
          return await this.host.createBlankDocument({ confirmUnsaved: true });
        } finally {
          this.ownSwap = false;
        }
      },
    };
    let proposal: WriteProposal;
    try {
      proposal = prepare(writeHost);
    } catch (error) {
      if (error instanceof WriteRefused) return fail(error.message);
      if (isDocumentReleased(error)) return fail('No document is open.');
      log.error('[AI] 변경 제안 실패', call.name, error);
      return fail('Failed to prepare the change.');
    }
    if (!this.presenter) return fail('Editing is not available here.');

    const card = this.presenter.present(proposal, {
      autoApply: this.ctx.settings.autoApply || this.applyRestOfRun,
      signal,
    });
    const approved = await card.decision;
    if (!approved) {
      if (signal.aborted) {
        card.settle('stopped');
        return { id: call.id, content: 'Not applied: the user stopped the response.', isError: false };
      }
      card.settle('rejected');
      return {
        id: call.id,
        content: 'The user rejected this change. Do not propose the same change again unless the user asks.',
        isError: false,
      };
    }
    const before = this.inspectLayout(proposal);
    try {
      await proposal.apply();
    } catch (error) {
      // 명령 경계는 롤백·화면 복구를 비동기로 확인한다. 보고가 끝나기 전에
      // 다음 도구를 실행하면 복구 중인 세션이 같은 실패로 후속 편집까지 거절한다.
      if (error instanceof StudioCommandError) await error.report;
      // 편집 엔진이 지원하지 않는 경우(예: 개체가 든 문단의 하이퍼링크)는 엔진 사유를 그대로 전한다 —
      // 모델이 다른 방법을 고르고, 사용자는 카드에서 이유를 본다. 엔진 사유에는 키가 없다.
      const cause = error instanceof StudioCommandError ? error.cause : error;
      const engineReason = cause instanceof Error ? cause.message : typeof cause === 'string' ? cause : '';
      const message = error instanceof WriteRefused ? error.message
        : isDocumentReleased(error) ? 'Editing is not allowed right now (the document may be closed or in a mode that blocks editing).'
          : engineReason ? `Failed to apply the change: ${engineReason.slice(0, 300)}` : 'Failed to apply the change.';
      if (!(error instanceof WriteRefused)) log.error('[AI] 변경 적용 실패', call.name, error);
      card.settle('failed', message);
      return fail(message);
    }
    card.settle('applied');
    const after = this.inspectLayout(proposal, before);
    const layoutWarnings = review.record(proposal, before, after);
    return {
      id: call.id,
      content: wrapDocumentContent({
        applied: true, location: proposal.location, newText: proposal.inserted,
        ...(proposal.note ? { note: proposal.note } : {}),
        ...(layoutWarnings.length ? { layoutWarnings } : {}),
      }, boundaryId),
      isError: false,
    };
  }

  private inspectLayout(proposal: WriteProposal, previous?: LayoutSnapshot): LayoutSnapshot | undefined {
    try {
      const caret = this.host.getCaret();
      return this.host.read((doc) => captureLayout(doc, proposal, caret, previous));
    } catch {
      return undefined;
    }
  }

  /** 이번 응답의 남은 변경은 묻지 않고 적용한다(카드의 「이번 응답 모두 적용」). */
  approveRestOfRun(): void {
    this.applyRestOfRun = true;
  }

  /** 진행 중인 질문을 끊는다. 이력은 엔진이 유효한 상태로 마무리한다. */
  stop(): void {
    this.running?.abort();
  }

  /** 대화를 새로 시작한다. 진행 중이면 먼저 끊는다. */
  reset(reason: ChatResetReason = 'document'): void {
    this.stop();
    this.current = new ChatSession();
    this.sessionProvider = null;
    for (const listener of [...this.resetListeners]) listener(reason);
  }

  onReset(listener: (reason: ChatResetReason) => void): () => void {
    this.resetListeners.add(listener);
    return () => { this.resetListeners.delete(listener); };
  }
}
