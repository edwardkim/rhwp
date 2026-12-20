# PR #10559 검토 — v0.9.3 릴리즈 준비

[준비 PR](https://github.com/edwardkim/rhwp/pull/10559) · [셀프 리뷰](https://github.com/edwardkim/rhwp/pull/10559#pullrequestreview-6429427516) · [준비 계획](../../plans/release_0_9_3_20261220.md) · [한국어 릴리즈 노트](../../release/release_notes_v0.9.3.md)

## 통합 범위

- 기능 마감은 #10545·#10552·[#10561](pr_10561_review.md)을 포함한 `4c2b23ac86c12319856a49f3b2d947d5c48c139b`에 [#10556](pr_10556_review.md)의 원 커밋을 병합한 `639681e46226e54836999615e1eae7f1db80f480`이다. v0.9.2 이후 기능 마감까지 커밋 1,476개와 기여자 24명을 대조했다. #10090의 Windows 및 Skia 의존성 제약은 유지했다.
- 이전 제출본 `3a1c94f08333927f0617a5bd0643c2692a6d33ca`은 Frontend의 Binaryen 다운로드가 실패했다. 기능 범위를 넓힌 뒤 오늘할일의 양쪽 기록을 보존하고 새 후보에서 모든 필수 검사를 마쳤다.
- 제출 커밋 `d03033d71313845973626e4de54b4436c4211450`, GitHub의 병합 검증 커밋 `183d445277297f56f2939c90ee5e20e5eeb7f638`과 [실제 병합 커밋](https://github.com/edwardkim/rhwp/commit/57f2b9bf85a6e115b4cead057776c68af639f8cd)의 트리가 모두 `9e510296e804bc0340efadbe2bbf00e727a5d56a`로 같다.

## 로컬 검증

| 항목 | 결과 |
| --- | --- |
| 최소 글꼴 환경 Rust 회귀 | 55개 실행 파일에서 15,664건 통과. 명시적 제외 43건을 목록과 대조 |
| Native Skia | 라이브러리 및 CI 지정 21개 모듈에서 4,259건 통과. 명시적 제외 11건 |
| Studio 및 Chrome | 3,002건과 편집 49건 통과. 한글 조합·삭제 시 다음 쪽 본문 및 캐럿 갱신 확인 |
| #10561의 추가 변경 | 두 WASM 빌드에서 차트 4종의 빈 칸과 0을 구분하고 7.25 입력 후 재열기 확인. 스타일·수식과 #9192·#9226·#10548의 표 문서 쪽수 일치 |
| 빌드와 문서 | Rust fmt, 기본·WASM·workspace Clippy, workspace 빌드, actionlint, 워크플로 및 배포 검사, 문서 31개의 링크 검사 통과 |

기능 마감본과 제출 후보를 각각 빌드했다. 독립 PDF를 기준으로 등록 문서 24종의 쪽별 내용 실루엣 일치율과 PNG 해시를 대조했다. Chrome을 시작하지 못한 경우 해당 문서만 같은 조건에서 재실행했다.

| 렌더러 | 대조 쪽 | 최저 일치율 | 기존 하한 미달 | 새 하락·누락·출력 차이 |
| --- | ---: | ---: | ---: | ---: |
| Native | 2,632 | 97.27% | 419 | 0 |
| 브라우저 WASM | 2,632 | 98.82% | 197 | 0 |

기능 마감본과 점수·PNG가 같은 기존 하한 미달만 이번 릴리즈에서 수용했다. 농업직업교육 보고서는 두 빌드의 두 렌더러에 `MunhwaGothicStd-Regular.otf`를 동일하게 공급했다. 각 609쪽의 결과가 모두 같았다. 정본 하한과 글꼴 허용 목록은 유지했다.

## 패키지와 문서

- 새로 게시할 패키지는 `rhwp-contracts 0.1.1`, `rhwp-ooxml-chart 0.1.3`, `rhwp 0.9.3`이다. 기존 11개를 포함한 14개의 해시와 잠금 파일 412개 항목을 대조했다. 격리 레지스트리에서 새 패키지를 설치해 CLI와 Rust 예제, 브라우저·Worker의 WASM을 확인했다.
- #10561 반영 후 소스 묶음이 10,002,078바이트여서 크레이트에서 루트 README 두 개의 중복 포장을 제거했다. 전용 README와 라이선스·고지·소스는 보존했다. 소스 묶음은 9,983,303바이트, 후보 크레이트는 9,951,807바이트다. 정식 태그로 포장할 때 크기와 해시를 다시 확인한다.
- Linux CLI 압축본의 버전과 PNG 출력, npm 예제 39개 및 VSIX 안내를 확인했다. 세 브라우저 확장의 권한·호스트 권한·CSP는 v0.9.2와 같다. Firefox 심사용 소스에서 다시 빌드한 112개 파일이 실행 ZIP과 일치했다.

## GitHub 검증과 후속 기록

[CI](https://github.com/edwardkim/rhwp/actions/runs/50605207771) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50605207750) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/50605207666) · [Adapter](https://github.com/edwardkim/rhwp/actions/runs/50605207695) · [Proptest](https://github.com/edwardkim/rhwp/actions/runs/50605207766) · [Print](https://github.com/edwardkim/rhwp/actions/runs/50605207642)

제출 커밋에서 검사 34건이 성공했고 6건은 실행 조건에 따라 생략됐다. 이전 실행 정리와 정책 검사 자동화의 초기 `pull_request_target` 두 건이 시작에 실패했다. [정리 작업](https://github.com/edwardkim/rhwp/actions/runs/50605207669)과 [최종 정책 검사](https://github.com/edwardkim/rhwp/actions/runs/50607670822)의 성공을 같은 커밋에서 확인한 후 일반 병합했다.

[실행 시간 자료 갱신](https://github.com/edwardkim/rhwp/actions/runs/50607870767/job/156157251911)에서 `sourceMergeSha`가 `57f2b9bf85a6e115b4cead057776c68af639f8cd`이고 `published`가 `true`인 것을 확인했다. [게시 커밋](https://github.com/edwardkim/rhwp/commit/b6aa83ff09aa06fb58e3e172fa4ff54313482363)에 측정 결과가 반영된 뒤 후속 기록을 분리했다. 이 기록의 범위는 `devel`의 준비 병합까지다. 승격 검증과 실제 배포는 이후의 정식 커밋을 기준으로 판정한다.
