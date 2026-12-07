import type { DirtyStateChange } from '@/core/document-dirty-state';
import type { EventBus } from '@/core/event-bus';
import {
  createAutosaveDraftId,
  deleteAutosaveDraft,
  saveAutosaveDraft,
  type AutosaveDraft,
} from './autosave-store.ts';

export interface AutosaveDocumentMeta {
  fileName: string;
  sourceFormat: string;
  draftId?: string;
}

export interface AutosaveStoreLike {
  saveDraft(draft: AutosaveDraft): Promise<void>;
  deleteDraft(id: string): Promise<void>;
}

export interface AutosaveScheduleSettings {
  recoveryEnabled: boolean;
  recoveryIntervalMs: number;
  idleEnabled: boolean;
  idleDelayMs: number;
}

export type AutosaveStatus =
  | { state: 'saving'; reason: string }
  | { state: 'saved'; reason: string; byteLength: number; encrypted?: boolean }
  | { state: 'blocked'; reason: string }
  | { state: 'error'; reason: string; error: unknown };

export interface AutosaveManagerOptions {
  exportBytes: () => Uint8Array;
  protectDraft?: (draft: AutosaveDraft) => Promise<AutosaveDraft>;
  /**
   * 참이면 복구용 자동 저장을 수행하지 않는다. 보호 문서에서 평문 복구본이 남는 것을
   * 막기 위한 fail-closed 조건이다 (#5992).
   */
  isRecoveryBlocked?: () => boolean;
  debounceMs?: number;
  minSaveIntervalMs?: number;
  schedule?: Partial<AutosaveScheduleSettings>;
  now?: () => number;
  idFactory?: () => string;
  store?: AutosaveStoreLike;
  logger?: Pick<Console, 'debug' | 'warn'>;
  onStatus?: (status: AutosaveStatus) => void;
}

interface CurrentDocument {
  draftId: string;
  fileName: string;
  sourceFormat: string;
}

const DEFAULT_IDLE_DELAY_MS = 10_000;
const DEFAULT_RECOVERY_INTERVAL_MS = 10 * 60_000;

function reasonText(reason: unknown, fallback: string): string {
  return typeof reason === 'string' && reason.length > 0 ? reason : fallback;
}

export class AutosaveManager {
  private readonly exportBytes: () => Uint8Array;
  private readonly protectDraft?: (draft: AutosaveDraft) => Promise<AutosaveDraft>;
  private readonly isRecoveryBlocked: () => boolean;
  private readonly now: () => number;
  private readonly idFactory: () => string;
  private readonly store: AutosaveStoreLike;
  private readonly logger: Pick<Console, 'debug' | 'warn'>;
  private readonly onStatus?: (status: AutosaveStatus) => void;

  private current: CurrentDocument | null = null;
  private idleTimer: ReturnType<typeof setTimeout> | null = null;
  private recoveryTimer: ReturnType<typeof setTimeout> | null = null;
  private lastSavedAt = 0;
  private saving = false;
  /** 마지막 flushNow 가 복구본을 실제로 기록했는가 (preserveCurrentDraft 판정용). */
  private lastFlushOk = false;
  /**
   * 다른 문서로 바꾸기 직전에 보존한 복구본 id. 문서 전환이 실제로 일어나
   * (`beginDocument`) 새 문서로 넘어갈 때까지는 현재 문서의 자동저장을 계속하고,
   * 전환이 일어나면 이 복구본은 지우지 않고 남긴다.
   */
  private preservedDraftId: string | null = null;
  /** 현재 문서의 편집 세대. 변경 이벤트마다 1씩 늘어난다. */
  private revision = 0;
  /** 마지막으로 복구본 기록에 성공한 편집 세대. 복구본이 없으면 -1. */
  private savedRevision = -1;
  private pendingReason: string | null = null;
  /** discard 세대 — 진행 중이던 saveDraft가 discard 이후 완료되며 draft를 부활시키는 경합 감지용 */
  private discardGeneration = 0;
  private scheduleSettings: AutosaveScheduleSettings;

  constructor(options: AutosaveManagerOptions) {
    this.exportBytes = options.exportBytes;
    this.protectDraft = options.protectDraft;
    this.isRecoveryBlocked = options.isRecoveryBlocked ?? (() => false);
    this.scheduleSettings = normalizeSchedule({
      recoveryEnabled: true,
      recoveryIntervalMs: options.minSaveIntervalMs ?? DEFAULT_RECOVERY_INTERVAL_MS,
      idleEnabled: true,
      idleDelayMs: options.debounceMs ?? DEFAULT_IDLE_DELAY_MS,
      ...(options.schedule ?? {}),
    });
    this.now = options.now ?? (() => Date.now());
    this.idFactory = options.idFactory ?? createAutosaveDraftId;
    this.store = options.store ?? {
      saveDraft: saveAutosaveDraft,
      deleteDraft: deleteAutosaveDraft,
    };
    this.logger = options.logger ?? console;
    this.onStatus = options.onStatus;
  }

  connect(eventBus: EventBus): () => void {
    const offDirty = eventBus.on('document-dirty-changed', (payload) => {
      const change = payload as Partial<DirtyStateChange> | undefined;
      if (change?.dirty) {
        this.noteChange(reasonText(change.reason, 'document-dirty'));
      } else {
        void this.discardCurrentDraft(reasonText(change?.reason, 'document-clean'));
      }
    });
    const offMutated = eventBus.on('document-mutated', (reason) => {
      this.noteChange(reasonText(reason, 'document-mutated'));
    });
    const offChanged = eventBus.on('document-changed', (reason) => {
      this.noteChange(reasonText(reason, 'document-changed'));
    });

    return () => {
      offDirty();
      offMutated();
      offChanged();
      this.dispose();
    };
  }

  async beginDocument(meta: AutosaveDocumentMeta, options: { discardPreviousDraft?: boolean } = {}): Promise<string> {
    this.discardGeneration += 1;
    const previousDraftId = this.current?.draftId ?? null;
    this.cancelTimers();
    this.pendingReason = null;
    this.lastSavedAt = 0;
    this.revision = 0;
    this.savedRevision = -1;
    this.current = {
      draftId: meta.draftId ?? this.idFactory(),
      fileName: meta.fileName,
      sourceFormat: meta.sourceFormat,
    };

    const preserved = previousDraftId !== null && previousDraftId === this.preservedDraftId;
    this.preservedDraftId = null;
    if (options.discardPreviousDraft && previousDraftId && previousDraftId !== this.current.draftId && !preserved) {
      await this.deleteDraft(previousDraftId, 'document-replaced');
    }
    return this.current.draftId;
  }

  getCurrentDraftId(): string | null {
    return this.current?.draftId ?? null;
  }

  updateSchedule(settings: Partial<AutosaveScheduleSettings>): void {
    const hadScheduledSave = Boolean(this.idleTimer || this.recoveryTimer || this.pendingReason);
    this.scheduleSettings = normalizeSchedule({
      ...this.scheduleSettings,
      ...settings,
    });
    if (!this.current) return;
    this.cancelTimers();
    if (hadScheduledSave && (this.scheduleSettings.recoveryEnabled || this.scheduleSettings.idleEnabled)) {
      this.schedule('autosave-settings-changed');
    }
  }

  /**
   * 문서 변경을 기록하고 복구본 저장을 예약한다. 다른 문서로 바꾸려고 복구본을
   * 보존한 뒤에도 편집이 들어오면, 전환 전에 반영되도록 곧바로 다시 기록한다.
   */
  private noteChange(reason: string): void {
    if (!this.current) return;
    this.revision += 1;
    if (this.isPreservedCurrent()) {
      void this.flushNow(reason);
      return;
    }
    this.schedule(reason);
  }

  schedule(reason = 'document-mutated'): void {
    if (!this.current) return;
    const settings = this.scheduleSettings;
    if (!settings.recoveryEnabled && !settings.idleEnabled) return;

    if (settings.idleEnabled) {
      this.cancelIdleTimer();
      this.idleTimer = setTimeout(() => {
        this.idleTimer = null;
        void this.flushNow(reason);
      }, settings.idleDelayMs);
    }

    if (settings.recoveryEnabled && !this.recoveryTimer) {
      const elapsed = this.lastSavedAt > 0 ? this.now() - this.lastSavedAt : 0;
      const delay = Math.max(0, settings.recoveryIntervalMs - elapsed);
      this.recoveryTimer = setTimeout(() => {
        this.recoveryTimer = null;
        void this.flushNow('recovery-interval');
      }, delay);
    }
  }

  async flushNow(reason = 'manual'): Promise<void> {
    const current = this.current;
    if (!current) return;

    if (this.isRecoveryBlocked()) {
      // 보호 문서의 평문 복구본을 만들지 않는다. 보호 상태로 바뀌기 전에 남은 draft가
      // 있으면 함께 폐기해 복구 후보에서 제외한다 (#5992).
      await this.discardCurrentDraft('recovery-blocked');
      this.onStatus?.({ state: 'blocked', reason });
      return;
    }

    if (this.saving) {
      this.pendingReason = reason;
      return;
    }

    this.saving = true;
    this.cancelTimers();
    this.onStatus?.({ state: 'saving', reason });
    try {
      const revisionAtExport = this.revision;
      const bytes = this.exportBytes();
      const savedAt = this.now();
      const generationAtStart = this.discardGeneration;
      let draft: AutosaveDraft = {
        id: current.draftId,
        fileName: current.fileName,
        sourceFormat: current.sourceFormat,
        savedAt,
        byteLength: bytes.byteLength,
        data: new Uint8Array(bytes),
        dirtyReason: reason,
      };
      if (this.protectDraft) draft = await this.protectDraft(draft);
      if (this.discardGeneration !== generationAtStart || this.current !== current) return;
      await this.store.saveDraft(draft);
      if (this.discardGeneration !== generationAtStart) {
        // 저장 진행 중 discard가 끼어듦 — 방금 저장으로 부활한 draft를 재삭제한다
        await this.deleteDraft(current.draftId, 'discarded-during-save');
        return;
      }
      this.lastSavedAt = savedAt;
      this.lastFlushOk = true;
      if (this.current === current) this.savedRevision = Math.max(this.savedRevision, revisionAtExport);
      this.logger.debug?.(`[autosave] draft saved: ${current.fileName} (${bytes.byteLength} bytes)`);
      this.onStatus?.({ state: 'saved', reason, byteLength: draft.data.byteLength, encrypted: Boolean(draft.protection) });
    } catch (error) {
      this.logger.warn('[autosave] draft save failed:', error);
      this.onStatus?.({ state: 'error', reason, error });
    } finally {
      this.saving = false;
      const pending = this.pendingReason;
      this.pendingReason = null;
      if (pending && this.current) {
        // 보존한 복구본은 전환 전에 마지막 편집을 담아야 하므로 기다리지 않고 다시 기록한다.
        if (this.isPreservedCurrent()) void this.flushNow(pending);
        else this.schedule(pending);
      }
    }
  }

  /**
   * 현재 문서의 변경분을 복구본으로 남긴다.
   *
   * 저장 확인 창 없이 다른 문서로 바꿀 때 쓴다. 남긴 복구본은 다음
   * `beginDocument({ discardPreviousDraft: true })`에서도 지워지지 않으며,
   * 문서 열기가 실패해 전환이 일어나지 않으면 현재 문서의 자동저장은 그대로 이어진다.
   * [파일 → 복구본 열기]로 다시 열 수 있다.
   *
   * 복구본 기록이 끝났을 때 그 기록이 **마지막 편집까지** 담았는지 편집 세대로 확인한다.
   * 기록하는 동안 편집이 더 들어오면 다시 기록하고, 정해진 횟수 안에 따라잡지 못하거나
   * 보호 문서처럼 평문 복구본을 만들 수 없거나 기록에 실패하면 false를 돌려준다.
   * false이면 호출자는 사용자에게 저장 확인을 받아야 한다.
   */
  async preserveCurrentDraft(reason = 'document-replaced-unsaved'): Promise<boolean> {
    const current = this.current;
    if (!current) return true;
    if (this.isRecoveryBlocked()) return false;

    const maxAttempts = 5;
    for (let attempt = 0; attempt < maxAttempts; attempt += 1) {
      if (!await this.waitForIdleSave()) return false;
      if (this.current !== current) return false;
      const target = this.revision;
      if (attempt > 0 && this.savedRevision >= target) break;
      this.lastFlushOk = false;
      await this.flushNow(reason);
      if (!this.lastFlushOk || this.current !== current) return false;
      if (this.savedRevision >= this.revision) break;
    }
    if (this.savedRevision < this.revision) return false;
    this.preservedDraftId = current.draftId;
    return true;
  }

  private isPreservedCurrent(): boolean {
    return this.current !== null && this.preservedDraftId === this.current.draftId;
  }

  /** 진행 중인 복구본 기록이 끝나기를 기다린다. 너무 오래 걸리면 false. */
  private async waitForIdleSave(): Promise<boolean> {
    for (let i = 0; this.saving && i < 100; i += 1) {
      await new Promise((resolve) => setTimeout(resolve, 20));
    }
    return !this.saving;
  }

  async discardCurrentDraft(reason = 'discard'): Promise<void> {
    this.discardGeneration += 1;
    this.cancelTimers();
    this.pendingReason = null;
    this.lastSavedAt = 0;
    this.savedRevision = -1;
    const draftId = this.current?.draftId;
    if (!draftId) return;
    if (draftId === this.preservedDraftId) this.preservedDraftId = null;
    await this.deleteDraft(draftId, reason);
  }

  dispose(): void {
    this.cancelTimers();
    this.pendingReason = null;
  }

  private cancelIdleTimer(): void {
    if (!this.idleTimer) return;
    clearTimeout(this.idleTimer);
    this.idleTimer = null;
  }

  private cancelRecoveryTimer(): void {
    if (!this.recoveryTimer) return;
    clearTimeout(this.recoveryTimer);
    this.recoveryTimer = null;
  }

  private cancelTimers(): void {
    this.cancelIdleTimer();
    this.cancelRecoveryTimer();
  }

  private async deleteDraft(id: string, reason: string): Promise<void> {
    try {
      await this.store.deleteDraft(id);
      this.logger.debug?.(`[autosave] draft deleted: ${id} (${reason})`);
    } catch (error) {
      this.logger.warn('[autosave] draft delete failed:', error);
    }
  }
}

function normalizeSchedule(settings: AutosaveScheduleSettings): AutosaveScheduleSettings {
  return {
    recoveryEnabled: settings.recoveryEnabled,
    recoveryIntervalMs: normalizeMs(settings.recoveryIntervalMs, DEFAULT_RECOVERY_INTERVAL_MS, 0),
    idleEnabled: settings.idleEnabled,
    idleDelayMs: normalizeMs(settings.idleDelayMs, DEFAULT_IDLE_DELAY_MS, 0),
  };
}

function normalizeMs(value: unknown, fallback: number, min: number): number {
  const number = typeof value === 'number' ? value : Number(value);
  if (!Number.isFinite(number)) return fallback;
  return Math.max(min, Math.round(number));
}
