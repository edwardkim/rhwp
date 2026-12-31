import { log } from '../core/log.ts';
import { t as uiText } from '../i18n/index.ts';
/**
 * 최근 문서 재열기 결과 규칙 (#2285 / PR #2286 리뷰 회귀 고정).
 *
 * 바이트 스냅샷 폴백 없이 저장된 핸들의 라이브 파일로만 연다:
 * - 권한 거부           → 항목 **유지** + 안내 (다음에 다시 시도 가능)
 * - 파일 이동/삭제(read 실패) → 항목 **제거** + 안내 (재열기 영구 불가)
 * - 성공                → open-document-bytes 이벤트 (핸들 연속성 유지)
 *
 * DOM/전역 의존을 주입(deps)으로 분리해 node 테스트에서 규칙을 고정한다.
 */

import type { FileSystemFileHandleLike } from '@/command/file-system-access';
import type { RecentDoc } from './recent-store';

export interface OpenRecentDeps {
  ensurePermission: (handle: FileSystemFileHandleLike) => Promise<boolean>;
  readFile: (handle: FileSystemFileHandleLike) => Promise<{ bytes: Uint8Array; name: string }>;
  remove: (id: string) => Promise<void>;
  toast: (message: string, durationMs: number) => void;
  emitOpen: (payload: {
    bytes: Uint8Array;
    fileName: string;
    fileHandle: FileSystemFileHandleLike;
  }) => void;
  /**
   * 메타-only 항목(핸들 없음) 재열기 요청 — 파일 선택 대화상자를 다시 연다.
   * 미주입 시 안내 토스트만 띄운다.
   */
  requestReopen?: () => void;
}

export type OpenRecentResult = 'opened' | 'permission-denied' | 'removed' | 'needs-pick';

export async function openRecentEntry(
  entry: RecentDoc,
  deps: OpenRecentDeps,
): Promise<OpenRecentResult> {
  // 메타-only 항목: 라이브 핸들이 없어 자동 재열기 불가 → 파일 다시 선택 유도.
  if (!entry.handle) {
    deps.toast(
      uiText('ui.recent.open.xa1ef02735', { p1: String(entry.fileName) }),
      4000,
    );
    deps.requestReopen?.();
    return 'needs-pick';
  }

  const handle = entry.handle;
  let granted = false;
  try {
    granted = await deps.ensurePermission(handle);
  } catch {
    granted = false;
  }
  if (!granted) {
    deps.toast(uiText('ui.recent.open.xf2efc820d', { p1: String(entry.fileName) }), 3000);
    return 'permission-denied';
  }

  try {
    const { bytes, name } = await deps.readFile(handle);
    deps.emitOpen({ bytes, fileName: name, fileHandle: handle });
    return 'opened';
  } catch (err) {
    // 파일 이동/삭제 — 재열기 영구 불가 항목은 목록에서 제거한다.
    // File System Access API의 NotFoundError는 사용자가 파일을 옮기거나 지운 정상
    // 복구 경로다. 경고 스택을 남기지 않아 최근 파일을 여는 동작과 테스트 출력을
    // 모두 불필요하게 오류처럼 보이게 하지 않는다.
    if (!(err instanceof DOMException && err.name === 'NotFoundError')) {
      log.warn('[file:open-recent] 파일 접근 실패:', err);
    }
    await deps.remove(entry.id);
    deps.toast(uiText('ui.recent.open.xc3dcf1a71', { p1: String(entry.fileName) }), 3500);
    return 'removed';
  }
}
