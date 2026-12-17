# 2026-12-17 통합 검토 (#10459, #10463, #10467)

기준 `33a27b227f7ef09c0f1fc8d4f860d5320bef4718`, 최종 제품·검사 코드 `a6dd19aed87c4322ce67fe5c2d5e850e107abde5`. 원 PR을 번호순으로 반영한 커밋은 [대응표](cherry-pick-map.json)에 기록했습니다.

| 원 PR | 판정 | 독립 검증 |
|---|---|---|
| [#10459](../../archives/pr_10459_review.md) | 메인터너 보정 후 수용 가능 | 실제 Studio 단축키·표 삭제 E2E, 모달 기본 저장 차단 보정 |
| [#10463](../../archives/pr_10463_review.md) | 승인 | 등록된 입력·PDF 해시 24쌍 및 편람 HWP Direct PDF 383쪽 |
| [#10467](../../archives/pr_10467_review.md) | 승인 | 536·613 보고서 Native·fresh WASM 각 242쪽, 원 head 동일 조건 출력과 484쪽 픽셀 동일 |

## 검증

- 최소 글꼴 환경 전체 nextest 15,440 통과, 46 skipped. Native Skia 라이브러리 및 관련 crate 4,037 통과, 12 ignored. CI 대상 통합 모듈 21개 220건 통과. SVG snapshot과 저장·편집 회귀 포함.
- Rust fmt, Native/wasm32 Clippy, workspace build 및 workspace Clippy(전체 타깃) 통과.
- Studio 2,981 통과, 2 skipped, Chromium E2E 2개, TypeScript 통과. Visual Sweep Python 292건, Render Diff timing 20건, Docker WASM 설정 검사 4건 통과.
- [보호 전쪽 결과](protected-validation.json) 48 데이터셋, Native·WASM 합계 5,264쪽. 공식 및 직전 보호값 하락·누락·상승 모두 0쪽. sample10 Native·WASM 763쪽씩 최저 99.57%.
- #10467 두 원본은 통합 Mac 출력 Native 최저 98.21%, fresh WASM 최저 98.24%. 536번 4·136쪽과 613번 31쪽 개선. 제출 TSV와의 환경 차이는 원 head·통합 후보를 동일 조건으로 다시 측정해 확인했습니다. [Native 동일 조건 비교](10467/source-identity/native-comparison.json) · [fresh WASM 동일 조건 비교](10467/source-identity/wasm-comparison.json).
- #10463 Direct PDF 진단은 동일 입력·독립 한컴 PDF와 compat 2024 조건으로 기준·후보 383쪽의 PNG·PDF·텍스트·TSV 모두 동일. Direct PDF 진단 최저 97.11%와 보호 문서 Native/WASM 판정은 출력 경로별로 기록합니다. [Direct PDF 결과](10463/direct/base-candidate.json).

## 빌드 도구 및 Render Diff

[시간 분석](wasm-pack-upgrade.md) 및 [실제 release 빌드 영수증](wasm-build.json). CI·Docker wasm-pack을 0.15.2로 고정하고, 해당 버전으로 생략될 수 있는 설치 메시지를 대신하여 실제 wasm-bindgen 명령 시점에서 시간 구간을 기록합니다. Mac의 사용자 셸, Ubuntu 4대, Windows 검증 호스트에서 0.15.2 실행을 확인했습니다. 로컬 최적화 release 빌드는 537초. Linux CI 속도 개선 여부는 해당 CI의 실측 시간을 기준으로 판단합니다.

[공통 검사 상세](validation.json). 제품 조판의 Native와 WASM 바이너리의 실제 source SHA는 빌드 영수증에 기록했습니다.
