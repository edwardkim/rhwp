import type { CommandServices } from './types';
import { t } from '../i18n/index.ts';

// 조회 실패 시 모달을 열지 않으므로 닫기 이벤트가 편집기에 포커스를 돌려주지 않는다.
// InputHandler.focus()는 다른 모달이 남아 있으면 편집기에 포커스를 주지 않는다.
export function restorePageSetupFocus(services?: CommandServices): void {
  const editor = services?.getInputHandler();
  if (editor?.isActive()) editor.focus();
}

/** Both the File menu and F7 must use the live editor position, including table cells. */
export function pageSetupSectionIndex(services: CommandServices): number | null {
  const sectionIndex = services.getInputHandler()?.getPosition().sectionIndex;
  if (sectionIndex === undefined || !Number.isInteger(sectionIndex) || sectionIndex < 0) {
    alert(t('dialog.pageSetup.openPageSetup.message'));
    restorePageSetupFocus(services);
    return null;
  }
  return sectionIndex;
}
