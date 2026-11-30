# #9593 메인터너 보정 검증

[PR #9621](https://github.com/edwardkim/rhwp/pull/9621)의 편집 범위 여섯 가지를 통합 코드
`b17c5cbe0286573e1f66809c6a0f2db45fcc2f77`에서 다시 실행했다. 검증 기준 `cb0e19c271`에는
[PR #9672](https://github.com/edwardkim/rhwp/pull/9672)의 병합이 포함돼 있다.

같은 저장본을 한컴오피스 2020 `11.0.0.9172`에서 한 쪽씩 Hancom PDF로 인쇄했다. Native Skia와
fresh WASM Canvas의 Print 출력을 이 PDF에 96 DPI로 대조했다. 표의 값은 2px 실루엣 일치율
`silhouette_raw_match_percent`의 전체 쪽 최솟값이다. [입력·PDF SHA-256과 검증 환경](verification.json)과
[전체 자료 SHA-256](SHA256SUMS)에서 같은 입력과 출력을 확인할 수 있다.

| 편집본 | 전체 쪽 | Native | WASM | 작업 영역 | 한컴 PDF |
| --- | ---: | --- | --- | --- | --- |
| `hwp-multi-001` | 9 | [99.91%](tsv/hwp-multi-001-native.tsv) | [99.91%](tsv/hwp-multi-001-wasm.tsv) | [1쪽 표 앞 간격](png/hwp-multi-001-p01.png) | [Print](../../../../../pdf/issue-9593/hwp-multi-001-edited-hancom2020.pdf) |
| `issue157` | 2 | [99.84%](tsv/issue157-native.tsv) | [99.97%](tsv/issue157-wasm.tsv) | [2쪽 위임란](png/issue157-p02.png) | [Print](../../../../../pdf/issue-9593/issue157-edited-hancom2020.pdf) |
| `issue5701` | 2 | [97.76%](tsv/issue5701-native.tsv) | [97.80%](tsv/issue5701-wasm.tsv) | [1쪽 표 앞뒤](png/issue5701-p01.png), [2쪽 이어받기](png/issue5701-p02.png) | [Print](../../../../../pdf/issue-9593/issue5701-edited-hancom2020.pdf) |
| `issue6101` | 11 | [98.52%](tsv/issue6101-native.tsv) | [98.56%](tsv/issue6101-wasm.tsv) | [5쪽 표 시작](png/issue6101-p05.png) | [Print](../../../../../pdf/issue-9593/issue6101-edited-hancom2020.pdf) |
| `issue9038` | 46 | [98.37%](tsv/issue9038-native.tsv) | [98.37%](tsv/issue9038-wasm.tsv) | [4쪽 제목](png/issue9038-p04.png), [5쪽 이어받기](png/issue9038-p05.png) | [Print](../../../../../pdf/issue-9593/issue9038-edited-hancom2020.pdf) |
| `pic-in-head-02` | 6 | [98.01%](tsv/pic-in-head-02-native.tsv) | [98.03%](tsv/pic-in-head-02-wasm.tsv) | [4쪽 표 안 빈 줄과 후속 본문](png/pic-in-head-02-p04.png) | [Print](../../../../../pdf/issue-9593/pic-in-head-02-edited-hancom2020.pdf) |

`issue5701` 1쪽은 표 위 선행 줄과 표 아래 세 줄이 각각의 영역에 남았다. 2쪽은 후속 문단의
마지막 줄에서 시작하고 `하였음`으로 끝났다. 1쪽 표의 외곽선은 독립 PDF와 약 1px 차이이며,
확대 비교에서 본문 글자 윤곽과 획 굵기 차이가 남는다. 한컴 PDF의 Type 3 윤곽과 `휴먼명조`를
직접 대조했다. 페이지의 절대 좌표는 테스트 기대값으로 고정하지 않았다.

`issue6101` 5쪽은 지운 앞 줄의 점유를 걷어낸 뒤 양쪽 출력에서 100.00%였다. `issue9038`은
표 뒤 제목과 이어지는 본문이 4–5쪽에서 양쪽 모두 100.00%였다. `pic-in-head-02` 4쪽의 표 안
주석은 짧은 빈 줄을 사이에 두고 순서대로 이어진다. 표 다음 본문도 표 바닥 아래에 유지됐다.

각 편집은 Native와 fresh WASM에서 HWP·HWPX로 두 차례 저장하고 열어 쪽수와 대상 위치를
확인했다. 원본 형식으로 저장한 여섯 입력의 SHA-256은 양쪽이 같았다. HWPX에서 HWP로 변환한
두 문서도 양쪽에 같은 HWP 변환 경로를 적용하면 저장 바이트가 같다. WASM의 삭제 복원과 같은
삭제의 재실행에서 저장 바이트 및 캐럿 위치가 각각 직전 상태와 일치했다.

글꼴은 해당 인쇄본의 글꼴을 이름, 프로그램 형식과 공급 SHA-256으로 대조해 공급했다. 브라우저
시험에서 글꼴 폴더 전체를 넘긴 첫 실행은 `hwp-multi-001`의 세션 합계와 `issue9038`의 개별
프로그램 용량 한도를 넘겼다. 인쇄본에 맞춰 공급 대상을 줄인 뒤 두 입력을 양쪽에서 전체 쪽으로
다시 실행했다. 같은 방법으로 `issue6101`의 한컴돋움과 제목 글꼴도 고정했다. 글꼴 프로그램은
이 자료의 배포 파일에 포함하지 않았다.

[원 PR에 첨부된 2022 참고 자료](../README.md)와 [리베이스 전후 체리픽 SHA](cherry-picks.tsv)

- [#9620 분할 표 뒤 문단 편집 검증](issue9620/README.md)

## #9657 반영 뒤 최종 검증

[#9657](https://github.com/edwardkim/rhwp/pull/9657)을 포함한 `devel` `2a507e9b823c01585782ec2a3433ffa3ec189a38`에
18개 커밋을 다시 적용했다. 패치 18개와 최종 파일 트리가 일치했다. [리베이스 로그](rebase-after-9657.tsv)와
[각 원 PR의 SHA](source-prs-after-9657.tsv)를 남겼다.

`06657984e1533076787c7e08cc0c08196f7a3d8b`에서 #9593의 두 출력 경로를 각각 76쪽 다시 비교했으며
하락은 0쪽이었다. #9620의 편집본 아홉 건, 각 출력 경로 357쪽은 앞선 검증 PNG와 픽셀 단위로
일치했다. HWP/HWPX 저장본 30개도 바이트가 일치했다. [재실행 상세 결과](rebase-verification.json)

같은 head에서 정본 보호 23개 문서 2,023쪽을 두 출력 경로로 다시 비교했다. 하락·누락은 각각
0쪽이었으며 Native에서 28쪽, fresh WASM에서 102쪽이 올랐다. [전쪽 TSV](protection/page-floors.tsv) ·
[입력·인쇄본·글꼴 공급과 상승 쪽 목록](protection/validation.json)

최소 글꼴 환경에서 [Native Skia 라이브러리와 통합 모듈](regression/native-skia.json) 4,035건과
21개 모듈 194건, [전체 Nextest](regression/nextest.json) 14,348건이 통과했다.

갱신한 정본 보호 기준으로 [기여자 공통 보호](regression/contributor-gate.json) 4문서를 Native와 fresh
WASM에서 각각 재실행해 8건을 통과했다.

## 원 PR #9621의 제출 TSV 대조

같은 한컴 2022 참고 PDF와 96 DPI에서 여섯 편집본의 76쪽을 경로별로 대조했다.
`pic-in-head-02` 3쪽은 원 PR 제출 수치보다 낮게 나와 원 PR의 실제 head
`6a87ad726fba25412b04f43b42e4a1f7dc432cee`와 통합 후보를 같은 글꼴 공급으로 다시 측정했다.
3쪽의 Native와 fresh WASM PNG는 각각 바이트가 일치했다. 출력이 바뀐 4쪽은 Native 59.92%에서
99.92%로, fresh WASM 59.46%에서 99.91%로 올랐다. 같은 조건으로 확인된 하락은 0쪽이다.
[페이지별 비교](source-comparison-9621/pages.tsv) · [원 PR·후보의 입력, 빌드, PDF, 글꼴 해시](source-comparison-9621/validation.json)
