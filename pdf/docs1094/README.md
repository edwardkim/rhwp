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
