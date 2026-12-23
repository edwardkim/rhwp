import { t as uiText } from '../i18n/index.ts';
export type SaveFormat = 'hml' | 'hwp' | 'hwpx';

export interface FilePickerType {
  description: string;
  accept: Record<string, string[]>;
}

export interface SaveFormatDetails {
  extension: '.hml' | '.hwp' | '.hwpx';
  mimeType: 'application/xml' | 'application/x-hwp' | 'application/hwp+zip';
  pickerType: FilePickerType;
}

export const SAVE_FORMAT_DETAILS: Record<SaveFormat, SaveFormatDetails> = {
  hml: {
    extension: '.hml',
    mimeType: 'application/xml',
    pickerType: {
      get description() { return uiText('ui.save.format.x4e09759c7'); },
      accept: { 'application/xml': ['.hml'] },
    },
  },
  hwp: {
    extension: '.hwp',
    mimeType: 'application/x-hwp',
    pickerType: {
      get description() { return uiText('ui.save.format.x53408b7f9'); },
      accept: { 'application/x-hwp': ['.hwp'] },
    },
  },
  hwpx: {
    extension: '.hwpx',
    mimeType: 'application/hwp+zip',
    pickerType: {
      get description() { return uiText('ui.save.format.x479ead9f0'); },
      accept: { 'application/hwp+zip': ['.hwpx'] },
    },
  },
};
