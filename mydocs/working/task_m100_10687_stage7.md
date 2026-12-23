# 차트 변환 후보의 보호 문서 전쪽 측정

Issue: #10687

2026-12-23 · [구현 계획](../plans/task_m100_10687_impl.md) · [차트 전쪽 비교](task_m100_10687_stage5.md) · [보호 문서의 차트 조사](task_m100_10687_stage6.md)

## 측정 기준

기준 소스는 `44ca27a941c2c864b3744ca65fbc48c113aa1ced`이고 마지막 제품 변경은 `518532e2ca`다. [글꼴 공급 목록](../verification/protected-font-supply/manifest.json)의 문서·인쇄본·환경 파일 해시와 문서별 공급 순서를 적용했다. 이 목록에서 참조하는 과거 기준표 해시는 `25f767ea95` 시점의 값이다. 이후 `5d5c619029`, `4108dc9a01`에서 기준이 상향됐다. 이번 판정에는 현재 [정본 원장](../pr/assets/visual-protected-baseline/manifest.json), [검사 도구](../../scripts/visual_sweep_handbook.py)와 일치하는 [정본 TSV](../pr/assets/visual-protected-baseline/final.tsv)를 사용했다. SHA-256은 `41c9dbbb56a8a2f62dde0ac5ed606cfd8d17d6c1c5ea7eceab106d931ad39087`이다.

Native Skia와 최적화한 브라우저 WASM에서 각 문서의 인쇄본·호환 설정·DPI와 쪽 번호를 정본에 맞췄다. PDFium의 2px 실루엣 원점수 열을 소수 둘째 자리 그대로 비교했다. [문서별 집계](assets/issue10687/protected.tsv), [쪽별 점수와 PNG 해시](assets/issue10687/protected-pages.tsv), [글꼴 해시 차이](assets/issue10687/supply-delta.tsv)에 조건을 구분했다. `slot`은 1부터 시작한다.

| 공급 조건 | 출력 | 측정 | 하한 미달 | 하한 초과 | 최저 |
| --- | --- | ---: | ---: | ---: | ---: |
| 지정·허용 글꼴을 사용한 문서 23종 | [Native 원본](assets/issue10687/raw/native/protected/) | 2,023쪽 | 216쪽 | 22쪽 | 97.27% |
| 지정·허용 글꼴을 사용한 문서 23종 | [WASM 원본](assets/issue10687/raw/wasm/protected/) | 2,023쪽 | 19쪽 | 3쪽 | 98.82% |
| 농업직업교육 보고서 대체 글꼴 | [Native 진단](assets/issue10687/raw/native/diagnostic/agri-vocational.tsv) | 609쪽 | 215쪽 | 6쪽 | 99.28% |
| 농업직업교육 보고서 대체 글꼴 | [WASM 진단](assets/issue10687/raw/wasm/diagnostic/agri-vocational.tsv) | 609쪽 | 191쪽 | 7쪽 | 99.29% |

- 편람 HWP와 HWPX는 각 383쪽 전부 정본과 같은 점수다. 두 형식 모두 최저는 130쪽이고 Native 99.97%, WASM 99.96%다.
- 농업직업교육 보고서는 52번째 공급 파일 `MG.TTF`의 지정 해시 `7a91c5c5…`를 확보하지 못해 양쪽에서 `MunhwaGothicStd-Regular.otf`(`2a21cc8f…`)를 썼다. 이 1,218행은 진단 자료다. 정본 공급 조건 및 하한을 그대로 두었으며 이번 작업에 대한 예외를 적용하지 않았다.
- 5,264행에 누락은 없다. [#10605의 당시 후보](../report/assets/issue10605/protected-compared.tsv)와 같은 문서·출력·쪽으로 연결하면 5,260행의 점수가 같고 농업직업교육 보고서 196쪽과 582쪽이 각각 양쪽에서 0.01%p와 0.02%p 높다. 다만 PNG 해시는 509행에서 달라졌다. 이번 하한 미달 641행 중 그때와 점수 및 PNG가 모두 같은 것은 619행이다. 중간에 다른 변경도 병합됐으므로 과거 자료만으로 이번 기준 소스와 일치한다고 판단하지 않는다.
- 최종 후보에서 새로 생성한 자료이며 같은 조건의 최신 기준판 Native·WASM을 새로 만들어 대조하지 않았다. 미달 항목이 남아 있으므로 제출을 보류한다.

## 차트 원본의 별도 글꼴 대조

차트 원본 5종의 HWPX에는 다음 3개를 추가 공급해 비교했다. 두 렌더러에서 10쌍의 PNG가 모두 추가 공급 전과 같다. 이 결과만으로 꺾은선의 차이를 글꼴 문제로 분류하지 않는다.

| 파일 | SHA-256 |
| --- | --- |
| HANDotum.ttf | `1d0437906d52e96af36943008f144ad74d6e994493df3a4210a9761e077ea898` |
| HANDotumB.ttf | `5b0b9fa5f3ba2f7b2e3576c6c2e2f2a7a92f68c98f8270e10791ceb363ce1e51` |
| HANBatang.ttf | `c5d544769d832477d48b7318222b9c3c2eced25455f7ba9acb23060dcecac104` |
