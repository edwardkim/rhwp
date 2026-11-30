# PR #9596 리뷰 — Native 부분 렌더링과 여러 줄 IME

## 최종 판정

**메인터너 보정 후 수용 가능 — Native 부분 렌더링과 여러 줄 IME 확정의 로컬 검증 완료.** 원 PR의 두 커밋을 골라 최신 `devel`에 맞췄다. [부분 수용 PR #9654](https://github.com/edwardkim/rhwp/pull/9654)의 제출 커밋에서 필수 CI가 통과했다.

## 검토 대상

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자·base | [#9596](https://github.com/edwardkim/rhwp/pull/9596) · `seo-rii` · `devel` |
| 원 head | `35f3bf033c513737c5c54885e8b63f9ba159180a` |
| 최신 base | `8db4993c06f2d2bb3dcce10a487dad40057462c5` · [#9619](https://github.com/edwardkim/rhwp/pull/9619) 포함 |
| 검토 후보 | `3a529cb055b618020333b5fbcc5b137160f9f4d1` · `review/pr-9596-native-patch-ime` |
| 리뷰어 | `edwardkim` |
| 관련 이슈 | [#8701](https://github.com/edwardkim/rhwp/issues/8701) 참조 |

## 수용 범위와 기존 개선 보존

- `c4bb3997222549bf6411598ae307b980cf63083c`의 Native C 세션·worker `renderPatch`를 `4da6de52d8`로 옮겼다. 출력은 최대 한 축 4,096px와 총 1,048,576픽셀의 화면용 요청이다. 리비전·글꼴 세대·쪽·배율이 같은 전체 화면 래스터가 있으면 재사용한다.
- Skia의 충돌은 `prepare_tile`에서 두 호출을 연결했다. 고정 타일은 [#9616](https://github.com/edwardkim/rhwp/pull/9616)의 `CheckedReplayPreparation`을 재사용하고, 새 부분 렌더링은 한 번의 가드 영역을 그린다. 기존 PNG 복사 경로의 초기 배경 채우기는 유지했다.
- `0158aebd8c71664b49160e98fbc262f5559b178e`의 본문·표 셀 여러 줄 `applyImeEdit`를 `3a529cb055`로 옮겼다. CR/LF, CRLF, Unicode 줄·문단 구분자와 탭을 처리한다. 같은 문단·셀의 NUL·잘못된 UTF-16 위치·오래된 리비전을 검사하고, 여러 문단 변경을 한 번의 실행 취소 단위로 적용한다.
- WinUI의 입력·연속 삭제·글꼴 계승과 편집 중 뒤 글자 표시 코드는 최신 `devel`과 동일하다. WinUI의 화면 타일 요청도 그대로다. 이 후보가 추가한 API를 WinUI 화면에 연결한 변경은 없으므로, 이번 범위에서 WinUI 입력 시간 개선을 주장하지 않는다.
- 공통 글꼴/TTC/셰이핑과 표 페이지 구성 캐시 개선은 이번 수용 범위에서 제외했다. `src/model/paragraph.rs`도 최신 `devel`과 동일하다. 원 PR의 CI는 전체 변경에 대한 결과이며 이 후보의 CI를 대체할 수 없다.

## 현지 검증 기록

최소 글꼴 환경에서 시스템과 사용자 추가 글꼴 경로를 격리했다. `fc-list`에서 확인한 45개 파일은 저장소의 공개 글꼴 경로에 있었다.

- `release-test`의 Native Skia FFI로 실제 C 세션과 worker 계약을 실행했다. 부분 렌더링의 페이지 경계, 크기·대기열 예산, 현재 리비전과 글꼴 세대 검사를 통과했다.
- 한글 10음절과 영문이 있는 같은 줄을 배율 1·1.25·3으로 요청했다. 새 가드 래스터, 전체 페이지에서 읽은 영역, 전체 페이지 캐시 재사용 경로에서 원점·크기와 RGBA가 모두 같았다. 처음 요청은 타일·페이지 래스터를 보유하지 않았다.
- 본문과 표 셀에서 UTF-16 보충 문자 치환, 여러 구분자가 포함된 확정, 탭, 다음 조합, 실행 취소·다시 실행과 실패 시 원래 상태 보존을 확인했다. HWP와 HWPX에서 각각 저장 → 재열기 → 재저장 → 재열기를 수행했고, 네 문단의 내용과 위치가 유지됐다.
- 기존 모양 계승 계약은 본문·셀의 첫 위치, 글자 사이와 끝 위치에서 실제 삽입한 글꼴과 캐럿의 글꼴이 일치했다. 중첩 셀의 범위 선택, 클립보드, 편집과 반복 저장 계약도 통과했다.
- Rust 전체 회귀 14,329건과 Native Skia 라이브러리 4,036건·CI 통합 모듈 21개 195건이 통과했다. 전체 회귀에서 sparse checkout에 없던 시험 자료로 실패한 24건은 커밋된 원본 문서·전쪽 비교표를 가져온 뒤 같은 후보·기대값으로 실행해 모두 통과했다. `cargo fmt --all -- --check`도 통과했다.
- 후보의 중첩 표 원본 17쪽을 PR이 제출한 한컴 2024 인쇄본(96 DPI)과 비교했다. Native에서 공개 대체 글꼴 공급의 최저 일치율은 98.56%였다. 정본의 한컴 2020 PDF를 사용한 별도 로컬 공급 대조에서는 Native 최저 99.97%를 얻었다. 두 인쇄본의 수치를 구분한다. 2020 대조의 로컬 글꼴 중 일부는 정본 공급 목록과 해시가 다르므로 정본 보호 전쪽 검증 결과로 사용하지 않는다.
- 최신 `devel`과 후보를 별도로 빌드했다. 최적화한 `rhwp_bg.wasm`과 `rhwp.js`가 각각 같은 SHA-256을 얻었다. 두 산출물을 각각 Chromium에서 실행했다.
- 두 backend에서 한컴 2024 중첩 표 17쪽, 한컴 2020 중첩 표 17쪽, #9619의 저장 셀 그림·다단 안내 각 1쪽을 비교했다. 총 72쌍의 PNG 해시와 실루엣 점수가 모두 같았다. 원 PR의 2024 인쇄본에 대한 최저값은 Native 98.56%, WASM 98.54%다. 확대 판독에서 17쪽 제목·본문의 줄과 순서, 그림과 캡션·출처, 다단 안내와 다음 본문을 확인했다. [최신 devel 비교표](../assets/pr9596/current-devel-comparison.tsv) · [원 PR 인쇄 대조표](../assets/pr9596/original-print-comparison.tsv) · [17쪽 확대 비교](../assets/pr9596/nested-page17-wasm.png) · [125% 화면 패치](../assets/pr9596/screen-patch-125.png)
- 전체 페이지의 Print 경로와 공통 글꼴·조판 소스는 이 후보의 변경 범위 밖이다. 시각 증거는 원 PR 표본과 최신 base 보존 확인에 해당한다. 정본 보호 전쪽 하한 통과나 Windows 앱의 입력 지연 개선을 판정한 결과는 없다.

- 워크스페이스 빌드, Native·WASM·워크스페이스 전체 대상 Clippy 및 테스트 suite manifest 확인이 통과했다. Skia가 없는 빌드에서 편집·저장은 동작하고 `renderPatch` 기능 비활성 응답을 확인했다.


## Merge 후 contributor PR comment 계획

통합 PR의 최종 병합 SHA에서 수용한 Native API 두 항목과 #9616 위의 고정 타일 준비 유지 근거를 확인한다. 원 PR의 한컴 2024 Print와 같은 중첩 표 17쪽의 Native·WASM TSV를 연결하고, 1·8·17쪽의 직접 비교와 겹침을 같은 병합 SHA의 이미지로 게시한다. [Native 17쪽](../assets/pr9596/hancom2024/native/review_017.png) · [WASM 17쪽](../assets/pr9596/hancom2024/wasm/review_017.png) · [셀프 리뷰](pr_9654_review.md)
