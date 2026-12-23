import { t as uiText } from '../i18n/index.ts';
import {
  normalizeHmlSaveState,
  resolveHmlSaveCapability,
  type HmlSaveBlocker,
} from '../core/hml-save-capability.ts';

const MAX_BLOCKER_PATHS = 3;

interface HmlSaveMessageMetadata {
  hmlSavable?: unknown;
  saveBlockers: HmlSaveBlocker[];
}

export function buildHmlSaveFormatMessage(
  metadata: HmlSaveMessageMetadata | null,
  exporterAvailable: boolean,
): string {
  const capability = resolveHmlSaveCapability(metadata, exporterAvailable);
  if (capability.hmlEnabled) {
    return uiText('dialog.hmlSave.available');
  }

  const lines = [
    uiText('dialog.hmlSave.alternatives', { message: capability.diagnostic ?? uiText('ui.hml.save.format.message.xb1491b8b3') }),
  ];
  const blockers = normalizeHmlSaveState(metadata)?.saveBlockers ?? [];
  for (const blocker of blockers.slice(0, MAX_BLOCKER_PATHS)) {
    lines.push(`${blocker.xmlPath}: ${blocker.message}`);
  }
  if (blockers.length > MAX_BLOCKER_PATHS) {
    lines.push(uiText('ui.hml.save.format.message.xb1ccadde9', { p1: String(blockers.length - MAX_BLOCKER_PATHS) }));
  }
  return lines.join('\n');
}
