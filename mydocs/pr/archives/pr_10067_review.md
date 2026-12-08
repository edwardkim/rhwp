# PR #10067 검토 — 글머리표·각주·미주 XML 문자와 목록 JSON

## 최종 판정

**메인터너 보정 후 승인**

| 항목 | 값 |
| --- | --- |
| 원 PR | [#10067](https://github.com/edwardkim/rhwp/pull/10067) · ArcSolver |
| 원 head | `b1db98fd7d56ff3b7e690915fe726e19d5174426` |
| 비교 기준 | `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e` |
| 체리픽 | `a432aba9d39929c05b7b015371c6e5f9c50486d1`, `7d5a54642c1c4d5272b308b3658152bcff297d5a`, `6e32c8c61104170e93b9e76d2205ca7296012cfb`, `5043c07abc190406baa35b51383ba99f40c7d07c`, `5bc905aa7389c330a6278e45f0172d2b06457166` |
| 초기 전체 회귀 | `5d04e17e991756d2cd894ba034879583f3006570` |
| 초기 Native·WASM 산출 | `572317d6c8fe7f6816b0f8efccec7e3e7a90c35b` |

## 변경과 검증

HWPX의 글머리표·각주·미주용 문자 속성을 XML 엔티티 해제 후 읽고
공개 글머리표 목록 응답을 JSON 규칙대로 이스케이프한다.

`issue_9564_hwpx_bullet_escaped_chars` 11건과 `issue_10064_hwpx_note_escaped_chars` 4건을 통과했다.
같은 합성 문서의 공개 WASM `getBulletList`는 devel에서 큰따옴표가 들어가면 JSON 파싱을 실패했다.
후보에서 큰따옴표, 역슬래시, 앰퍼샌드, 꺾쇠, 작은따옴표와 대조군 기호를 읽었다.
HWP·HWPX를 각각 두 차례 저장·열기하여 ID, 원래 문자, Unicode 값 일치를 확인했다.

## 한컴 인쇄 대조

미편집 `table-cell-notes.hwpx`는 원 PR과 동일한 한컴 2020 Print PDF로
Native·fresh WASM 전 2쪽 모두 100.00%였다.

원 PR에서 별도 인쇄가 필요하다고 적은 `table-cell-notes-lt.hwpx`를 MCP의
데스크톱 한컴 2020 `11.0.0.9172`로 인쇄했다. 실제 출력은 Hancom PDF 한 쪽씩 인쇄다.
입력·PDF의 SHA는 [인쇄 영수증](../assets/integration_20261208_seo_planet_mars_arc/table-cell-notes-lt-print-receipt.json)에 연결한다.

| 편집본 쪽 | devel Native·WASM | 보정 전 Native·WASM | 보정 후 Native·fresh WASM |
| --- | --- | --- | --- |
| 1 | 98.65% | 98.79% | 100.00% |
| 2 | 63.24% | 63.24% | 100.00% |

2쪽에는 미주 번호 두 곳이 있다. 독립 Print는 `<<<`, `<<<<`를 그렸고 devel과 보정 전
후보는 각각 `<<`, `<<`였다. 미주 편집 API가 구역의 사용자 문자를 저장할 때 개별 미주의
`autoNumFormat` 안 `userChar`를 비워 둔 동작을 확인했다.

메인터너 보정 `fd8dc5b89eddc1ad7eaafa24db6b3b297d4ad2c0`는 구역이 사용자 기호를
지정한 기존 HWPX의 빈 미주 자동 번호에 그 값을 전달한다. 편집과 삽입에서도 같은 값을
개별 자동 번호에 보존한다. 원 PR 입력 파일을 수정하지 않고 같은 독립 Print와 비교해
Native와 fresh WASM 모두 전 2쪽 100.00%를 기록했다. 최소 글꼴 환경 Native Skia의 글머리표·각주·미주
집중 회귀 17건을 통과했다.

## 최종 공통 검증

비교 기준은 `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e`, Native·fresh WASM 생산 소스는 `fd8dc5b89eddc1ad7eaafa24db6b3b297d4ad2c0`다. 최소 글꼴 환경에서 코드 검증 HEAD `bc9ed7d4471546b01753548d95acfe36259f8c8a`의 전체 회귀 14,806건과 Native Skia 검사를 통과했다. 두 SHA 사이 변경은 테스트 전용 초기값이다. [통합 검증 기록](../assets/integration_20261208_seo_planet_mars_arc/README.md)

## 최종 전쪽 Visual Sweep

Windows 데스크톱 한컴 2020·2024의 Hancom PDF 인쇄본을 사용했다. 아래 표에는 페이지별 보정 전 raw 실루엣의 두 자리 표시값을 기록했다. [원본·기준 PDF·조건·모든 증적](../assets/integration_20261208_seo_planet_mars_arc/claims/index.json)

| 입력 | 검증 경로 | 쪽수 | 최저 raw | 전쪽 TSV | 같은 쪽 review·overlay |
| --- | --- | ---: | ---: | --- | --- |
| `table-cell-notes-hwpx-2020` | Native | 2 | 100.00% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10067/table-cell-notes-hwpx-2020/native/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10067/table-cell-notes-hwpx-2020/native/png/candidate.tsv) | 1쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10067/table-cell-notes-hwpx-2020/native/png/p001/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10067/table-cell-notes-hwpx-2020/native/png/p001/overlay.png) · 2쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10067/table-cell-notes-hwpx-2020/native/png/p002/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10067/table-cell-notes-hwpx-2020/native/png/p002/overlay.png) |
| `table-cell-notes-lt-2020` | Native | 2 | 100.00% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10067/table-cell-notes-lt-2020/native/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10067/table-cell-notes-lt-2020/native/png/candidate.tsv) | 1쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10067/table-cell-notes-lt-2020/native/png/p001/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10067/table-cell-notes-lt-2020/native/png/p001/overlay.png) · 2쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10067/table-cell-notes-lt-2020/native/png/p002/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10067/table-cell-notes-lt-2020/native/png/p002/overlay.png) |
| `table-cell-notes-hwpx-2020` | fresh WASM | 2 | 100.00% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10067/table-cell-notes-hwpx-2020/wasm/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10067/table-cell-notes-hwpx-2020/wasm/png/candidate.tsv) | 1쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10067/table-cell-notes-hwpx-2020/wasm/png/p001/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10067/table-cell-notes-hwpx-2020/wasm/png/p001/overlay.png) · 2쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10067/table-cell-notes-hwpx-2020/wasm/png/p002/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10067/table-cell-notes-hwpx-2020/wasm/png/p002/overlay.png) |
| `table-cell-notes-lt-2020` | fresh WASM | 2 | 100.00% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10067/table-cell-notes-lt-2020/wasm/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10067/table-cell-notes-lt-2020/wasm/png/candidate.tsv) | 1쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10067/table-cell-notes-lt-2020/wasm/png/p001/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10067/table-cell-notes-lt-2020/wasm/png/p001/overlay.png) · 2쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10067/table-cell-notes-lt-2020/wasm/png/p002/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10067/table-cell-notes-lt-2020/wasm/png/p002/overlay.png) |

## Merge 후 contributor PR comment 계획

원 head b1db98fd7d56ff3b7e690915fe726e19d5174426의 변경을 확인하고 통합 PR #10082의 병합 SHA와 [정확한 코드 후보의 CI](../assets/integration_20261208_seo_planet_mars_arc/code-ci.json)를 연결한다.
최종 판정에 명시한 메인터너 보정의 이유와 보정 SHA를 함께 적는다.

같은 쪽의 raw PNG·한컴 PDF PNG·review·overlay를 본문에서 보이게 첨부한다.

- Native 2쪽 raw 100.00% · [raw](../assets/integration_20261208_seo_planet_mars_arc/claims/10067/table-cell-notes-lt-2020/native/png/p002/raw.png) · [한컴 PDF PNG](../assets/integration_20261208_seo_planet_mars_arc/claims/10067/table-cell-notes-lt-2020/native/png/p002/pdf.png) · [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10067/table-cell-notes-lt-2020/native/png/p002/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10067/table-cell-notes-lt-2020/native/png/p002/overlay.png)
- fresh WASM 2쪽 raw 100.00% · [raw](../assets/integration_20261208_seo_planet_mars_arc/claims/10067/table-cell-notes-lt-2020/wasm/png/p002/raw.png) · [한컴 PDF PNG](../assets/integration_20261208_seo_planet_mars_arc/claims/10067/table-cell-notes-lt-2020/wasm/png/p002/pdf.png) · [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10067/table-cell-notes-lt-2020/wasm/png/p002/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10067/table-cell-notes-lt-2020/wasm/png/p002/overlay.png)
