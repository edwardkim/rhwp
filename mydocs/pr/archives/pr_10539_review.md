# PR #10539 리뷰 — 클립보드 모델 제어문자와 병합 셀 쪽 경계 통합

## 최종 판정

**승인 1건, 메인터너 보정 후 수용 가능 1건.**

| 원 PR | 반영 내용 | 판정 |
| --- | --- | --- |
| [#10534](https://github.com/edwardkim/rhwp/pull/10534) | HWPJSON 8종 제어문자 변환 | [승인](pr_10534_review.md) |
| [#10535](https://github.com/edwardkim/rhwp/pull/10535) | 병합 칸 저장 줄과 이어받기 셀 정렬·중점 공급 | [메인터너 보정 후 수용 가능](pr_10535_review.md) |

#10518은 #10538에 반영되어 이번 통합에서 제외했습니다.

## 검증 및 메인터너 보정

- [체리픽 및 source 신원](../assets/integration_20261219_10534_10535/cherry-pick-map.json) · [전체 증적 원장](../assets/integration_20261219_10534_10535/README.md).
- #10534 실제 Studio 붙여넣기와 HWP/HWPX 3회 반복 저장·재열기 12개 XML 검사 통과. 같은 입력의 Native/WASM 각각 4쪽 PNG 기준판과 후보 동일. 기존 인쇄 미달은 개별 리뷰에 구체적으로 기록했으며 #9172의 나머지 개체 범위를 유지합니다.
- #10535는 저장 줄 소유권 개선에 더해 한컴 2020 Hancom PDF Print가 사용한 HCRDotum 중점 공급과 이어받기 일반 셀 Center 정렬을 보정했습니다. 자영업 보고서 Native 130쪽 최저 99.15%, fresh WASM 최저 99.16%, 69·113·114쪽 두 backend 100.00%. 원 head 동일 조건 Native/WASM 총 1,422쪽 하락 0쪽.
- 최소 글꼴 전체 회귀 15,574건 성공, 43 생략. Native Skia 4,257건 성공, fmt·Clippy·workspace·doc 검사, Studio 2,989건 및 WASM 바인딩 5건 통과. 보호문서 48조건 5,264쪽의 TSV가 기존과 모두 바이트 일치했고 기여자 공통 8조건도 통과했습니다.
- #10538 병합 이후 최신 base 위로 리베이스하면서 E2E 원장 한 곳의 충돌을 해소했습니다. [리베이스 및 기능 보존](../assets/integration_20261219_10534_10535/rebase-10538.md). 렌더러·시각 입력·판정 경로가 같아 전쪽 증적을 재사용하고, 새 후보의 집중 25건, 실제 Native/WASM 14쪽 PNG 동일, Studio 표 조절·붙여넣기, 3,000건 단위검사와 빌드·fmt·Clippy를 확인했습니다. 이어진 문서 전용 devel 변경과도 충돌이 없습니다.
- [최종 로컬 검증](../assets/integration_20261219_10534_10535/local-validation.json) · [보호문서 결과](../assets/integration_20261219_10534_10535/protected-validation.json).

## 정확한 코드 head CI

코드 head `882fd7e839d1036d777254e31181ebd5619b4f26` 상태 40개 중 성공 34개·생략 6개·실패 0개.

[CI](https://github.com/edwardkim/rhwp/actions/runs/50491804381) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50491804272) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/50491804227) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/50491804303) · [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/50491804250) · [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/50491804337) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50494205867). [정확한 상태](../assets/integration_20261219_10534_10535/code-ci-final.json). 초기 정책 컨트롤러는 startup_failure로 종료됐으나 후속 정책 판정이 동일 head에 성공으로 게시됐습니다.

문서 trailing head의 required check를 확인한 뒤 병합하고 #10528 해결 결과와 원 PR 두 건의 실제 증적을 게시합니다. #9172는 부분 해결로 유지합니다.
