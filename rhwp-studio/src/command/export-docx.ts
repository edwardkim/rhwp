/**
 * DOCX(Word) 내보내기.
 *
 * DOCX 는 편집 문서의 저장 형식이 아닌 변환 출력이다. 따라서 이 모듈은 편집 중인 문서의
 * 파일 이름·저장 핸들·미저장(dirty) 상태를 읽기만 하고 바꾸지 않는다. 변환에서 빠진 내용은
 * Rust 내보내기 경로가 돌려준 content-loss 보고서로 완료 안내에 함께 알린다.
 */
import type { ContentLossReport, DocumentExportArtifact } from '@/core/export-content-loss';
import type { FilePickerType } from '@/command/save-format';
import type { FileSystemFileHandleLike, FileSystemWindowLike } from '@/command/file-system-access';

export const DOCX_MIME_TYPE = 'application/vnd.openxmlformats-officedocument.wordprocessingml.document';

export const DOCX_PICKER_TYPE: FilePickerType = {
  description: 'Word 문서',
  accept: { [DOCX_MIME_TYPE]: ['.docx'] },
};

/** 편집 문서 이름에서 DOCX 기본 이름을 만든다. 원본 이름 자체는 바꾸지 않는다. */
export function docxFileNameFor(fileName: string): string {
  const trimmed = fileName.trim();
  const base = trimmed.replace(/\.(hwp|hwpx|hml|pdf|docx|doc|html?)$/i, '') || 'document';
  return `${base}.docx`;
}

export type DocxExportOutcome =
  | { status: 'saved'; method: 'save-picker' | 'download'; fileName: string; contentLoss: ContentLossReport }
  | { status: 'cancelled' }
  | { status: 'failed'; error: unknown };

export interface DocxExportDeps {
  /** 현재 편집 문서 이름. 기본 이름을 만드는 데만 읽는다. */
  sourceFileName: string;
  /** 변환. 실패하면 던진다. */
  convert: () => DocumentExportArtifact;
  windowLike: FileSystemWindowLike;
  download: (blob: Blob, fileName: string) => void;
  isUserCancel: (error: unknown) => boolean;
  warn?: (message: string, error: unknown) => void;
}

async function writeToPickedFile(
  windowLike: FileSystemWindowLike,
  blob: Blob,
  suggestedName: string,
): Promise<string> {
  const handle: FileSystemFileHandleLike = await windowLike.showSaveFilePicker!({
    excludeAcceptAllOption: true,
    suggestedName,
    types: [DOCX_PICKER_TYPE],
  });
  const writable = await handle.createWritable();
  await writable.write(blob);
  await writable.close();
  return handle.name;
}

/**
 * 변환을 먼저 끝낸 뒤 저장 위치를 고른다. 저장 위치 창이 없거나, 열 수 없거나,
 * 쓰기에 실패하면 같은 바이트를 다운로드로 저장한다. 사용자가 취소하면 아무것도 쓰지 않는다.
 */
export async function runDocxExport(deps: DocxExportDeps): Promise<DocxExportOutcome> {
  let artifact: DocumentExportArtifact;
  try {
    artifact = deps.convert();
  } catch (error) {
    return { status: 'failed', error };
  }
  const blob = new Blob([artifact.bytes as unknown as BlobPart], { type: DOCX_MIME_TYPE });
  const suggestedName = docxFileNameFor(deps.sourceFileName);
  const saved = (method: 'save-picker' | 'download', fileName: string): DocxExportOutcome => ({
    status: 'saved', method, fileName, contentLoss: artifact.contentLoss,
  });

  if (deps.windowLike.showSaveFilePicker) {
    try {
      return saved('save-picker', await writeToPickedFile(deps.windowLike, blob, suggestedName));
    } catch (error) {
      if (deps.isUserCancel(error)) return { status: 'cancelled' };
      deps.warn?.('[file:export-docx] 저장 위치에 쓰지 못해 다운로드로 저장합니다:', error);
    }
  }
  try {
    deps.download(blob, suggestedName);
  } catch (error) {
    return { status: 'failed', error };
  }
  return saved('download', suggestedName);
}
