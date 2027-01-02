/** An older bundle can expose importPdf while PDF support is compiled out. */
export function hasPdfImportCapability(api: unknown): boolean {
  const candidate = api as {
    supportsPdfImport?: () => unknown;
    getPdfImportSupport?: () => unknown;
  } | null;
  if (typeof candidate?.supportsPdfImport !== 'function') return false;
  // 단일 번들: 파서 표면이 있으면 그대로 가용하다.
  if (candidate.supportsPdfImport() === true) return true;
  // 분리 구성(#11307 R1): 본편에 파서 표면이 없어도 컴파일 지원이 켜져 있으면
  // Worker 가 분리 변환 모듈(pkg-pdf)을 lazy 로드해 가져오기 경로가 성립한다.
  if (typeof candidate.getPdfImportSupport !== 'function') return false;
  try {
    const support: unknown = JSON.parse(String(candidate.getPdfImportSupport()));
    return (support as { enabled?: unknown } | null)?.enabled === true;
  } catch {
    return false;
  }
}
