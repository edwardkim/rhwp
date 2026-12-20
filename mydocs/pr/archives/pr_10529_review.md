# PR #10529 리뷰 — 오래된 열린 이슈 10건 검토, 변경 추적 구역과 결측 기호 출력 복원

## 최종 판정

**승인** — #7587과 #7623의 신고 원본에서 재현된 결함을 공통 조판과 실제 CanvasKit 공급·재생 경로에서 수정했습니다. 독립 한컴 Print, 현재 제품의 실제 출력, 저장·재열기, 보호문서와 회귀 검증을 완료했습니다. 제출 범위의 코드 head CI 결과는 아래에 기록합니다.

## 검토 범위와 원인

기준 devel `9f0fec1e15e2936ae6333fb999ab3a5ff5321cb2`에서 #7282·#7500·#7501·#7503·#7528·#7535·#7536·#7537·#7587·#7623을 검토했습니다.

- #7587은 완전히 삭제된 구역의 구조 제어와 합성 CR로 빈 물리 쪽이 생성되고, 살아 있는 표 슬롯의 저장 줄 정보가 종결자 변경에 따라 제거됐습니다. 앞 두 구역의 물리 쪽 생성을 막고 실제 review 원본과 살아 있는 표 경계를 보존했습니다. [원인](../assets/issues-oldest-batch04-20261219/issue7587-cause.md)
- #7623은 KoPub 결측 U+1D372의 원래 전각 전진과 U+26AA의 실제 단색 공급자를 공유 측정에서 보정했습니다. CanvasKit 준비 목록과 LayerTextRun의 scalar 공급자를 연결하고 숫자·새김표의 독립 glyph 재생을 보존했습니다. [원인](../assets/issues-oldest-batch04-20261219/issue7623-cause.md) · [실제 CanvasKit 원인](../assets/issues-oldest-batch04-20261219/issue7623-canvaskit-cause.md)
- #7500은 두 신고 원본이 현재 Native/fresh WASM에서 전쪽 100.00%, #7501은 편람 383쪽 Direct PDF 성공 및 63·289쪽 raw 100.00%, #7528은 실제 한컴 2024 Print의 두 형식 재저장 후 전체 쪽수·파일명 필드가 정상인 것을 확인했습니다.
- #7503은 이전 리뷰에서 남긴 HJCT 독립 증거가 부족하며, #7282·#7535·#7536·#7537의 추가 원본 시각 기준 미달은 별도 보정 증거를 보존했습니다. [10건별 판정 및 조판 원칙 검토](../assets/issues-oldest-batch04-20261219/README.md)

## 최종 시각 판정

| 대상 | devel 재현 | Native | fresh WASM |
| --- | --- | ---: | ---: |
| #7587 | 5쪽, 기존 빈 구역 및 표 경계 오류 | 2쪽 최저 99.84% | 2쪽 최저 99.79% |
| #7623 | 기호 전진·글리프·CanvasKit 화면 문제 | 100.00% | 100.00% |
| #7500 두 원본 | 기존 해결, 전 3쪽 | 100.00% | 100.00% |

기준은 독립 한컴 2020·2024 데스크톱 Hancom PDF Print입니다. 원본과 no-op Scripts만 제거한 인쇄용 사본의 기타 CFB 스트림 해시 및 실제 원본 출력 신원을 대조했습니다. [Print 영수증](../assets/issues-oldest-batch04-20261219/print-receipts.json) · [검증 입력 커밋 일치](../assets/issues-oldest-batch04-20261219/committed-input-audit.json).

- [#7587 Native 1쪽 raw](../assets/issues-oldest-batch04-20261219/issue7587/track_change_deleted_sections_no_scripts/native/raw-001.png) · [review](../assets/issues-oldest-batch04-20261219/issue7587/track_change_deleted_sections_no_scripts/native/review-001.png) · [overlay](../assets/issues-oldest-batch04-20261219/issue7587/track_change_deleted_sections_no_scripts/native/overlay-001.png) · [전쪽 TSV](../assets/issues-oldest-batch04-20261219/issue7587/track_change_deleted_sections_no_scripts/native/silhouette.tsv).
- [#7587 WASM 2쪽 raw](../assets/issues-oldest-batch04-20261219/issue7587/track_change_deleted_sections_no_scripts/wasm/raw-002.png) · [review](../assets/issues-oldest-batch04-20261219/issue7587/track_change_deleted_sections_no_scripts/wasm/review-002.png) · [overlay](../assets/issues-oldest-batch04-20261219/issue7587/track_change_deleted_sections_no_scripts/wasm/overlay-002.png).
- [#7623 WASM raw](../assets/issues-oldest-batch04-20261219/issue7623/issue7623_no_scripts/wasm/raw-001.png) · [review](../assets/issues-oldest-batch04-20261219/issue7623/issue7623_no_scripts/wasm/review-001.png) · [overlay](../assets/issues-oldest-batch04-20261219/issue7623/issue7623_no_scripts/wasm/overlay-001.png) · [실제 CanvasKit 화면](../assets/issues-oldest-batch04-20261219/issue7623/studio-final/canvaskit-screen.png).
- 실제 Direct PDF 및 SVG 기반 PDF 출력 전쪽의 최저값은 #7587 각각 99.91%·99.86%, #7623 100.00%·99.91%이며 [실제 출력 판정](../assets/issues-oldest-batch04-20261219/actual-export/results.json)에 기록했습니다.

## 전체 검증 및 원장

- Native·WASM 보호 48조건 5,264쪽 공식값 하락·상승·누락 0. 최종 CanvasKit 보정은 직접 Print 소비 경로가 동일하며 실제 주장 PNG 12장, 중첩 표 PNG 34장과 TSV 바이트가 동일합니다. 공개 글꼴 공통 8조건 통과. [보호 검증](../assets/issues-oldest-batch04-20261219/protected/validation.json).
- 최소 글꼴 전체 nextest 15,530건 실행(15,528 PASS/2 FAIL/43 skip). 신규 원본·인쇄용 사본의 같은 하단 안내문 1건씩을 래칫이 잡았습니다. Hancom Print의 실제 y=1026.03–1039.28px, RHWP y=1026.32–1039.65px로 상하단 차이 0.4px 이내입니다. 신규 원장 두 행만 등록하고 위치 ±1px를 고정한 최종 영향 검사 4/4 PASS. 제품 코드 불변으로 다른 전체 결과를 재사용했습니다. [Print 위치 증거](../assets/issues-oldest-batch04-20261219/issue7587-tail-note-print-proof.json).
- Native Skia 라이브러리 4,037 PASS/0 FAIL/11 ignored, 통합 21모듈 220 PASS. Native/WASM/workspace Clippy·workspace build·fmt 및 suite manifest 통과.
- Studio 2,988 PASS/0 FAIL/2 skip, TypeScript 및 실제 CanvasKit E2E PASS. 최신 WASM 응답 해시와 2개 실제 화면을 확인했습니다. Mac 로컬 대체 fresh WASM은 no-opt 빌드입니다.
- [전체 검증 기록](../assets/issues-oldest-batch04-20261219/validation.json) · [최소 글꼴 격리](../assets/issues-oldest-batch04-20261219/minimal-font-isolation.json).

## GitHub CI 및 후속처리

코드 head `a47cd5b4cf760235d20c20fbf4c3e96b74f765c0`. 총 40개 상태 중 성공 34건·생략 6건·실패 0건. [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50437936987) · [CI](https://github.com/edwardkim/rhwp/actions/runs/50437937207) · [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/50437937080) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/50437937006) · [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/50437937075) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/50437936953) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50440770506). 초기 정책 컨트롤러 실행은 작업 생성 전 GitHub startup_failure로 끝났으며, 실제 요구 상태는 후속 workflow_run의 정책 판정 성공으로 확정됐습니다. [초기 실행](https://github.com/edwardkim/rhwp/actions/runs/50437936908).

문서-only trailing head의 required check 검증과 병합 이후 #7500·#7501·#7528·#7587·#7623의 증적 게시 및 종료 여부를 확인합니다. 다른 5건은 이 PR의 해결 범위에 포함하지 않습니다.
