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
      description: 'HML 문서',
      accept: { 'application/xml': ['.hml'] },
    },
  },
  hwp: {
    extension: '.hwp',
    mimeType: 'application/x-hwp',
    pickerType: {
      description: 'HWP 문서',
      accept: { 'application/x-hwp': ['.hwp'] },
    },
  },
  hwpx: {
    extension: '.hwpx',
    mimeType: 'application/hwp+zip',
    pickerType: {
      description: 'HWPX 문서',
      accept: { 'application/hwp+zip': ['.hwpx'] },
    },
  },
};

/**
 * '다른 이름으로 저장' 대화상자에서 고를 수 있는 형식.
 * `docx`·`pdf`는 편집 문서와 연결하지 않는 변환 출력이다.
 */
export type SaveAsChoice = SaveFormat | 'docx' | 'pdf';

export interface ExportFormatDetails {
  extension: '.docx' | '.pdf';
  mimeType: string;
  pickerType: FilePickerType;
}

export const EXPORT_FORMAT_DETAILS: Record<'docx' | 'pdf', ExportFormatDetails> = {
  docx: {
    extension: '.docx',
    mimeType: 'application/vnd.openxmlformats-officedocument.wordprocessingml.document',
    pickerType: {
      description: 'Word 문서',
      accept: {
        'application/vnd.openxmlformats-officedocument.wordprocessingml.document': ['.docx'],
      },
    },
  },
  pdf: {
    extension: '.pdf',
    mimeType: 'application/pdf',
    pickerType: {
      description: 'PDF 문서',
      accept: { 'application/pdf': ['.pdf'] },
    },
  },
};

export function isSaveFormat(choice: SaveAsChoice): choice is SaveFormat {
  return choice === 'hwp' || choice === 'hwpx' || choice === 'hml';
}

export function extensionForChoice(choice: SaveAsChoice): string {
  return isSaveFormat(choice)
    ? SAVE_FORMAT_DETAILS[choice].extension
    : EXPORT_FORMAT_DETAILS[choice].extension;
}

/** 파일 이름의 알려진 문서 확장자를 고른 형식의 확장자로 바꾼다. */
export function fileNameForChoice(fileName: string, choice: SaveAsChoice): string {
  const extension = extensionForChoice(choice);
  const trimmed = fileName.trim() || `document${extension}`;
  const base = trimmed.replace(/\.(hwp|hwpx|hml|pdf|docx)$/i, '');
  return `${base}${extension}`;
}
