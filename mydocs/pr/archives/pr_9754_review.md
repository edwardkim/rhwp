# PR #9754 리뷰 — 중첩 표·글상자 표의 ByPath 편집

## 최종 판정

**충돌 해결·메인터너 검증 보정 후 승인.**

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#9754](https://github.com/edwardkim/rhwp/pull/9754) · `pblsketch` |
| 원 head | `b38700cc79eaa4087132bf557b882b9655d2bb91` |
| 정책 기준 `upstream/devel` | `60db1898c7edc668ffb3e906aa0657ce1714709e` |
| 검증 후보 코드 | `ab77244498d15a70736c2fd4c7a876ea043e1a9c` |
| 관련 이슈 | #9146, #8138 |
| 원 PR 검토 담당 | `jangster77` |

### 누적 체리픽

| 원 commit | 통합 적용 commit |
| --- | --- |
| `970635f79be8b09a1c2d81d3950ff656c48d4282` | `2597ccb06fea438b444b5744e1571802f5339deb` |
| `54157010e4c756b56c76425dd9567af255f0a107` | `e51c227bc81194070234c087915f2d2629005e42` |
| `b38700cc79eaa4087132bf557b882b9655d2bb91` | `d6b21e37f86a6eea80225b38224226168d735fb0` |

## 변경과 검토 범위

- 깊이 1~3, 글상자, 유효하지 않은 경로 및 테두리·캡션 적용 경계를 확인합니다.
- 원 PR의 공개 중첩 표 3개로 행 편집, 속성 편집과 HWP·HWPX 반복 저장을 검증합니다.
- 최신 devel의 Native 셀 속성 편집·실행 취소와 배치 재조판 동작을 보존합니다.

원 PR 첫 커밋과 최신 devel의 `table_ops.rs`가 충돌했습니다. Native 쪽 호출의 기존
역연산과 배치 처리에 필요한 동작을 유지하고, ByPath 공개 API와 Native 호출이 같은
셀·셀 영역 모델 편집 함수를 쓰도록 분리했습니다.
## 공개 견본과 실제 편집 결과

[원 PR의 합성 견본 ZIP](https://github.com/user-attachments/files/35739165/pr9754_test_samples.zip)의 SHA-256은
`e627a30f6e22f33134cef70113baeb26f2ec4c353a77f9c4b530e732ad6a5081`입니다.
fresh WASM에서 공개 API 14개를 확인했고 원 PR의 견본 3개로 재현 스크립트 8개 조작을 실행했습니다.
표 높이의 6개 비교가 참고 저장값과 일치했습니다. 합치기 2개는 원 PR에 기록된 것과 같은 1 HWPUNIT 차이였습니다.

`nested.hwpx`의 안쪽 둘째 행을 삭제한 직후 뒤 본문의 상단은 283.5px에서 266.4px로 이동했습니다.
HWP와 HWPX 각각 두 번 저장하고 다시 열어 같은 페이지와 상대 위치를 확인했습니다.
편집본을 데스크톱 한컴 2020 `11.0.0.9172`의 `Hancom PDF 1.3.0.550`로 인쇄해
Native·fresh WASM 각 1쪽의 raw 실루엣 100.00%를 확인했습니다. 두 경로의 PNG에서 안쪽 표의
둘째 행이 빠지고 바로 뒤 본문이 표 아래에 남는 모습을 확인했습니다.

#9146과 #8138은 공개 엔진·WASM API 단계와 Studio 명령 연결을 함께 다루므로 종료하지 않습니다.

## 독립 Print 증적 · 안쪽 행 삭제 후 1쪽

[원본 견본](../../../samples/issue9146/nested.hwpx) · [편집한 HWPX](../../../samples/issue9146/nested-row-deleted.hwpx) · [한컴 2020 Print](../../../pdf/issue9146/nested-row-deleted-2020.pdf) · [출력 영수증](../assets/integration_9146_20261205/additional-print-receipts.json)

[API 검사](../assets/integration_9146_20261205/9754/bypath.json) · [Native 전쪽 TSV](../assets/integration_9146_20261205/9754/native/silhouette.tsv) · [fresh WASM 전쪽 TSV](../assets/integration_9146_20261205/9754/wasm/silhouette.tsv)

| 출력 | review | overlay |
| --- | --- | --- |
| Native Skia | ![Native review](../assets/integration_9146_20261205/9754/native/review.png) | ![Native overlay](../assets/integration_9146_20261205/9754/native/overlay.png) |
| fresh WASM | ![WASM review](../assets/integration_9146_20261205/9754/wasm/review.png) | ![WASM overlay](../assets/integration_9146_20261205/9754/wasm/overlay.png) |

## 충돌 해결 후 무효화 검사

전체 회귀에서 최상위 셀 영역 편집의 위임 경로가 패스스루 가드에 등록되지 않은 것을 확인했습니다.
기존 셀과 셀 영역 편집 진입점은 각각 Native 경로 함수에 위임하며, 위임 함수가 구역의
`raw_stream`을 비우고 배치 상태에 맞춰 다시 조판합니다. 검증 커밋 `ad0c0fe691d55892904cc8e341a6f2f981917e16`에
실제 위임 대상을 등록했습니다. 변경 범위는 `tests/common/passthrough_exemptions.rs`입니다.

## Merge 후 contributor PR comment 계획

통합 PR과 이 개별 검토를 연결하고, 병합 SHA에 고정한 아래 증적을 원 PR의 Comment 리뷰에 표시합니다.
데스크톱 한컴 2020 또는 2024의 Hancom PDF Print와 96dpi로 대조한 raw 실루엣 표시값을 적습니다.

[같은 쪽의 두 출력 review·overlay 목록](../assets/integration_9146_20261205/original-review-image-index.json)

| 검증 입력 및 쪽 | Native | fresh WASM |
| --- | ---: | ---: |
| 안쪽 행 삭제 후 표와 뒤 본문 · p1 | 100.00% | 100.00% |
