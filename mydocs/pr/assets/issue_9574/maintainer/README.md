# planet6897 기여 PR 통합 검증

최초 비교 기준은 `devel` `623fdeafe9986864a235f12deed7b4c52d908314`였다.
비교용 생산 코드는 `5c85ebaae99072a5aafaee2c3f2b862877b3323e`에서 빌드했다.
원 PR마다 실제 head를 받아 독립적으로 Native Skia와 최적화한 fresh WASM을 빌드했다.
같은 원본, 독립 한/글 Print, DPI 96, 백엔드별 글꼴 목록과 검증 설정을 양쪽에 적용했다.

[원 PR과 체리픽 커밋](source-commits.tsv)

원 PR과 후보의 Native 19쪽, fresh WASM 19쪽에서 PNG SHA-256이 모두 같았다.
원 PR 제출 TSV보다 낮게 표시된 쪽도 같은 조건으로 원 head를 실행하면 후보와 일치했다.
[공개 입력의 쪽별 비교](source-comparison.tsv) · [백엔드별 비교 결과와 글꼴 집합 해시](source-comparison.json)


| 원 PR | 검증 문서 | 최신 devel | 최종 후보 | 후보 대표 검토 |
| --- | --- | ---: | ---: | --- |
| [#9612](https://github.com/edwardkim/rhwp/pull/9612) | 로고가 있는 줄과 다음 본문 | 3쪽 | 4쪽 | [2쪽](final-wasm/review_002.png) · [3쪽](final-wasm/review_003.png) |
| [#9625](https://github.com/edwardkim/rhwp/pull/9625) | 일정표 끝 행과 붙임 2 제목 | 5쪽 | 4쪽 | [3쪽](../../issue_9618/maintainer/final-wasm/review_003.png) · [4쪽](../../issue_9618/maintainer/final-wasm/review_004.png) |
| [#9666](https://github.com/edwardkim/rhwp/pull/9666) | 장식 표와 회전 중첩 묶음 | 원본 22쪽 | 원본 21쪽 | [공개 독립 재현본 두 건](../../issue_9628/maintainer/README.md) |
| [#9674](https://github.com/edwardkim/rhwp/pull/9674) | 상주시 별표의 걸침 칸과 분할 그림 | 8쪽 | 8쪽 | [7쪽](../../issue_8715/sangju/maintainer/final-wasm/review_007.png) · [8쪽](../../issue_8715/sangju/maintainer/final-wasm/review_008.png) |
| [#9676](https://github.com/edwardkim/rhwp/pull/9676) | Windows 설치 글꼴 선택 | Arial 웹폰트 치환 | 설치 Arial 사용 | [Windows 실측](../../issue_9675/validation.json) |

상주시 별표의 메인터너 검토에서 확인한 반복 머리행 문제도 보정했다.
[한/글 Print 및 10쪽 일치율](../../issue_8715/maintainer-repeated-header/README.md)

## 정본 보호

최종 코드에서 정본 23개 문서를 Native와 fresh WASM으로 각 2,023쪽씩 검사했다.
기존 하한과 같은 표시값이 4,046행이었고 하락·누락은 각각 0행이었다.
[전쪽 수치](protected-pages.tsv) · [입력·PDF·글꼴과 실행 파일 해시](protected-validation.json)

## 로컬 회귀

검증 대상 테스트 커밋은 `4bc59d94a11ce0600fd6fff1727200d84c340594`다.
macOS arm64의 최소 글꼴 환경에서 집중 회귀 9개 모듈 56건, Nextest 14,362건,
Native Skia 라이브러리 4,035건과 CI 통합 모듈 21개의 194건이 통과했다.
최적화한 fresh WASM으로 Chrome Canvas 계약 27건을 통과했다.
macOS Visual Sweep Python 테스트 272건과 Windows 10의 글꼴 집중 테스트 17건이 통과했다.
[Windows 실행 환경과 재현 데이터](../../issue_9675/validation.json)

Rust 포맷과 Native·WASM Clippy, 워크스페이스 빌드 및 전체 타깃 Clippy도 통과했다.

## #9626 반영 뒤 리베이스 검증

새 `devel` `ded4a8391fbf0cc1fdcb09df71e66f9bcc219c46`에 커밋 30개를 충돌 없이 적용했다.
리베이스 직후 검증 head는 `a0151b049145e932e1465e1435a73c60dcb88c07`이며, 렌더러와 빌드 입력의 바이트를 대조했다.
[#9626](https://github.com/edwardkim/rhwp/pull/9626)이 추가한 두 원본과 Print PDF의 SHA-256을 확인했다.
최신 `devel`과 후보를 각각 실행해 PDF와 같은 1쪽과 3쪽을 확인했다.
Print 영수증 인덱스 197행, 독립 Print 50쌍의 128쪽, 쪽수 등록 원장 111쌍을 확인했다.
Print·PDF 선택 Python 검사 156건과 새 기준을 읽는 Rust 쪽수 회귀 17건이 통과했다.
동일한 Rust 소스에서 실행한 전체 회귀는 위에 기록했고, 리베이스 뒤 테스트 수집 48개 타깃과 `rustfmt`도 통과했다.

검토 대상과 회귀 재현본 7건을 다시 렌더링했다. Native 31쪽, fresh WASM 31쪽 모두 리베이스 전후 PNG 해시 및 쪽별 일치율이 같았다.
정본 보호 23개 문서의 입력·Print PDF·하한 TSV·측정 코드·글꼴 331종과 Native/WASM 실행 파일도 동일한 바이트임을 확인했다.
[리베이스 전후 SHA](rebase-commits.tsv) · [Print 및 렌더링 재검증](rebase-validation.json)
