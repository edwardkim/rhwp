/**
 * Studio 초기화 실패를 임베드 호스트에 알리는 오류.
 *
 * initialize()는 실패를 화면에 표시하고 정상 종료하므로, ready()가 결과를 확인하지 않으면
 * 호스트는 첫 loadFile에서야 원인과 무관한 `__wbindgen_malloc` TypeError를 받는다.
 */
export class StudioInitializationError extends Error {
  readonly code = 'STUDIO_INIT_FAILED';
  constructor(cause: string) {
    super(`Studio initialization failed: ${cause}`);
    this.name = 'StudioInitializationError';
  }
}
