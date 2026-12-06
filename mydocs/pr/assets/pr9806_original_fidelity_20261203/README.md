# #9806 원 PR 대비 시각 검증 후속 기록

검증 코드 `525656ca71e6460fe7453f737978b6511237c4c3`, 비교용 `upstream/devel` `4ea53b57472089287c0defbb5d28a0a87e54d2bb`.
96 DPI에서 `silhouette_raw_match_percent` 소수 둘째 자리로 판단했다.

| 원 PR | 제출 행 | 과거 수치보다 낮은 행 | 동일 조건에서 PNG가 같은 행 | 실제 하락 |
| --- | ---: | ---: | ---: | ---: |
| #9687 | 16 | 0 | 0 | 0 |
| #9708 | 516 | 18 | 18 | 0 |
| #9730 | 6 | 0 | 0 | 0 |
| #9751 | 4 | 0 | 0 | 0 |

#9708의 과거 제출 수치와 새 측정값 차이는 남겨 두었다. 동일 입력·PDF·글꼴·출력 경로로
원 PR head와 후보를 재측정했을 때 표에 해당하는 RHWP PNG와 기준 PDF PNG가 바이트 단위로 같았다.
#9730의 전체 원본 0465는 60쪽씩 두 백엔드를 같은 조건으로 최신 devel과 추가 대조했다.
05037의 수신처 위치는 개선됐다. 1쪽 사진 칸 오른쪽 아래의 가는 윤곽과 주소 칸의 괄호 주변 차이는
overlay에 남아 있다.

- [페이지별 원 PR·devel·후보 대조](comparison.tsv)
- [원 PR head와 제출 TSV SHA](source-entries.json)
- [최종 Native/fresh WASM 전쪽 TSV·입력·PDF·공급 글꼴·대표 쪽 목록](cases.json)
- [한컴 2020 Print 재출력 영수증](hancom-print.json)
- [두 표 발췌본의 실제 글꼴 공급과 세 head 전쪽 대조](qualified-fixture-programs.json)
- [응시원서 단어 원점 대조](heading-origin.json)
- [정본 보호 Native/WASM 4,046쪽 결과](protected/summary.json) · [실행 파일과 package 해시](protected/package-audit.json)
- [기여자 공통 보호 결과](contributor/summary.json)
- [최소 글꼴 격리 조건](minimal-font-environment.json)
- [Studio 실제 출력과 devel 대조군](studio.json)

## #9687 156365417 외국인 연예인 안내

- Native 4쪽 99.62% → 99.62%. [review](direct/native/9687/review-004.png) · [overlay](direct/native/9687/overlay-004.png)
- fresh WASM 4쪽 99.64% → 99.64%. [review](direct/wasm/9687/review-004.png) · [overlay](direct/wasm/9687/overlay-004.png)

## #9708 05037 응시원서

- Native 1쪽 98.39% → 99.52%. [review](direct/native/tac_table_after_decoration/review-001.png) · [overlay](direct/native/tac_table_after_decoration/overlay-001.png)
- fresh WASM 1쪽 98.41% → 99.53%. [review](direct/wasm/tac_table_after_decoration/review-001.png) · [overlay](direct/wasm/tac_table_after_decoration/overlay-001.png)

## #9730 정치자금 회계실무 발췌본

- Native 1쪽 98.11% → 100.00%. [review](direct/native/9730/review-001.png) · [overlay](direct/native/9730/overlay-001.png)
- fresh WASM 1쪽 98.15% → 100.00%. [review](direct/wasm/9730/review-001.png) · [overlay](direct/wasm/9730/overlay-001.png)

## #9751 정책연구 심의 신청서

- Native 2쪽 99.65% → 99.65%. [review](direct/native/9751/review-002.png) · [overlay](direct/native/9751/overlay-002.png)
- fresh WASM 2쪽 99.65% → 99.65%. [review](direct/wasm/9751/review-002.png) · [overlay](direct/wasm/9751/overlay-002.png)
