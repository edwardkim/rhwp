# planet6897 기여 PR 통합 검증

기준은 최신 `devel` `623fdeafe9986864a235f12deed7b4c52d908314`였다.
최종 생산 코드는 `5c85ebaae99072a5aafaee2c3f2b862877b3323e`에 고정했다.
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
