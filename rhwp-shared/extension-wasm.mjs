// Chrome·Edge·Firefox는 PDF 가져오기를 포함한 합본 하나를 뷰어와 Worker가 함께 쓴다.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

// Vite의 화면 빌드와 Worker 빌드는 각각 별도로 자산 이름을 정한다.
export function extensionAssetFileName(asset) {
  return asset.names.includes('rhwp_bg.wasm')
    ? 'wasm/rhwp_bg.wasm'
    : 'assets/[name]-[hash][extname]';
}

export async function requireFullWasm(pkg) {
  try {
    const bindings = await import(pathToFileURL(join(pkg, 'rhwp.js')));
    bindings.initSync({ module: readFileSync(join(pkg, 'rhwp_bg.wasm')) });
    // 분리형 본체도 getPdfImportSupport().enabled는 참일 수 있다.
    if (!bindings.HwpDocument.supportsPdfImport()) {
      throw new Error('PDF 가져오기가 비활성화된 본체입니다.');
    }
    // JS만 이전 합본에서 남은 경우도 실제 WASM 내보내기를 호출해 검출한다.
    bindings.PdfImportRequest.prepare({}).free();
  } catch (cause) {
    throw new Error(
      '브라우저 확장에는 PDF 가져오기를 포함한 합본 WASM이 필요합니다. ' +
      '저장소 루트에서 sh scripts/wasm-pack-locked.sh --target web --release 를 실행하세요.',
      { cause },
    );
  }
}
