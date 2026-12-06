# PR #9486 누적 검토

## 최종 판정

**승인.** 아래 결과는 이 PR의 범위에 해당한다. 누적 후보의 나머지 검사와 최종 GitHub CI가 통합의 선행 조건이다. [원 PR #9486](https://github.com/edwardkim/rhwp/pull/9486) · [검토 계획](../seo_rii_20261129_first30_review_plan.md)

## 검증한 소스

원 head `67905684bf00333f0d97bcb2d42a3f82cd4878a8`를 검토했다. `edwardkim`의 리뷰 요청을 원 PR에서 확인했다. 이 head는 번호순으로 적용한 통합 소스 `be0987cb72fe00be5c8764867c693a1187f0bba1`의 조상이다.

## 검증 결과

같은 소스로 빌드한 fresh WASM과 Desktop Studio 번들의 포함 파일을 비교했다. 번들 manifest의 WASM SHA-256 `1973a55fb49be8050810a8c754d886626b9988bcee918562e9b7b011ab08a396`이 빌드 산출물과 일치했다. 로컬 HTTP에서 오프라인 번들을 열어 공개 HWP를 불러오고 HWPX 저장·재열기에 성공했다. 서비스 워커 등록과 외부 origin 요청은 각각 0건이었다. 누락 글꼴은 앱이 표시한 대체 글꼴 선택으로 진행했다.

## Merge 후 contributor PR comment 계획

통합 PR 병합 커밋 13529aac69cecdff2c52cfd37ba53cde19266e3a에 원 head 67905684bf00333f0d97bcb2d42a3f82cd4878a8가 포함됐다. GitHub에서 확인한 원 PR 상태는 MERGED이다. 원 기여 감사, 통합 사실과 아래 검증 결과를 원 PR 댓글에 남긴다.

새 WASM을 포함한 오프라인 Studio를 Chromium에서 실행해 HWP를 열고 HWPX로 저장·재열기했습니다. 이 실행의 외부 오리진 요청과 서비스 워커는 각각 0개였습니다. [통합 PR](https://github.com/edwardkim/rhwp/pull/9577) · [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46197253288) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46200108589)
