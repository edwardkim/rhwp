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
  exportBytes: () => Uint8Array | Promise<Uint8Array>;
  protectDraft?: (draft: AutosaveDraft) => Promise<AutosaveDraft>;
  /**
   * 참이면 복구용 자동 저장을 수행하지 않는다. 보호 문서에서 평문 복구본이 남는 것을
   * 막기 위한 fail-closed 조건이다 (#5992).
   */
  isRecoveryBlocked?: () => boolean;
  isDocumentBusy?: () => boolean;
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
  private readonly exportBytes: () => Uint8Array | Promise<Uint8Array>;
  private readonly protectDraft?: (draft: AutosaveDraft) => Promise<AutosaveDraft>;
  private readonly isRecoveryBlocked: () => boolean;
  private readonly isDocumentBusy: () => boolean;
  private readonly now: () => number;
  private readonly idFactory: () => string;
  private readonly store: AutosaveStoreLike;
  private readonly logger: Pick<Console, 'debug' | 'warn'>;
  private readonly onStatus?: (status: AutosaveStatus) => void;

  private current: CurrentDocument | null = null;
  private idleTimer: ReturnType<typeof setTimeout> | null = null;
  private idleReason: string | null = null;
  private recoveryTimer: ReturnType<typeof setTimeout> | null = null;
  private activityEndTimer: ReturnType<typeof setTimeout> | null = null;
  private lastActivityAt = 0;
  private readonly activePointers = new Set<number>();
  private composing = false;
  private lastSavedAt = 0;
  private saving = false;
  private pendingReason: string | null = null;
  /** discard 세대 — 진행 중이던 saveDraft가 discard 이후 완료되며 draft를 부활시키는 경합 감지용 */
  private discardGeneration = 0;
  private scheduleSettings: AutosaveScheduleSettings;

  constructor(options: AutosaveManagerOptions) {
    this.exportBytes = options.exportBytes;
    this.protectDraft = options.protectDraft;
    this.isRecoveryBlocked = options.isRecoveryBlocked ?? (() => false);
    this.isDocumentBusy = options.isDocumentBusy ?? (() => false);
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
        this.schedule(reasonText(change.reason, 'document-dirty'));
      } else {
        void this.discardCurrentDraft(reasonText(change?.reason, 'document-clean'));
      }
    });
    const offMutated = eventBus.on('document-mutated', (reason) => {
      this.schedule(reasonText(reason, 'document-mutated'));
    });
    const offChanged = eventBus.on('document-changed', (reason) => {
      this.schedule(reasonText(reason, 'document-changed'));
    });
    const offLayout = eventBus.on('document-layout-refreshed', () => this.noteActivity());
    const offRenderer = eventBus.on('renderer-selection-changed', () => this.noteActivity());
    const offActivity = eventBus.on('document-activity-completed', () => this.noteActivity());

    return () => {
      offDirty();
      offMutated();
      offChanged();
      offLayout();
      offRenderer();
      offActivity();
      this.dispose();
    };
  }

  /** 입력 중에는 편집 내용이 바뀌지 않아도 유휴 시간을 다시 센다. */
  trackActivity(target: EventTarget): () => void {
    const events = ['keydown', 'keyup', 'beforeinput', 'input', 'pointerdown',
      'pointermove', 'pointerup', 'pointercancel', 'lostpointercapture', 'wheel',
      'scroll', 'compositionstart', 'compositionupdate', 'compositionend'];
    const handle = (event: Event) => {
      if (event.type === 'pointerdown') this.activePointers.add((event as PointerEvent).pointerId);
      if (['pointerup', 'pointercancel', 'lostpointercapture'].includes(event.type)) {
        this.activePointers.delete((event as PointerEvent).pointerId);
      }
      if (event.type === 'compositionstart') this.composing = true;
      if (event.type === 'compositionend') this.composing = false;
      this.noteActivity();
    };
    const blur = () => {
      this.activePointers.clear();
      this.composing = false;
      this.noteActivity();
    };
    for (const event of events) target.addEventListener(event, handle, { capture: true, passive: true });
    if (typeof window !== 'undefined') window.addEventListener('blur', blur);
    return () => {
      for (const event of events) target.removeEventListener(event, handle, true);
      if (typeof window !== 'undefined') window.removeEventListener('blur', blur);
      this.activePointers.clear();
      this.composing = false;
      if (this.activityEndTimer !== null) clearTimeout(this.activityEndTimer);
      this.activityEndTimer = null;
    };
  }

  private noteActivity(): void {
    this.lastActivityAt = this.now();
    if (!this.current) return;
    if (this.idleReason !== null) this.armIdleTimer(this.idleReason);
    // 캡처 단계에서 받은 이벤트가 긴 동기 작업을 시작할 수 있다. 다음 태스크까지
    // 기다린 뒤 작업 종료 시점을 기록한다. 이미 만료된 idle timer도 이 경계를 기다린다.
    if (this.activityEndTimer !== null) clearTimeout(this.activityEndTimer);
    this.activityEndTimer = setTimeout(() => {
      this.activityEndTimer = null;
      this.lastActivityAt = this.now();
      if (this.idleReason !== null) this.armIdleTimer(this.idleReason);
    }, 0);
  }

  async beginDocument(meta: AutosaveDocumentMeta, options: { discardPreviousDraft?: boolean } = {}): Promise<string> {
    this.discardGeneration += 1;
    const previousDraftId = this.current?.draftId ?? null;
    this.cancelTimers();
    this.pendingReason = null;
    this.lastSavedAt = 0;
    this.lastActivityAt = this.now();
    this.current = {
      draftId: meta.draftId ?? this.idFactory(),
      fileName: meta.fileName,
      sourceFormat: meta.sourceFormat,
    };

    if (options.discardPreviousDraft && previousDraftId && previousDraftId !== this.current.draftId) {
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

  schedule(reason = 'document-mutated'): void {
    if (!this.current) return;
    const settings = this.scheduleSettings;
    if (!settings.recoveryEnabled && !settings.idleEnabled) return;

    this.lastActivityAt = this.now();

    if (settings.idleEnabled) {
      this.armIdleTimer(reason);
    }

    if (settings.recoveryEnabled && !this.recoveryTimer) {
      const elapsed = this.lastSavedAt > 0 ? this.now() - this.lastSavedAt : 0;
      const delay = Math.max(0, settings.recoveryIntervalMs - elapsed);
      this.recoveryTimer = setTimeout(() => {
        this.recoveryTimer = null;
        this.flushAutomatic('recovery-interval', false);
      }, delay);
    }
  }

  private armIdleTimer(reason: string, delay = this.scheduleSettings.idleDelayMs): void {
    this.cancelIdleTimer();
    this.idleReason = reason;
    this.idleTimer = setTimeout(() => {
      this.idleTimer = null;
      this.idleReason = null;
      this.flushAutomatic(reason, true);
    }, delay);
  }

  private flushAutomatic(reason: string, idle: boolean): void {
    const busy = this.activityEndTimer !== null || this.composing
      || this.activePointers.size > 0 || this.isDocumentBusy();
    if (busy) this.lastActivityAt = this.now();
    const quiet = !this.scheduleSettings.idleEnabled
      || this.now() - this.lastActivityAt >= this.scheduleSettings.idleDelayMs;
    if (busy || !quiet) {
      if (idle) this.armIdleTimer(reason, Math.max(1, this.scheduleSettings.idleDelayMs));
      else this.recoveryTimer = setTimeout(() => {
        this.recoveryTimer = null;
        this.flushAutomatic(reason, false);
      }, Math.max(1, this.scheduleSettings.idleDelayMs));
      return;
    }
    void this.flushNow(reason);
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
      const generationAtStart = this.discardGeneration;
      const bytes = await this.exportBytes();
      if (this.discardGeneration !== generationAtStart || this.current !== current || this.isRecoveryBlocked()) return;
      const savedAt = this.now();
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
        this.schedule(pending);
      }
    }
  }

  async discardCurrentDraft(reason = 'discard'): Promise<void> {
    this.discardGeneration += 1;
    this.cancelTimers();
    this.pendingReason = null;
    this.lastSavedAt = 0;
    const draftId = this.current?.draftId;
    if (!draftId) return;
    await this.deleteDraft(draftId, reason);
  }

  /** Detach the previous editor before another document owner takes over. */
  endDocument(): Promise<void> {
    const removal = this.discardCurrentDraft('document-replaced');
    this.current = null;
    return removal;
  }

  dispose(): void {
    this.cancelTimers();
    this.pendingReason = null;
    if (this.activityEndTimer !== null) clearTimeout(this.activityEndTimer);
    this.activityEndTimer = null;
  }

  private cancelIdleTimer(): void {
    this.idleReason = null;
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
