# PR #10564 검토 — 저장 리셋 앞 줄 자리차지 개체의 페이지 fit

## 최종 판정

**승인 — 원 PR 주장과 동일한 페이지 소유 및 독립 Print 대조 검증 완료.** 이번 통합 후보에 원 PR의 수정 내용이 유지되었고 Native·fresh WASM 2쪽 모두 원 PR보다 하락하지 않았다. 원 PR의 이 기능에는 추가 메인터너 보정이 필요하지 않았다. 통합 PR의 원격 CI와 병합 확인은 이후 기록한다.

## 접수 정보

원 PR [#10564](https://github.com/edwardkim/rhwp/pull/10564), 작성자 `planet6897`, 원 head `107be2c549dca7025fd29c020c774beb533b56e0`, 최초 고정 base `25036b860d62d9ab1fa9a55805fe1931296e90f5`, 최종 통합 기준 `a9d15578607feb54139c52fb5f0808f01454e95c`. 원 PR의 두 커밋을 순서대로 적용했으며 담당 검토자는 `jangster77`이다. 첫 기여자에 해당하지 않는다. 원 작성자가 참조한 문서 이슈는 별도 저장소의 #151이다.

## 변경 및 직접 검증

문단 10의 저장 리셋 앞에 문단 기준 자리차지 로고 도형(3163HU)이 있고 다음 저장 줄은 0으로 리셋되며 참고 표가 있다. 기존 devel은 전체 문단 높이를 판정하여 로고를 다음 쪽으로 넘기고 표는 다시 새 쪽에 배치했다. 원 PR은 앞 줄이 점유하는 실제 아래끝을 그 줄의 fit 계산에 포함해 로고를 1쪽에 유지하고 표는 2쪽으로 넘긴다. 쪽·종이 기준 개체와 표·수식·양식 컨트롤은 기존 제외 조건에 따른다.

원본 `samples/consumer-price-proposal/notice.hwpx`와 원 PR에서 제공한 `pdf/consumer-price-proposal/notice.pdf`를 검증했다. PDF는 `Hwp 2024 13.0.0.564`, `Hancom PDF 1.3.0.404`, A4 2쪽으로 `pdfinfo` 확인했다. 동일한 독립 데스크톱 Print PDF를 사용했다. 기준 devel과 후보의 실제 info에서 각각 3쪽과 2쪽을 확인했다. 기준은 3쪽이라 한컴 PDF 2쪽과 전쪽 점수 대응을 만들 수 없다. [입력·PDF 해시와 쪽수 대조](../assets/issues-oldest-batch11-20261220/pr10564/page-count-comparison.json).

## 원 PR 제출 수치와 통합 후보 비교

| 쪽 | 원 Native | 통합 Native | 원 WASM | 통합 WASM |
| --- | --- | --- | --- | --- |
| 1 | 99.76% | 99.77% | 99.69% | 99.78% |
| 2 | 98.47% | 98.47% | 98.47% | 98.47% |

96 DPI raw 실루엣으로 판정했다. 두 번째 쪽의 래스터 배너 농도 차이는 원 PR과 통합 후보에서 동일하다. 색 경계 보정 100.00%는 보조값이며 공식 raw 98.47%를 사용했다. 원 PR 대비 하락 0쪽. 1쪽 로고와 2쪽 표·상단 배너 배치를 검토했다.

- [원인 및 Native/WASM 증거](../assets/issues-oldest-batch11-20261220/pr10564/analysis.md)
- [최종 Native TSV](../assets/issues-oldest-batch11-20261220/pr10564/native/silhouette.tsv) · [최종 WASM TSV](../assets/issues-oldest-batch11-20261220/pr10564/wasm/silhouette.tsv)
- [통합 보호문서와 전체 검증](../assets/issues-oldest-batch11-20261220/README.md)

## 최종 통합 및 후속 처리

최종 통합 코드의 최소 글꼴 회귀는 15,696건, Native Skia 라이브러리는 4,037건, 지정 모듈은 220건이 통과했다. #10571·#10572를 포함한 최신 후보의 2쪽 출력은 이전 증거 PNG와 동일하다. 정본 보호 Native·WASM 각각 24조건 2,632쪽에서 하락과 실패가 없었으며 이전 후보의 모든 PNG와 일치했다. [정본 Native](../assets/issues-oldest-batch11-20261220/protected/native-revalidation-10572.json) · [정본 WASM](../assets/issues-oldest-batch11-20261220/protected/wasm-revalidation-10572.json).

병합 후 원 PR에 병합 SHA 및 CI와 고정 raw 이미지·PDF·확대 review/overlay를 포함해 한국어 존댓말 코멘트를 게시하고 종료 상태를 확인한다.
