# PR #9922 리뷰 — 표 조판과 HWP·HWPX 필드 저장 통합 보정

## 최종 판정

**메인터너 보정 후 수용 가능 — 0254와 한컴 2024의 저장 배치, HWP·HWPX 저장·재개방 범위의 로컬 검증 완료.**

아래 GitHub Actions는 제출 코드·증적 SHA에서 성공했습니다. 최신 trailing head의 필수 검사를 확인한 뒤 병합합니다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 통합 PR | [#9922](https://github.com/edwardkim/rhwp/pull/9922) |
| 정책 기준 | `14b9250ea9a03b805cba67c16637f710bbbb851a` |
| 렌더러와 저장 경로 검증 SHA | `51b25a0403a6124e1ed4277e52f8ad668738ac4d` |
| 제출 코드·증적 SHA | `ac4dc053b7232f0e50f01424a3a266290c3a67cd` |
| 원 PR | #9900, #9901, #9902, #9903, #9904, #9905, #9907, #9908 |
| 해결 이슈 | #9895, #9896, #9897, #9898, #9899, #9906 |
| 추적 범위 | #9833의 0254 반영. 07362는 #9833에서 계속 추적합니다. #5524는 기존 종료 상태를 유지합니다. |

## 변경과 보정

- #9900의 체리픽 충돌에서 devel 단 흐름 하단 조회와 원 PR의 쪽 기준 사각형 조회를 함께 보존했습니다.
- #9904의 공백을 포함한 책갈피를 공통 주소 분류로 통과시키고 Direct PDF, SVG PDF, Studio에서 전체 이름으로 찾도록 보정했습니다.
- #9905에서 HWPX가 기록한 영문 줄나눔 문자열을 읽을 때도 문단 속성 비트를 복원했습니다.
- #9908에서 휴먼명조에 없는 긴 줄표를 한컴바탕 기준으로 측정해 뒤 본문 시작 위치를 맞췄습니다.

[개별 리뷰 8건과 증적](../assets/integration_9900_9908_20261206/README.md) ·
[원 commit과 체리픽 매핑](../assets/integration_9900_9908_20261206/cherry-picks.json)

## 검증 결과

| 항목 | 결과 |
| --- | --- |
| 최소 글꼴 Rust 전체 회귀 | 14,645건 통과, 45건 skip |
| Native Skia | 루트 lib 3,853건 통과, 12건 ignored. CI 지정 모듈과 책갈피 집중 검사 총 22개 모듈 통과 |
| 정적 검사 | 포맷, Native·WASM32·workspace Clippy, workspace 빌드, suite manifest 통과 |
| Studio | TypeScript 통과. npm test 2,854건 통과, 2건 skip. 실제 책갈피 클릭을 HWP·HWPX에서 확인 |
| 구버전 반복 저장 | 16개 사례의 저장과 열기를 두 회차씩 실행해 모두 통과 |
| PDF 내보내기 | 공개 v0.9.0 저장본 HWP·HWPX의 Direct·SVG PDF 4개에서 책갈피 목적지 확인 |
| 보호 문서 | Native·fresh WASM 4,046쪽, devel 및 공식 보호값보다 낮은 쪽 0 |
| 기여자 공통 시각 검사 | 4개 문서, 8개 경로 모두 통과 |

데스크톱 한컴 2020·2024 Hancom PDF Print와 같은 입력·같은 공급 글꼴·96 DPI로 비교했습니다.
#9900 전 32쪽의 Native/WASM 최저는 각각 99.49%입니다. #9908 전 66쪽의 최저는
99.36%, 99.35%입니다. 24쪽은 Native 100.00%, fresh WASM 99.99%입니다. 같은 Mac에서 다시
빌드한 원 head 대비 하락은 0쪽입니다. 선택 이미지는 전쪽 TSV에 사용한 PNG를 사용했습니다.

[전쪽 비교](../assets/integration_9900_9908_20261206/claim-comparison.json) ·
[보호 기준 비교](../assets/integration_9900_9908_20261206/protected-page-comparison.tsv) ·
[실제 Studio 경로](../assets/integration_9900_9908_20261206/studio-consumers.json)

## 원격 CI와 병합

제출 SHA `ac4dc053b7232f0e50f01424a3a266290c3a67cd`의 Full CI와 아래 검사가 통과했습니다.

- [CI](https://github.com/edwardkim/rhwp/actions/runs/47552508929)
- [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/47552509027)
- [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/47552508907)
- [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/47552508996)
- [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/47552508976)
- [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/47552508916)

병합 뒤 원 PR 8건에 개별 결과와 해당 페이지의 인라인 이미지를 게시하고 종료합니다. 해결 이슈 6건과 #9833의 부분 반영을 확인합니다.
