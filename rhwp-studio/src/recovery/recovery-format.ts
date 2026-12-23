import { t as uiText, getLocale } from '../i18n/index.ts';
import type { AutosaveDraft } from './autosave-store.ts';

function baseNameWithoutKnownExtension(fileName: string): string {
  const trimmed = fileName.trim() || `${uiText('ui.document.defaultBaseName')}.hwp`;
  const dot = trimmed.lastIndexOf('.');
  if (dot <= 0) return trimmed;

  const ext = trimmed.slice(dot).toLowerCase();
  if (ext === '.hwp' || ext === '.hwpx' || ext === '.hml') {
    return trimmed.slice(0, dot);
  }
  return trimmed;
}

export function recoveryFileName(fileName: string): string {
  const base = baseNameWithoutKnownExtension(fileName);
  // autosave draft는 exportHwp() 결과이므로 모든 출처의 복구본은 HWP로 생성한다.
  return uiText('ui.recovery.defaultName', { base });
}

export function formatDraftSavedAt(timestamp: number): string {
  if (!Number.isFinite(timestamp) || timestamp <= 0) return uiText('ui.recovery.format.xd3400b105');
  return new Date(timestamp).toLocaleString(getLocale() === 'ko' ? 'ko-KR' : 'en-US');
}

export function formatDraftSize(byteLength: number): string {
  if (!Number.isFinite(byteLength) || byteLength < 0) return uiText('ui.recovery.format.xd5659e331');
  if (byteLength < 1024) return `${byteLength} B`;
  const kb = byteLength / 1024;
  if (kb < 1024) return `${kb.toFixed(1)} KB`;
  return `${(kb / 1024).toFixed(1)} MB`;
}

export function describeDraft(draft: AutosaveDraft): string {
  const format = draft.sourceFormat.toUpperCase();
  const suffix = ['hwpx', 'hml'].includes(draft.sourceFormat.toLowerCase()) ? uiText('ui.recovery.format.x156a109a6') : '';
  return `${draft.protection ? uiText('ui.recovery.format.x164177afb') : ''}${formatDraftSavedAt(draft.savedAt)} · ${formatDraftSize(draft.byteLength)} · ${format}${suffix}`;
}
