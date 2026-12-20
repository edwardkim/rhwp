# PR #10558 검토 — 누적 세로 막대 값축 여유

## 최종 판정

**승인 — 자동 값축 개선의 로컬 검증 완료.**

## 접수 정보

원 PR [#10558](https://github.com/edwardkim/rhwp/pull/10558), 작성자 `chrisryugj`, 원 head `1b0dce3171d4f11ad4b423d35338bd96f79b92df`, 검토 base `4c2b23ac86c12319856a49f3b2d947d5c48c139b`, 통합 코드 `b3a648b64b8b420895b372195a5fee0f9521d779`. 리뷰어 `jangster77` 사전 지정. Closes #10551, Refs #8678.

## 검토 결과 및 글꼴 공급

최대 누적값 9.5의 자동 값축 여유를 10%에서 5%로 바꾸면 끝이 10이고 간격이 2가 된다. 원 PR의 수정과 대조군 회귀를 유지했다. 원 기여의 WASM 95.99%는 실제 인쇄에 쓰인 함초롬돋움 원본 프로그램을 공급하여 해결했다. Mac에 설치된 `HANDotum.ttf`, SHA-256 `1d0437906d52e96af36943008f144ad74d6e994493df3a4210a9761e077ea898`. 검증 전용 공급으로 제품 기본 글꼴 규칙을 변경하지 않는다.

한컴 2020 Hancom PDF Print, 96 DPI, compat 2022. `samples/issue5447`, `samples/issue5652`의 HWP/HWPX 4종, 전체 1쪽씩 Native 99.39% / fresh WASM 99.50%. 원 PR Native 99.04%, WASM 95.99%보다 네 문서 모두 상승했다. 선언한 원인과 회귀가 일치한다. Mac 로컬 WASM `--no-opt`.

| 입력 | Native TSV | WASM TSV |
| --- | --- | --- |
| 5447 HWP | [TSV](../assets/issues-oldest-batch10-20261220/pr10558/native/5447-hwp/silhouette.tsv) | [TSV](../assets/issues-oldest-batch10-20261220/pr10558/wasm/5447-hwp/silhouette.tsv) |
| 5447 HWPX | [TSV](../assets/issues-oldest-batch10-20261220/pr10558/native/5447-hwpx/silhouette.tsv) | [TSV](../assets/issues-oldest-batch10-20261220/pr10558/wasm/5447-hwpx/silhouette.tsv) |
| 5652 HWP | [TSV](../assets/issues-oldest-batch10-20261220/pr10558/native/5652-hwp/silhouette.tsv) | [TSV](../assets/issues-oldest-batch10-20261220/pr10558/wasm/5652-hwp/silhouette.tsv) |
| 5652 HWPX | [TSV](../assets/issues-oldest-batch10-20261220/pr10558/native/5652-hwpx/silhouette.tsv) | [TSV](../assets/issues-oldest-batch10-20261220/pr10558/wasm/5652-hwpx/silhouette.tsv) |

[Native review](../assets/issues-oldest-batch10-20261220/pr10558/native/5447-hwp/review_001.png) · [overlay](../assets/issues-oldest-batch10-20261220/pr10558/native/5447-hwp/overlay_001.png) · [WASM review](../assets/issues-oldest-batch10-20261220/pr10558/wasm/5447-hwp/review_001.png) · [overlay](../assets/issues-oldest-batch10-20261220/pr10558/wasm/5447-hwp/overlay_001.png).

전체 최소 글꼴 nextest 15,667건 통과, 실패 0건, Native Skia 4,257건 통과, Native/fresh WASM 정본 보호 전체 5,264쪽 하락 없음, 기능별 Clippy·workspace build·doc test 모두 통과했다. [공통 검증](../assets/issues-oldest-batch10-20261220/README.md). 원격 CI는 통합 PR에서 확인한다.
