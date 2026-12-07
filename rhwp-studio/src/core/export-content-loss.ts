export const CONTENT_LOSS_SCHEMA_VERSION = 1 as const;

export type SerializedOutputFormat = 'hwp' | 'hwpx' | 'docx';
export type ContentLossCode =
  | 'binaryContentEmptied'
  | 'controlOmitted'
  | 'metadataReduced';
export type ContentLossSubject = 'binaryData' | 'control' | 'fieldParameters';
export type ContentLossReason =
  | 'resourceReadFailedOrLimitExceeded'
  | 'storedCompressionMismatch'
  | 'rawPassthroughUnavailable'
  | 'unsupportedByOutputFormat';

export interface ContentLossRecord {
  code: ContentLossCode;
  subject: ContentLossSubject;
  path: string;
  reason: ContentLossReason;
  resourceId?: number;
}

export interface ContentLossReport {
  schemaVersion: typeof CONTENT_LOSS_SCHEMA_VERSION;
  outputFormat: SerializedOutputFormat;
  count: number;
  losses: ContentLossRecord[];
}

export interface DocumentExportArtifact {
  bytes: Uint8Array;
  contentLoss: ContentLossReport;
}

/** wasm-bindgen이 내보내는 transaction-owned 결과의 최소 표면. */
export interface WasmDocumentExport {
  contentLoss(): string;
  hasBytes(): boolean;
  takeBytes(): Uint8Array;
  free(): void;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null;
}

function isContentLossCode(value: unknown): value is ContentLossCode {
  return value === 'binaryContentEmptied'
    || value === 'controlOmitted'
    || value === 'metadataReduced';
}

function isContentLossSubject(value: unknown): value is ContentLossSubject {
  return value === 'binaryData' || value === 'control' || value === 'fieldParameters';
}

function isContentLossReason(value: unknown): value is ContentLossReason {
  return value === 'resourceReadFailedOrLimitExceeded'
    || value === 'storedCompressionMismatch'
    || value === 'rawPassthroughUnavailable'
    || value === 'unsupportedByOutputFormat';
}

function parseLoss(value: unknown): ContentLossRecord | null {
  if (!isRecord(value)
    || !isContentLossCode(value.code)
    || !isContentLossSubject(value.subject)
    || typeof value.path !== 'string'
    || !isContentLossReason(value.reason)) return null;
  if (value.resourceId !== undefined
    && (typeof value.resourceId !== 'number'
      || !Number.isSafeInteger(value.resourceId)
      || value.resourceId < 0)) return null;
  return {
    code: value.code,
    subject: value.subject,
    path: value.path,
    reason: value.reason,
    ...(value.resourceId === undefined ? {} : { resourceId: value.resourceId as number }),
  };
}

/** 알 수 없거나 오래된 보고서 모양은 조용히 버리지 않고 저장 자체를 실패시킨다. */
export function parseContentLossReport(value: unknown): ContentLossReport {
  if (!isRecord(value)
    || value.schemaVersion !== CONTENT_LOSS_SCHEMA_VERSION
    || (value.outputFormat !== 'hwp' && value.outputFormat !== 'hwpx' && value.outputFormat !== 'docx')
    || typeof value.count !== 'number'
    || !Number.isSafeInteger(value.count)
    || value.count < 0
    || !Array.isArray(value.losses)) {
    throw new Error('내보내기 내용 손실 보고서 형식을 확인할 수 없습니다');
  }

  const losses = value.losses.map(parseLoss);
  if (losses.some((loss) => loss === null) || value.count !== losses.length) {
    throw new Error('내보내기 내용 손실 보고서 항목이 올바르지 않습니다');
  }

  return {
    schemaVersion: CONTENT_LOSS_SCHEMA_VERSION,
    outputFormat: value.outputFormat,
    count: value.count as number,
    losses: losses as ContentLossRecord[],
  };
}

/**
 * WASM 결과에서 바이트와 보고서를 한 번에 꺼낸다.
 *
 * 보고서는 `takeBytes()` 뒤에도 유효하다는 Rust 계약을 실제 호출 순서로 검증한다.
 * 어느 단계든 실패하면 artifact를 반환하지 않으며 WASM 소유권은 항상 해제한다.
 */
export function consumeWasmDocumentExport(exported: WasmDocumentExport): DocumentExportArtifact {
  try {
    if (!exported.hasBytes()) throw new Error('내보내기 결과에 바이트가 없습니다');
    const bytes = exported.takeBytes();
    if (exported.hasBytes()) throw new Error('내보내기 바이트 소유권을 옮기지 못했습니다');
    const contentLoss = parseContentLossReport(JSON.parse(exported.contentLoss()));
    return { bytes, contentLoss };
  } finally {
    exported.free();
  }
}

export function runReportedExport(exporter: () => WasmDocumentExport): DocumentExportArtifact {
  return consumeWasmDocumentExport(exporter());
}

function subjectLabel(loss: ContentLossRecord): string {
  switch (loss.subject) {
    case 'binaryData': return '그림·첨부 데이터';
    case 'control': return '문서 개체';
    case 'fieldParameters': return '필드 속성';
    default: return '문서 내용';
  }
}

/** 저장 완료 뒤 사용자에게 보여줄 영속 알림 문구. */
export function buildContentLossNotice(report: ContentLossReport): string | null {
  if (report.losses.length === 0) return null;
  if (report.outputFormat === 'docx') return buildConversionLossNotice(report);
  const format = report.outputFormat.toUpperCase();
  const shown = report.losses.slice(0, 3).map((loss) => {
    const resource = loss.resourceId === undefined ? '' : ` #${loss.resourceId}`;
    return `• ${subjectLabel(loss)}${resource}: ${loss.path}`;
  });
  const remaining = report.losses.length - shown.length;
  if (remaining > 0) shown.push(`• 그 밖의 손실 ${remaining}건`);
  return [
    `${format} 파일은 저장되었지만 일부 내용을 보존하지 못했습니다.`,
    ...shown,
  ].join('\n');
}

/**
 * 변환 출력(DOCX)의 빠진 내용 안내. 같은 종류가 여러 번 빠지면(예: WMF 그림 5개)
 * 개별 항목 대신 종류별 건수로 묶어, 어떤 종류가 빠졌는지 한눈에 보이게 한다.
 */
function buildConversionLossNotice(report: ContentLossReport): string {
  const counts = new Map<string, number>();
  for (const loss of report.losses) counts.set(loss.path, (counts.get(loss.path) ?? 0) + 1);
  const kinds = [...counts.entries()];
  const shown = kinds.slice(0, 5).map(([path, count]) => `• ${path}${count > 1 ? ` ${count}건` : ''}`);
  const remainingKinds = kinds.length - Math.min(kinds.length, 5);
  if (remainingKinds > 0) {
    const remaining = kinds.slice(5).reduce((n, [, count]) => n + count, 0);
    shown.push(`• 그 밖의 ${remainingKinds}종류 ${remaining}건`);
  }
  return [
    `${report.outputFormat.toUpperCase()} 파일은 저장되었지만 변환하지 못한 내용이 빠졌습니다.`,
    ...shown,
  ].join('\n');
}

function notifyContentLossAfterCommit(
  report: ContentLossReport | null,
  notify: (report: ContentLossReport) => void,
): void {
  if (!report || report.losses.length === 0) return;
  try {
    notify(report);
  } catch {
    // 저장은 이미 성공하고 상태도 commit됐다. 부가 알림 실패로 저장 성공을 되돌리지 않는다.
    console.warn('[content-loss] 저장 후 내용 손실 알림 표시에 실패했습니다.');
  }
}

/**
 * 영속화 성공 뒤 상태를 commit하고, 그 다음에만 손실 알림을 전달한다.
 *
 * `wasPersisted`가 false인 fallback 선택 단계나 `persist` 예외에서는 commit과 알림이 없다.
 * 부가 알림 실패는 이미 성공한 영속화와 상태 commit을 실패로 바꾸지 않는다.
 */
export async function persistWithContentLoss<T>(
  report: ContentLossReport | null,
  persist: () => Promise<T>,
  wasPersisted: (result: T) => boolean,
  commit: (result: T) => void,
  notify: (report: ContentLossReport) => void,
): Promise<T> {
  const result = await persist();
  if (wasPersisted(result)) {
    commit(result);
    notifyContentLossAfterCommit(report, notify);
  }
  return result;
}

/** 동기 download 시작 성공 뒤 상태를 commit하고, 그 다음에 같은 규칙으로 알린다. */
export function persistDownloadWithContentLoss(
  report: ContentLossReport | null,
  download: () => void,
  commit: () => void,
  notify: (report: ContentLossReport) => void,
): void {
  download();
  commit();
  notifyContentLossAfterCommit(report, notify);
}
