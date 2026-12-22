# 오래된 이슈 15차 및 원 PR 3건 통합 검증

기준 `2edbfad2c835dbf6c030ebbe1e11f17b02ae1e60`, 원 PR 체리픽 완료 `ab98d865872e2602cbb58fa0212fe36231a43fbb`, 최종 렌더링 소스 `8397026e2cd8947b60c21fa40da54c5d38563b2d`.

## 원 PR

| 원 PR | Native 전쪽 최저 | fresh WASM 전쪽 최저 | 개별 검토 |
|---|---:|---:|---|
| #10621 인사 자료 1쪽 | 99.73% | 99.76% | [리뷰](../../archives/pr_10621_review.md) · [Native](pr10621/notice/native/comparison.tsv) · [WASM](pr10621/notice/wasm/comparison.tsv) |
| #10621 30396 25쪽 | 99.58% | 99.24% | [Native](pr10621/30396/native/comparison.tsv) · [WASM](pr10621/30396/wasm/comparison.tsv) |
| #10622 IP 통계 보고서 202쪽 | 98.58% | 98.62% | [리뷰](../../archives/pr_10622_review.md) · [Native](pr10622/native/comparison.tsv) · [WASM](pr10622/wasm/comparison.tsv) |
| #10625 영수증 2쪽 | 100.00% | 100.00% | [리뷰](../../archives/pr_10625_review.md) · [Native](pr10625/receipt/native/comparison.tsv) · [WASM](pr10625/receipt/wasm/comparison.tsv) |

원 제출 PDF와 공식 한컴 2020 대조 PDF를 구분했다. IP 통계 보고서 WASM 76쪽의 0.01%p 차이는 내장 JPEG RGB 동일과 물리 프레임 0.001px 이내 일치로 확인한 래스터 표본 차이다. [공급 글꼴](claim-font-supply.json) · [IP 보정 및 상세 원인](pr10622/analysis.md).

## 개별 이슈

| 이슈 | 분석 | 독립 검증 |
|---|---|---|
| #10323 | [HWPX 이미지 존재 검증](10323/analysis.md) | 실제 CLI 정상/누락 대조 |
| #10498 | [분할 문단 수식](10498/analysis.md) | 2020 Native 99.57%, WASM 99.58% / 2024 99.64%, 99.65%, 각각 3쪽 |
| #10425 | [병합 셀 행 편집](10425/analysis.md) | 1회 5546 HU / 5회 11946 HU, 원본·변형·실제 편집 저장본 각각 1쪽, 양쪽 100.00% |
| #7857 | [혼재 저장 줄](7857/analysis.md) | 원본 및 A/B/C 후보 5쪽, 한컴 유효 재저장 재현 5쪽 최저 양쪽 99.85% |
| #7992 | [HTML 표 붙여넣기](7992/analysis.md) | 실제 Studio E2E |
| #10612 | [각주 JSON](10612/analysis.md) | 원문 탭을 포함한 실제 WASM JSON 역직렬화 |
| #10613 | [각주·미주 Tab](10613/analysis.md) | 실제 Studio WASM 편집, 포커스, undo |
| #9389 | [저장 줄 부족 TAC 표](9389/analysis.md) | 한컴 2020 2쪽 양쪽 100.00% |
| #8021 | [색인 표시 CRUD](8021/analysis.md) | HWP·HWPX 실제 WASM 저장/재열기/삭제 |
| #8114 | [그림·표 직렬화](8114/analysis.md) | 새 공개 생성기 저장과 독립 한컴 2024 인쇄의 바이트 일치, 1쪽 양쪽 100.00%; 임의 프레임 원본 추가 검토 |

공식 인쇄와 실제 소비 경로의 기록을 남긴 비교 대상은 각 backend 247쪽이며 98% 미만 0쪽이다. #7857의 원본은 한컴 열기 실패로 공식 직접 출력 불가했고, 별도 재패키지 진단에서 확인한 글꼴·저장 줄 차이와 한컴 유효 재현본의 결과를 개별 분석에서 함께 기록했다. #8114는 오류 비트·행 캐시와 유효 그림 초기화까지 개선하고 원본의 초과 크기 프레임 문제는 이슈를 유지한다.

## 보호문서

[최종 검증](protected-validation.json)의 24문서 48 데이터셋, 5,264행에서 하락·누락 0행. 농업직업교육 보고서 582쪽 Native·WASM 99.98% → 100.00%, 상승 기준값과 manifest를 함께 갱신했다. 최종 수식 보정의 보호문서 재사용 범위는 같은 JSON과 [원시 제어 슬롯 소유·페이지 항목·래스터 동일성 기록](final-routing-identity.json)에 근거를 남겼다. 기존 시험지 21쪽 전체 렌더 트리는 devel과 바이트가 같고, 수식이 존재하는 보호문서 네 건의 전쪽 항목도 이전 후보와 같다.

## 로컬 최종 게이트

[검증 결과 및 로그 해시](local-validation.json). 전체 일반 회귀 15,793건 전부 통과, 기존 skip 43건, 신규/변경 sample 17건 보안 검사 및 SVG snapshot 통과. Native Skia 라이브러리 2건 및 CI 대응 21개 그룹 220건, focused 60건, Studio npm 3,004건(기존 skip 2건), TypeScript·실제 브라우저 E2E·형식·Native/WASM/workspace Clippy·doc test·release·workspace 빌드 통과.

초기 전체 회귀에서 발견한 수식 소유·위임 분류·필드 사전 누락을 보정했다. 다음 전체 실행에서 Native Skia 병행 빌드가 공용 CLI 실행 파일을 교체해 발생한 5건은 다른 Cargo 작업을 종료한 뒤 전체 15,793건을 단독으로 재실행해 모두 통과했다.

## 한컴 인쇄 출처

[실제 MCP 종료·다운로드 기록 12쌍과 원 PR PDF 3종](print-terminal-pairs.json)에 원본과 PDF SHA-256, 실제 Hancom PDF Creator/Producer, 쪽수, 인쇄 method 0, 작업 ID, 서버 출력 모드와 전처리 표식을 보존했다. 원 PR의 IP 통계 보고서 2020 PDF는 제공된 파일의 원래 SHA와 Creator/Producer를 확인하고 재사용했다. 별도로 재출력한 다른 PDF의 job ID를 원 PR PDF에 연결하지 않았다.

서버가 `scripts_disabled`로 기록한 HWP는 원본 CFB의 Scripts 스트림을 실제 검사했다. 비어 있는 기본 스크립트 또는 문서 참조 선언과 내용 없는 `OnDocument_New` 이벤트뿐이고, 문서 내용·조판을 변경하는 명령은 존재하지 않았다. `none`으로 기록된 HWPX는 원본 그대로 인쇄했다. 다운로드 상태 및 실제 바이트의 SHA-256과 쪽수를 대조했다. 이 자료는 저장소에 수록된 검증 근거이며, 요청 옵션과 무가공 서버 증명이 모두 필요한 자동 재사용용 `cases-v1` 영수증과 동일한 것으로 간주하지 않는다.

PR #10633의 최초 CI에서 기준 상향 후 공통 보호 해시 참조 두 곳의 이전 값이 검출됐다. `visual_sweep_handbook.py`와 `contributor_visual_gate.json`을 새 TSV 및 manifest의 실측 SHA와 일치시켰으며 CI와 같은 Python Visual Sweep 계약 검사 292건을 모두 통과했다. Rust/WASM 소스, 공식 기준 TSV, 실제 시각 증적은 동일하다.
