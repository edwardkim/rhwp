import {
  SAVE_FORMAT_DETAILS,
  type FilePickerType,
  type SaveFormat,
} from './save-format.ts';

export interface FileSystemWritableFileStreamLike {
  write(data: Blob): Promise<void>;
  close(): Promise<void>;
}

/** File System Access 권한 상태 (queryPermission/requestPermission 반환). */
export type FileSystemPermissionState = 'granted' | 'denied' | 'prompt';

export interface FileSystemFileHandleLike {
  kind?: 'file';
  name: string;
  getFile(): Promise<File>;
  createWritable(): Promise<FileSystemWritableFileStreamLike>;
  isSameEntry?(other: FileSystemFileHandleLike): Promise<boolean>;
  queryPermission?(descriptor?: { mode?: 'read' | 'readwrite' }): Promise<FileSystemPermissionState>;
  requestPermission?(descriptor?: { mode?: 'read' | 'readwrite' }): Promise<FileSystemPermissionState>;
}

export interface FileSystemWindowLike {
  showOpenFilePicker?: (options?: {
    excludeAcceptAllOption?: boolean;
    multiple?: boolean;
    types?: FilePickerType[];
  }) => Promise<FileSystemFileHandleLike[]>;
  showSaveFilePicker?: (options?: {
    excludeAcceptAllOption?: boolean;
    suggestedName?: string;
    types?: FilePickerType[];
  }) => Promise<FileSystemFileHandleLike>;
}

export interface FileHandleReadResult {
  name: string;
  bytes: Uint8Array;
}

export interface SaveDocumentOptions {
  blob: Blob;
  suggestedName: string;
  currentHandle: FileSystemFileHandleLike | null;
  windowLike: FileSystemWindowLike;
  /** [Task #833] true 시 currentHandle 무시 + 항상 showSaveFilePicker 호출 (다른 이름으로 저장). */
  forceSaveAs: boolean;
  /** 저장 picker와 확장자 검증을 결정하는 단일 출력 포맷. */
  saveFormat: SaveFormat;
}

export interface SaveDocumentResult {
  method: 'current-handle' | 'save-picker' | 'fallback';
  handle: FileSystemFileHandleLike | null;
  fileName: string;
}

export const HWP_DOCUMENT_ACCEPT: Record<string, string[]> = {
  'application/x-hwp': ['.hwp'],
  'application/hwp+zip': ['.hwpx'],
  'application/xml': ['.hml'],
  'text/xml': ['.hml'],
};

const HWP_OPEN_PICKER_TYPES: FilePickerType[] = [{
  description: 'HWP/HWPX/HML 문서',
  accept: HWP_DOCUMENT_ACCEPT,
}];

export function documentFileInputAccept(pdfImportEnabled = false): string {
  return '.hwp,.hwpx,.hml,application/xml,text/xml'
    + (pdfImportEnabled ? ',.pdf,application/pdf' : '');
}

export function unsupportedDocumentMessage(fileName: string, pdfImportEnabled: boolean, images = false): string {
  if (/\.pdf$/i.test(fileName.trim()) && !pdfImportEnabled) {
    return '현재 빌드는 PDF 가져오기를 지원하지 않습니다.';
  }
  const formats = pdfImportEnabled ? 'HWP/HWPX/HML/PDF' : 'HWP/HWPX/HML';
  return `${formats} 파일${images ? ' 또는 이미지 파일' : ''}만 지원합니다.`;
}

function pickerTypesForFormat(format: SaveFormat): FilePickerType[] {
  return [SAVE_FORMAT_DETAILS[format].pickerType];
}

function isAbortError(error: unknown): boolean {
  return error instanceof DOMException && error.name === 'AbortError';
}

/**
 * 브라우저가 사용자 동작(클릭) 시간이 지났다며 저장 위치 창을 막은 오류인가.
 * Chrome: `SecurityError: Must be handling a user gesture to show a file picker.`
 * 새 클릭 직후 다시 열면 열린다. 교차 출처 iframe 같은 다른 SecurityError 는 제외한다.
 */
export function isPickerGestureError(error: unknown): boolean {
  return error instanceof DOMException
    && error.name === 'SecurityError'
    && /gesture|activation/i.test(error.message);
}

export function isSupportedDocumentFileName(fileName: string, pdfImportEnabled = false): boolean {
  return /\.(hwp|hwpx|hml)$/i.test(fileName.trim())
    || (pdfImportEnabled && /\.pdf$/i.test(fileName.trim()));
}

export function canUseOpenFilePicker(windowLike: FileSystemWindowLike): boolean {
  return typeof windowLike.showOpenFilePicker === 'function';
}

async function writeBlobToHandle(handle: FileSystemFileHandleLike, blob: Blob): Promise<void> {
  const writable = await handle.createWritable();
  await writable.write(blob);
  await writable.close();
}

function expectedSaveExtension(saveFormat: SaveFormat): '.hml' | '.hwp' | '.hwpx' {
  return SAVE_FORMAT_DETAILS[saveFormat].extension;
}

async function assertValidSaveHandle(
  handle: FileSystemFileHandleLike,
  expectedExtension: '.hml' | '.hwp' | '.hwpx',
  originalHandle: FileSystemFileHandleLike | null,
): Promise<void> {
  if (originalHandle) {
    const isOriginal = handle === originalHandle
      || await handle.isSameEntry?.(originalHandle) === true;
    if (isOriginal) {
      throw new Error('원본 파일은 저장 대상으로 선택할 수 없습니다.');
    }
  }

  if (!handle.name.toLowerCase().endsWith(expectedExtension)) {
    throw new Error(`${expectedExtension} 확장자를 가진 파일을 선택해야 합니다.`);
  }
}

export async function pickOpenFileHandle(windowLike: FileSystemWindowLike, pdfImportEnabled = false): Promise<FileSystemFileHandleLike | null> {
  if (!canUseOpenFilePicker(windowLike)) return null;

  try {
    const handles = await windowLike.showOpenFilePicker!({
      excludeAcceptAllOption: true,
      multiple: false,
      types: pdfImportEnabled
        ? [{ description: 'HWP/HWPX/HML/PDF 문서', accept: { ...HWP_DOCUMENT_ACCEPT, 'application/pdf': ['.pdf'] } }]
        : HWP_OPEN_PICKER_TYPES,
    });
    return handles[0] ?? null;
  } catch (error) {
    if (isAbortError(error)) return null;
    throw error;
  }
}

export async function readFileFromHandle(handle: FileSystemFileHandleLike): Promise<FileHandleReadResult> {
  const file = await handle.getFile();
  return {
    name: file.name,
    bytes: new Uint8Array(await file.arrayBuffer()),
  };
}

/**
 * 편집 문서와 연결하지 않는 변환 산출물(DOCX 등)을 저장한다. 저장 picker가 없으면
 * `fallback`을 돌려주며 호출자가 다운로드로 처리한다. 취소는 AbortError로 전파된다.
 */
export async function saveExportToFileSystem(options: {
  blob: Blob;
  suggestedName: string;
  windowLike: FileSystemWindowLike;
  pickerType: FilePickerType;
}): Promise<SaveDocumentResult> {
  const { blob, suggestedName, windowLike, pickerType } = options;
  if (!windowLike.showSaveFilePicker) {
    return { method: 'fallback', handle: null, fileName: suggestedName };
  }
  const handle = await windowLike.showSaveFilePicker({
    excludeAcceptAllOption: true,
    suggestedName,
    types: [pickerType],
  });
  await writeBlobToHandle(handle, blob);
  return { method: 'save-picker', handle, fileName: handle.name };
}

export async function saveDocumentToFileSystem(options: SaveDocumentOptions): Promise<SaveDocumentResult> {
  const { blob, suggestedName, currentHandle, windowLike, forceSaveAs, saveFormat } = options;

  // 저장 picker 형식을 출력 포맷에 맞춘다 (HML/HWP/HWPX).
  const pickerTypes = pickerTypesForFormat(saveFormat);

  // [Task #833] forceSaveAs 시 currentHandle 우회 → 항상 picker (다른 이름으로 저장).
  if (currentHandle && !forceSaveAs) {
    await assertValidSaveHandle(
      currentHandle,
      expectedSaveExtension(saveFormat),
      null,
    );
    await writeBlobToHandle(currentHandle, blob);
    return {
      method: 'current-handle',
      handle: currentHandle,
      fileName: currentHandle.name,
    };
  }

  if (windowLike.showSaveFilePicker) {
    const handle = await windowLike.showSaveFilePicker({
      excludeAcceptAllOption: true,
      suggestedName,
      types: pickerTypes,
    });
    await assertValidSaveHandle(
      handle,
      expectedSaveExtension(saveFormat),
      forceSaveAs ? currentHandle : null,
    );
    await writeBlobToHandle(handle, blob);
    return {
      method: 'save-picker',
      handle,
      fileName: handle.name,
    };
  }

  return {
    method: 'fallback',
    handle: null,
    fileName: suggestedName,
  };
}
