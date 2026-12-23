import type { CommandDef } from '../types';
import { OptionsDialog } from '../../ui/options-dialog';

import { t } from '../../i18n/index.ts';
export const toolCommands: CommandDef[] = [
  {
    id: 'tool:options',
    opensDialog: true,
    get label() { return t('command.tool.options.label'); },
    execute(services) {
      const dlg = new OptionsDialog(services.eventBus, () => {
        if (!services.wasm.pageCount) return [];
        return services.wasm.getDocumentFontCandidates();
      });
      dlg.show();
    },
  },
  {
    id: 'tool:display-language',
    opensDialog: true,
    get label() { return t('dialog.options.displayLanguage'); },
    execute(services) {
      new OptionsDialog(services.eventBus, () => services.wasm.pageCount ? services.wasm.getDocumentFontCandidates() : [], 'general').show();
    },
  },
];
