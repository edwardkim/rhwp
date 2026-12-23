import { t as uiText } from '../i18n/index.ts';
import type { HmlOpenMetadata } from '../core/wasm-bridge.ts';

const MAX_WARNING_PATHS = 3;

export function buildHmlImportWarningMessage(metadata: HmlOpenMetadata): string {
  const version = metadata.hwpmlVersion ? ` ${metadata.hwpmlVersion}` : '';
  const savable = metadata.hmlSavable === true;
  const lines = [
    savable
      ? uiText('ui.hml.import.warning.message.x4fa96b2af', { p1: String(version) })
      : uiText('ui.hml.import.warning.message.xf79f2e90c', { p1: String(version) }),
  ];
  if (metadata.warnings.length === 0) return lines.join('\n');

  lines.push(uiText('ui.hml.import.warning.message.xcaae45894', { p1: String(metadata.warnings.length) }));
  for (const warning of metadata.warnings.slice(0, MAX_WARNING_PATHS)) {
    lines.push(`${warning.xmlPath}: ${warning.message}`);
  }
  if (metadata.warnings.length > MAX_WARNING_PATHS) {
    lines.push(uiText('ui.hml.import.warning.message.xb1ccadde9', { p1: String(metadata.warnings.length - MAX_WARNING_PATHS) }));
  }
  return lines.join('\n');
}
