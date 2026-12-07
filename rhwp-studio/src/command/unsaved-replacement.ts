/**
 * 저장하지 않은 문서를 다른 문서로 바꿀 때의 처리 결정.
 *
 * 기본은 확인 창 없이 변경분을 자동저장 복구본으로 남기는 것이다. 다음 경우에만
 * 기존 저장 확인 창으로 돌아간다.
 * - embed 프로파일(`allowLocalSave === false`): 저장 책임이 호스트에 있다.
 * - 보존기가 없거나 false 를 돌려줄 때(보호 문서·복구본 기록 실패).
 * - 보존기가 예외를 던질 때.
 */
export type UnsavedDraftPreserver = () => Promise<boolean>;

export type UnsavedReplacementDecision = 'preserved' | 'ask';

export async function decideUnsavedReplacement(options: {
  allowLocalSave: boolean;
  preserver: UnsavedDraftPreserver | null;
  onPreserveError?: (error: unknown) => void;
}): Promise<UnsavedReplacementDecision> {
  if (!options.allowLocalSave || !options.preserver) return 'ask';
  try {
    return (await options.preserver()) ? 'preserved' : 'ask';
  } catch (error) {
    options.onPreserveError?.(error);
    return 'ask';
  }
}
