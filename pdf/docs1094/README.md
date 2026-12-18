# 중첩 표 성능 검증용 한컴 인쇄본

[문서 이슈 #1094](https://github.com/planet6897/rhwp-issue-docs/issues/1094)의
[고정된 원본 두 건](https://github.com/planet6897/rhwp-issue-docs/tree/05e07d12e51639218a39c52ceef948fbe592335c/sweep100k/s12_slow-render)을
한컴 2020 11.0.0.9172에서 Hancom PDF로 인쇄했다. 두 입력의 마지막 저장 제품은 한컴 2018이다.
인쇄 모드는 `hancom2020_pdf_driver_one_up`, 방법은 0이다. 서버가 두 원본의 문서 스크립트 실행을 비활성화했다.

| 원본 | 인쇄본 | 쪽수 | 변환 작업 ID |
|---|---|---:|---|
| 82846.hwpx | [82846-2020.pdf](82846-2020.pdf) | 20 | `af5026e7-f802-4161-9fc9-0d3834d347c4` |
| 73498.hwp | [73498-2020.pdf](73498-2020.pdf) | 56 | `bf18fa83-ba7c-4cbe-8a6b-caf0f0857eba` |

82846.hwpx는 실제로 HWP 5 파일이다. 서버가 확장자를 정규화했고, 인쇄한 PDF에서 글꼴 이름의 공백 문법 오류를 보정한 뒤 구조와 전체 쪽을 검사했다.

## SHA-256

| 파일 | 해시 |
|---|---|
| 82846.hwpx | `de63250a41aebc8aee34ccc47a3099cf2a2fce0cd67853cb87d075c223d239cf` |
| 82846-2020.pdf | `91a016223e0cef87238dc70f779942226b8957a88cff98ed7b4a070bc13df1ca` |
| 73498.hwp | `44b1f182f7fb40565eba9df39b4e0c1d5bf1db910fbf864c0b5dffdc69c6c2fe` |
| 73498-2020.pdf | `a5d6129785e3cd10a9dc2d7fa98c1c0610131bf70a274ac9f0d6c1a32e0aa695` |

## 쪽 경계 회귀 검증

2026년 12월 16일에 `5bf12ee1ba74642247b9f53c71ea80f526306827`에서
한컴 인쇄본과 Native Skia 및 새로 빌드한 WASM의 Chrome 출력을 비교했다.
Print 프로필, 호환 모드 2022, 96 DPI에서 색상 경계 보정 전 2px 실루엣 일치율
`silhouette_raw_match_percent`의 쪽별 최솟값을 사용했다.

| 원본 | 쪽수 | Native 최저 | fresh WASM 최저 |
|---|---:|---:|---:|
| [73498.hwp](../../samples/docs1094/73498.hwp) | 56 | [99.12%](73498-native.tsv) | [99.15%](73498-wasm.tsv) |
| [82846.hwpx](../../samples/docs1094/82846.hwpx) | 20 | [98.80%](82846-native.tsv) | [98.80%](82846-wasm.tsv) |

`scripts/visual_sweep.py --silhouette-only`의 `--font-environment`에 원본과 같은 경로의
`73498-poppy.json` 또는 `82846-poppy.json`을 지정한다. 인쇄본의 영문 슬롯에서
HCI Poppy가 굴림으로 대체된 점을 반영하고 원본 전진 폭을 유지한다.
82846의 13쪽에서 가운뎃점 뒤의 글자 시작점 간격은 인쇄본 기준 7.2px다.
두 설정에 글꼴 파일은 포함하지 않았다.

[셀 분할 검사](../../tests/cases/docs_1094_reflowed_table_cuts.rs)는
73498의 32~33쪽과 37~38쪽, 82846의 4~5쪽, 8~9쪽과 10~11쪽에서
인쇄본의 마지막 문구와 이어지는 첫 문구의 소속 열, 출현 횟수와 셀 안의 위치를 확인한다.
같은 문구가 현행과 개정안에 함께 있는 경우 두 셀의 가로 영역이 겹치지 않아야 한다.

## 행 높이 재계산 횟수 검증

2026년 12월 18일에 `72546043517bcde8b80e1b3bbbd528a56bd8243a` 위에서 표를 빌린 범위의
행 높이 원장을 추가한 뒤 같은 조건으로 다시 측정했다. Native와 fresh WASM의 전쪽 TSV
네 건이 위 표의 TSV와 바이트 단위로 같았다.

같은 검사 파일의 `a_nested_table_is_not_solved_again_for_every_cut_candidate`는 문서를 여는 동안
측정 원장 없이 행 높이를 푼 횟수가 표 수의 4배 이하인지 확인한다. 변경 전에는 73498이
표 96개에 714회, 82846이 표 19개에 1,042회였다.
