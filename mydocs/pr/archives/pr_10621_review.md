# PR #10621 리뷰 — 그림 전용 병합 셀의 빈 앵커 줄과 로고 정렬

## 최종 판정

**승인.** 공식 한컴 인쇄 전쪽 시각 검증, 보호문서 및 최종 일반 회귀·Native Skia 사전 검사를 완료했다. 통합 PR #10633 코드 head의 GitHub CI 성공 35개·생략 7개·실패 0개를 확인했다. [CI 결과](../assets/issues-oldest-batch15-20261222/code-ci.json). trailing 검증 뒤 병합한다.

## 접수 정보

| 항목 | 값 |
|---|---|
| 원 PR·작성자·base | [#10621](https://github.com/edwardkim/rhwp/pull/10621) / planet6897 / devel |
| 원 head | `d056eeed6216e4ae4050a3aff2de7da48d194709` |
| 최신 기준 | `2edbfad2c835dbf6c030ebbe1e11f17b02ae1e60` |
| 통합 검토 브랜치 | `review/integration-20261222-batch15` |
| 최종 렌더링 소스 | `8397026e2cd8947b60c21fa40da54c5d38563b2d` |
| 리뷰어 | jangster77 |

| 원 커밋 | 체리픽 커밋 |
|---|---|
| `4a3ccb9b81ff83068c06bd93c12fa5308f02dd3c` | `853dd220285e26c64add1a74ce2e2f60894c31b7` |
| `f1febb3d4f364df4ae581f52153d1a4f2fcf74d0` | `4907b00f9c765508898eb76745d59cd360d8b4da` |
| `73fc354d06e0d60b599256e2ccd413964b9e23f0` | `5d56b62659fb701c6926e653ae7107c6cbe73fdc` |
| `d056eeed6216e4ae4050a3aff2de7da48d194709` | `05e1788f1c62dd41844be338fad016c38293cefc` |

## 변경과 검토 범위

원본 그림 하나의 284 HU 선행 간격 및 폭 0 저장 줄을 유지하면서 병합 행 높이를 계산한다. 원 PR의 날짜 행 2995 HU와 배포 문구 행 2725 HU 및 5720 HU 병합 셀 합계를 비교한다. 30396의 25쪽도 함께 비교한다.

## 검증 입력과 결과

[원 PR 주장과 검증](../../verification/docs103/README.md) · [공식 한컴 2020 대조 PDF](../../../pdf/docs103/notice-2020.pdf) · [30396 공식 PDF](../../../pdf/issue8423/30396-childcare-leave-recommendation-2020.pdf)

기존 2022 PDF는 원 PR 제출 기록이다. 한컴 2020 11.0.0.9172와 Hancom PDF 1.3.0.550으로 다시 출력했다. 새 비교 PDF에 대한 Native 1쪽 99.73%, WASM 1쪽 99.76%이며 30396 Native 25쪽 최저 99.58%다.

한컴 2020 공식 기준의 전쪽 최저값은 아래와 같다. 원 PR에서 쓰인 한컴 2022 PDF는 원본 제출 점수 비교에만 이용했다.

| 입력 | Native 기준 → 후보 | WASM 기준 → 후보 | 후보 전쪽 TSV·원 PR 비교 |
|---|---:|---:|---|
| 인사 자료 1쪽 | 64.87 → 99.73 | 64.95 → 99.76 | [Native](../assets/issues-oldest-batch15-20261222/pr10621/notice/native/comparison.tsv) · [WASM](../assets/issues-oldest-batch15-20261222/pr10621/notice/wasm/comparison.tsv) |
| 30396 25쪽 | 98.71 → 99.58 | 98.72 → 99.24 | [Native](../assets/issues-oldest-batch15-20261222/pr10621/30396/native/comparison.tsv) · [WASM](../assets/issues-oldest-batch15-20261222/pr10621/30396/wasm/comparison.tsv) |

두 입력과 두 backend 모두 동일 환경 체리픽 직후 대비 하락 0쪽이다. 원 PR의 2022 Print에서 인사 자료의 후보 재측정은 Native 99.91%, WASM 99.94%이고 원 제출 99.85%, 99.84%를 보존했다. 30396은 원 제출 환경과 글꼴 프로그램이 달라 이전 TSV 대비 Native 1쪽, WASM 7쪽의 표시 차이가 존재한다. 2020 공식 Print 및 2022 제출 Print의 같은 환경 전쪽 비교에서 체리픽 이후 하락은 발생하지 않았다. [공급 글꼴 해시](../assets/issues-oldest-batch15-20261222/claim-font-supply.json).

[인사 자료 Native 겹쳐 보기](../assets/issues-oldest-batch15-20261222/pr10621/notice/native/overlay-001.png) · [WASM 겹쳐 보기](../assets/issues-oldest-batch15-20261222/pr10621/notice/wasm/overlay-001.png) · [30396 Native 11쪽 비교](../assets/issues-oldest-batch15-20261222/pr10621/30396/native/review-011.png) · [WASM 3쪽 최저 비교](../assets/issues-oldest-batch15-20261222/pr10621/30396/wasm/review-003.png).

## 시각 증적과 남은 차이

위 전쪽 비교표·대표 이미지와 최종 공통 검증을 함께 사용한다.

## 최종 공통 검증

[공통 분석](../assets/issues-oldest-batch15-20261222/README.md) · [보호문서](../assets/issues-oldest-batch15-20261222/protected-validation.json) · [최종 산출물 동일성](../assets/issues-oldest-batch15-20261222/final-routing-identity.json).

- 공식 대조 Native·fresh WASM 각각 전 247쪽, 98% 미만 0쪽.
- 보호문서 24문서·48 데이터셋·5,264행, 하락 및 누락 0행, 2행 상승.
- 최종 수식 라우팅 보정 뒤 원 PR의 모든 직접 비교 입력에서 전쪽 페이지 항목 동일성을 확인했다. 수식 재현의 각 3쪽 Native·fresh WASM PNG와 TSV도 바이트가 같다.
- 수정된 관계 회귀 focused 60건 통과. Studio TypeScript 검사와 npm test 3004건(기존 skip 2건), 실제 E2E 통과. Native Skia 라이브러리 2건과 CI 대응 21개 그룹 220건은 전부 통과했다. 공용 실행 파일 경합을 배제한 단독 전체 회귀 15,793건 모두 통과(기존 skip 43건). 모든 lint·release·workspace 빌드 통과. [최종 검증 기록](../assets/issues-oldest-batch15-20261222/local-validation.json).

## Merge 후 contributor PR comment 계획

원 기여자에게 반영 범위 및 보정 사유, 실제 한컴 인쇄본과 양쪽 전쪽 비교 결과를 한국어 존댓말로 설명한다. 통합 merge SHA 고정 이미지 및 CI 링크를 연결한다.
