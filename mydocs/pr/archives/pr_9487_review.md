# PR #9487 누적 검토

## 최종 판정

**메인터너 보정 후 수용 가능.** 아래 결과는 이 PR의 범위에 해당한다. 누적 후보의 나머지 검사와 최종 GitHub CI가 통합의 선행 조건이다. [원 PR #9487](https://github.com/edwardkim/rhwp/pull/9487) · [검토 계획](../seo_rii_20261129_first30_review_plan.md)

## 검증한 소스

원 head `f0058141459dc55d45c3756624523e6eec1d16ac`를 검토했다. `edwardkim`의 리뷰 요청을 원 PR에서 확인했다. 이 head는 번호순으로 적용한 통합 소스 `be0987cb72fe00be5c8764867c693a1187f0bba1`의 조상이다.

## 검증 결과

원 PR의 Frontend CI는 암호 열기 2건과 파싱 전 빈 쪽 준비 1건에서 실패했다. 최신 `devel`에서 관련 11건이 통과했고 누적 원 후보에서는 같은 3건이 실패했다. `be0987cb72`에서 호출 위치와 반환 경계를 유지하면서 새 문서 버전 확인이 실제 파싱보다 먼저 오는 조건을 기존 검사에 반영했다. 제품 실행 코드는 원 기여와 같다.

수정 뒤 집중 검사 14건과 전체 Studio 2,841건, TypeScript 검사 및 데스크톱 번들 빌드가 통과했다. 기존 설정에서 Studio 2건이 건너뛰어졌다. 새 WASM을 포함한 Chrome 오프라인 번들에서 순서가 어긋난 조각과 오래된 문서 버전을 거절했다. 공개 HWP의 전송·열기와 HWPX 46,210바이트의 저장 확인·재열기를 성공했다. 공개 암호 HWP 표본은 오입력 안내 뒤 올바른 암호로 열렸고, 보호 상태에서 암호 없는 Native 내보내기가 거절됐다. [원 Frontend 실패](https://github.com/edwardkim/rhwp/actions/runs/46111542118/job/140876056892)

## Merge 후 contributor PR comment 계획

통합 PR 병합 커밋 13529aac69cecdff2c52cfd37ba53cde19266e3a에 원 head f0058141459dc55d45c3756624523e6eec1d16ac가 포함됐다. GitHub에서 확인한 원 PR 상태는 MERGED이다. 원 기여 감사, 통합 사실과 아래 검증 결과를 원 PR 댓글에 남긴다.

호스트 브리지의 암호 입력 재시도, 오래된 문서 버전과 순서가 어긋난 조각 거절, 보호 문서의 암호 없는 내보내기 거절을 Chromium에서 확인했습니다. 변경된 호출 순서를 반영해 기존 테스트를 보정했고 집중 검사 14건이 통과했습니다. [통합 PR](https://github.com/edwardkim/rhwp/pull/9577) · [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46197253288) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46200108589)
