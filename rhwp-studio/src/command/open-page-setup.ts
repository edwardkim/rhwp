import type { CommandServices } from './types';
import { t } from '../i18n/index.ts';

/** Both the File menu and F7 must use the live editor position, including table cells. */
export function pageSetupSectionIndex(services: CommandServices): number | null {
  const sectionIndex = services.getInputHandler()?.getPosition().sectionIndex;
  if (sectionIndex === undefined || !Number.isInteger(sectionIndex) || sectionIndex < 0) {
    alert(t('dialog.pageSetup.openPageSetup.message'));
    return null;
  }
  return sectionIndex;
}
