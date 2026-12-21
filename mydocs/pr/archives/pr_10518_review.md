# PR #10518 리뷰 — 표 개체 손잡이로 표 전체 크기 조절

## 최종 판정

**메인테이너 보완 후 병합 완료.** [최종 로컬 검증과 병합 기준](../assets/pr10518/corrected/final/README.md)에 따라 크기 보호와 병합 셀의 높이 보존을 보완했다. #10529·#10531을 반영한 제품 커밋 `4f8bbbcc36`에서 원 기여 `fbb25bffb7`을 보존했다. 손잡이 관련 46쪽이 Native와 브라우저 WASM 모두 100.00%였다. Rust 회귀 15,560건, Native Skia 4,259건, Studio 3,001건이 통과했다.

`c502cd8ed5`와 점수 및 PNG가 같은 기존 하한 미달 640쪽과 농업직업교육 보고서의 대체 글꼴 사용은 이번 병합에서만 수용한다. 이후 #10536이 농업직업교육 보고서 Native 379쪽의 하한을 상향해 같은 측정값으로도 미달이 641쪽이 됐다. [최신 기준 대조와 글꼴별 판정](pr_10538_review.md)에서 새로 생긴 하락과 누락이 없음을 확인했다.

[최종 CI](https://github.com/edwardkim/rhwp/actions/runs/50489103155/job/155787805125)와 [정책 검사](https://github.com/edwardkim/rhwp/actions/runs/50489209926)에서 문서만 추가한 `b39dd63111`의 검사 13건이 성공하고 24건이 생략됐다. [#10538](https://github.com/edwardkim/rhwp/pull/10538)을 [`11a7422a49`](https://github.com/edwardkim/rhwp/commit/11a7422a49fb81b328bb68c41501e167b6873a07)로 일반 병합했다. 원 PR [#10518](https://github.com/edwardkim/rhwp/pull/10518)은 병합됐고 [#10403](https://github.com/edwardkim/rhwp/issues/10403#issuecomment-7867324303)은 완료로 자동 종료됐다.

## #10526 반영 당시 중간 판정

**메인테이너 보완 완료, 병합 보류.** 원 커밋 `fbb25bffb7`의 두 결함은 엔진 `fd630cf5c0`과 Studio `40500ff670`에서 수정했다. 브라우저 검사와 추가 대조본은 `5775d9adb7`에 보존했다. 원 기여 이력을 유지하고 #10526까지 반영한 로컬 보완본 `898d083dd3`으로 검증했다.

- 크기 보호를 켠 본문·떠 있는 표는 크기와 실행 취소 이력을 그대로 유지했다. 가로 병합 셀을 가로로만 늘리거나 손잡이를 원위치에 놓아도 첫 행 높이가 바뀌지 않았다. [실제 조작 결과](../assets/pr10518/corrected/drag.tsv)와 [인쇄 비교 그림](../assets/pr10518/corrected/compare-crops.png)에서 확인했다.
- [보완 후 검증](../assets/pr10518/corrected/README.md)에서 기본 33건 35쪽과 [한컴 저장본 추가 11건 11쪽](../assets/pr10518/corrected/hancom/pages.tsv)은 Native·브라우저 WASM 각각 한컴 인쇄 대비 전쪽 실루엣 일치율이 100.00%였다. Rust 15,549개, Native Skia 4,259개, Studio 2,999개가 통과했다.
- [쪽별 비교](../assets/pr10518/corrected/all-pages.tsv)는 기준 `9f0fec1e15`와 보완본에 한정한다. 보호 5,264쪽은 모두 두 소스의 점수와 PNG가 같았다. [공식 하한 검사](../assets/pr10518/corrected/protected-review.json)에서 두 소스에 공통으로 남은 미달 640쪽(Native 430쪽, WASM 210쪽)과 농업직업교육 보고서 대체 글꼴의 예외는 적용하지 않았다. 검증 중 #10529와 #10531이 추가됐다. 최신 소스와 통합한 후보에서 두 변경의 기능 보존과 전체 사전 검증을 마친 뒤 제출 여부를 판단한다.

## 원 기여 검토 당시 판정

**머지 보류.** 크기 보호가 켜진 표를 바꿀 수 있다. 병합 표를 제자리에서 놓아도 첫 행 두 칸의 저장 높이가 바뀌고 실행 취소 항목이 생긴다. 두 동작 모두 엔진 직접 호출에서도 확인했다. 원 기여에 대한 로컬 검토이며 제품 코드는 수정하지 않았다.

## 접수 정보

| 항목 | 확인한 값 |
| --- | --- |
| PR·작성자 | [#10518](https://github.com/edwardkim/rhwp/pull/10518) · anthem82 · `task/10403-table-handle-resize` → `devel` |
| 관련 이슈 | [#10403](https://github.com/edwardkim/rhwp/issues/10403) · 본문에 Closes 지정, 검토 시점 OPEN |
| 원 기여 | `fbb25bffb75839e6bbf6b1e305fcb1c642908317` · 23개 파일, +1626/−17 |
| 비교 기준 | 공통 조상 `0aff2078838df9bcac115b68f3d9997b5fe1884f` 이후 32개 커밋을 포함한 `upstream/devel`의 `11078aa600ff34219c5c9b3894cec379f3f91f62` |
| 로컬 병합 | `010b09b7cc9b04fcbb55cca7e50713b3211fb99a` · 원 기여 커밋을 보존했다. `git merge-tree --write-tree`와 트리 `cffbdebbdf84cd24024afd1f6239371b36a0cf68`가 같고 충돌이 없다. |
| 검토 시점 | 2026-12-19 KST · OPEN · 일반 PR · reviewer `edwardkim` 지정 후 재조회 · mergeable · [원 커밋 CI](https://github.com/edwardkim/rhwp/pull/10518#issuecomment-7845556846) 성공 32개, 건너뜀 6개 |

## 변경과 검토 범위

일반 Studio에서 표를 선택하고 오른쪽(e), 아래(s), 오른쪽 아래(se) 손잡이를 끌면 크기를 바꾼다. 기존 `devel`에서는 같은 위치를 끌어도 표 크기가 그대로였다. 후보는 움직이는 동안 안내선을 그리고 놓을 때 `scaleTableByPath`로 표 경로와 너비·높이를 한 번 넘긴다. Rust에서 열 경계, 내용에 필요한 줄 높이와 최소 크기를 계산해 표·칸의 선언값을 고치고 바깥 표의 높이도 갱신한다. 이 값이 기존 조판, 인쇄, 두 형식의 저장에 쓰인다. 별도의 렌더러 수정은 없다.

### 1. 보호한 표도 크기가 바뀜

- [본문 표 A](../../../tests/fixtures/issue_10403/table_handle_A.hwpx)와 [떠 있는 표 B](../../../tests/fixtures/issue_10403/table_handle_B.hwpx)의 `Contents/section0.xml`에서 `hp:tbl/hp:sz@protect`만 0에서 1로 변경했다. 원본과 대조본의 압축 해제 내용은 각각 1바이트만 다르다. 두 표 모두 `vertRelTo="PARA"`다. [A 대조본](../../../tests/fixtures/issue_10403/review/table_handle_A-protected.hwpx) · [B 대조본](../../../tests/fixtures/issue_10403/review/table_handle_B-protected.hwpx)
- 일반 편집기에서 배율 100%로 외곽선을 클릭한 뒤 se를 오른쪽 60px, 아래 30px 끌었다. 두 표 모두 31406 × 11051에서 35906 × 13301 HWPUNIT로 변경된다. 저장 후에도 보호값은 1이다. Ctrl+Z 한 번으로 원복된다.
- [C의 안쪽 표만 보호한 대조본](../../../tests/fixtures/issue_10403/review/table_handle_C-protected-inner.hwpx)에서도 안쪽 표에 24420 × 8778을 요청하면 원래 16213 × 4816이던 표가 요청대로 변경되고, 바깥 표 높이도 15020에서 17460으로 늘어난다. Native와 WASM에서 재현했다.
- [크기 보호 보존 이력](../../report/archives/task_m100_2697_report.md)과 `src/model/shape.rs`의 HWP5 비트 20, `src/parser/hwpx/section.rs:2567`, `src/serializer/hwpx/table.rs:192`를 확인했다. `common.size_protect`가 IR과 저장본에 남지만 `table_ops.rs::table_properties_json`은 이 값을 제공하지 않는다. Studio의 `input-handler-mouse.ts:121`과 엔진의 `table_path_ops.rs:1005`에서도 조절 전에 확인하지 않는다.
- 해제 조건은 해당 경로에서 보호 여부에 맞게 손잡이를 표시하고 드래그를 막으며, 엔진 직접 호출도 거부하거나 무변경으로 처리하는 것이다. 본문·떠 있는 표·중첩 표에서 크기, 셀 값, 바깥 표 높이, 실행 취소 기록과 양 형식 재열기를 검증한다. 보호하지 않은 표를 계속 조절할 수 있어야 한다.

### 2. 높이를 바꾸지 않아도 셀의 선언 높이가 달라짐

- [M](../../../tests/fixtures/issue_10403/table_handle_M.hwpx)의 s 또는 se를 오른쪽 40px, 아래 20px 끌었다가 **누른 위치로 돌아와 놓는다**. 표 크기 31406 × 11383과 화면 첫 행 높이 38.4px는 그대로다. 첫 행 두 칸의 저장 높이는 각각 2550에서 2882로 바뀐다. `canUndo()`는 false → true가 되고 실행 취소 뒤 높이는 2550으로 돌아온다. M의 e와 일반 표 A의 se는 제자리에서 놓아도 기록이 생기지 않는다.
- 동일한 M을 새로 열어 e와 se를 각각 오른쪽으로만 60px 끌면 두 결과 모두 35906 × 11383이지만 첫 행의 선언 높이는 e에서 2550, se에서 2882다. 같은 크기를 직접 요청해도 M에서만 `changed:true`가 나온다. A에서는 `changed:false`다.
- `table-handle-resize.ts::tableHandleTargetSize`는 se의 세로 이동량이 0이어도 기존 높이를 넘긴다. `table_path_ops.rs:1040`의 사본 검사와 실제 적용이 모두 `table_scale.rs:226–273`을 거치면서 비율 1에서도 내용에 밀린 332를 선언 높이에 더한다. `input-handler-mouse.ts:190–206`은 이 결과를 문서 변경으로 기록한다.
- 해제 조건은 선언 크기와 같은 축을 재계산에서 제외하고, 두 축 모두 같을 때 셀과 이력을 건드리지 않고 `changed:false`를 반환하는 것이다. e와 se의 가로 이동, 제자리 복귀, 최소 크기, 실제 높이 변경을 분리해 검증한다.

## 검증 입력과 결과

| 항목 | 로컬 검증 결과 |
| --- | --- |
| Rust | 테스트 매니페스트 준비 후 2,904개 소스·48/48개 대상 확인. 공개 글꼴 5개만 노출한 환경에서 `cargo nextest run --locked --cargo-profile release-test`로 suite 003·004·009·010·011·022의 #10403·#9146·#7189·#7442·table_path_ops를 선택했다. 60건 통과, 그중 신규 10건. 필터 제외 2,206건. |
| Studio | `tsc --noEmit`, 전체 2,998건, 집중 20건, `table-handle-resize-issue10403.test.mjs` 통과. Chrome에서 확대·축소, 축 제한, Esc, 실행 취소, 작은 이동과 보호 조건을 별도로 확인했다. [실제 드래그 15건](../assets/pr10518/drag.tsv) |
| 엔진 | [Native 호출 12건](../assets/pr10518/engine.tsv)과 최적화 WASM 14건에서 HWP·HWPX 각각 두 차례 저장과 재열기를 확인했다. 잘못 변경된 값도 저장된다. 표 좌표·텍스트 전체의 동일성을 의미하지 않는다. |
| 독립 저장본 | [이슈 첨부](https://github.com/user-attachments/files/36411386/table-handle-samples.zip) SHA-256 `96717414be1cfbbbda8e14af4fadf65c84c275b6cf41fe8e020cd98a102ddb17`. 견본 A·C·D·M은 제출 파일과 바이트가 같다. [한컴 2022의 크기 변경 12건](../assets/pr10518/paired.tsv)에서 같은 명령을 실행해 저장한 결과를 비교했다. 직접 조절한 표 크기는 모두 같고 셀 폭·높이 오차는 최대 2 HWPUNIT다. D의 3단계 안쪽 확대 시 바깥 두 표의 높이는 각각 1 작았다. 위치 이동인 A_nw는 이 비교에서 제외했다. |
| 빌드 | 검토 후보의 `wasm-pack 0.15.2` release 빌드 426.343초. Chrome 로딩 SHA-256 `3e9a4e6c2c8584e95d5329eb5230f36465be275841e941492c22c572ab72ae57`. 기준 Studio WASM은 `341870521c29203eade2675af4f07893603f6780791bd710654a32863b78f657`. |

## 원 기여의 시각 증적과 남은 차이

검증 입력 커밋 확인은 원 PR과 검토 자료를 구분했다. [입력과 Print 영수증](../assets/pr10518/inputs.tsv)의 원본 7개는 원 커밋에서 꺼낸 파일과 일치한다. [추가 대조 자료](../assets/pr10518/controls.tsv)와 인쇄용 입력·기준 PDF는 로컬 검토 기록에 보존했다. [저장 제품 정보](../assets/pr10518/saved-with.tsv)는 15개 모두 한컴 2022로 표시된다. 이 중 rhwp로 편집한 파일은 원본 메타데이터를 유지하므로 생성 출처는 이 표시와 구분했다. 표본과 여기서 만든 대조본은 같은 한컴 2020 11.0.0.9172에서 `Hancom PDF`로 인쇄했다. MCP 클라이언트 0.10.0, `--engine 2020`, 한 면에 한 쪽, 인쇄 방식 0을 사용했다. 15건 모두 요청·상태 엔진, 서버와 수신 파일의 바이트 수·SHA-256, PDF 정보와 한 쪽 출력을 대조했다.

[인쇄 전](../assets/pr10518/before-print.png) · [인쇄 후](../assets/pr10518/after-print.png) · [인쇄본 간 비교](../assets/pr10518/print-diff.tsv). A·B에서 보호값만 바꾼 대조본은 원본과 인쇄 결과가 같았다. 보호된 표를 Studio에서 끌어 저장한 뒤 다시 인쇄하면 표 외곽선과 후속 문단이 움직이고 각 15,535픽셀이 달랐다. M에서는 같은 크기 요청과 e·se 가로 이동 대조에서 인쇄 차이가 0픽셀이었다. 이 비교는 144dpi의 두 인쇄본 간 RGB 차이다. 한컴에서 사용자가 손잡이를 직접 조작한 결과는 기여자의 저장본으로만 대조했다.

[공통 입력 15개 전쪽 결과](../assets/pr10518/pages.tsv) · [빌드와 글꼴 공급 해시](../assets/pr10518/builds.tsv) · [세 출력의 직접 비교](../assets/pr10518/compare-crops.png). 두 소스에서 `cargo build --locked --profile release-test --features native-skia --lib --bin rhwp`로 Native를 빌드했다. Chromium 152.0.7946.0에서 최적화 WASM을 사용했다. `scripts/visual_sweep.py --silhouette-only --dpi 96 --compat 2022`에 `HANBatang.ttf`를 공급했다. Native 자동 웹폰트 보완까지 포함해 각 경로에서 두 빌드의 글꼴 순서와 파일 해시가 같다.

| 비교 범위 | Native Skia | 브라우저 WASM |
| --- | --- | --- |
| 원본 7쪽 | 두 빌드 모두 7/7쪽 100.00% | 두 빌드 모두 7/7쪽 100.00% |
| 보호 대조본 2쪽과 저장본 6쪽 | 두 빌드 모두 8/8쪽 100.00% | 두 빌드 모두 8/8쪽 100.00% |
| 동일 입력의 기준·후보 PNG 일치 | 15/15 | 15/15 |

지표는 색상 경계 보정 전 2px `silhouette_raw_match_percent`다. 하락·쪽수 차이·누락은 없었다. 그림의 첫 두 행에서 보호한 A의 폭과 높이가 늘면서 뒤 문단이 내려간 위치가 세 출력에서 일치한다. 마지막 행에서 병합한 셀의 두 줄과 아래 괘선도 같은 위치에 있다. 같은 저장 파일을 여는 경로를 비교한 결과라서 원치 않은 편집 동작과 실행 취소 기록은 별도 검사로 판단했다.

최초 검토 때는 두 결함이 남아 전체 Rust 회귀, 배포 검사, 편람 383쪽과 정본 보호 전쪽 검증을 보류했다. 이후 [보완 계획](pr_10518_review_impl.md)에 따라 검사를 진행하고 회귀 파일 첫머리에 측정 근거를 보완했다. 수용 PR 본문에 검증 입력의 커밋 고정 링크를 넣었다.

## Merge 후 contributor PR comment 계획

[원 PR](https://github.com/edwardkim/rhwp/pull/10518)에 오른쪽·아래·오른쪽 아래 손잡이와 중첩 표 처리에 대한 감사 인사를 전한다. [병합 커밋](https://github.com/edwardkim/rhwp/commit/11a7422a49fb81b328bb68c41501e167b6873a07)에 원 기여를 보존했다. [엔진](https://github.com/edwardkim/rhwp/commit/fd630cf5c09f247e3629dfac1b77e8c338ba5a26)과 [Studio](https://github.com/edwardkim/rhwp/commit/40500ff67086885f5f3cdebcf8c6e695a9c77c13)에서 보호된 표의 조절과 가로 변경 시 첫 행의 저장 높이가 332 HWPUNIT 늘어나는 문제를 해결했다. 실제 드래그·실행 취소와 두 형식 재열기를 인쇄 대조와 구분해 설명한다.

[Visual Sweep 절차](https://github.com/edwardkim/rhwp/blob/devel/mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라 [공개 입력별 1쪽 수치·그림](../assets/pr10518/corrected/merged/README.md)을 연결한다. 원본 7개, 한컴 저장본 12개와 보완 대조본 2개에서 Native와 브라우저 WASM 각각 자동 검토 후보 0/21쪽이다. 아래 네 결과는 병합 커밋의 실제 그림과 SHA-256이 같다.

| 1쪽 대조본 | 출력 | pixel match | visual_accuracy_proxy_percent | 2px 실루엣 |
| --- | --- | ---: | ---: | ---: |
| A 크기 보호 | Native | 99.49083% | 31.57339% | 100.00% |
| A 크기 보호 | WASM | 99.49375% | 31.95534% | 100.00% |
| M 가로만 변경 | Native | 99.47097% | 36.83152% | 100.00% |
| M 가로만 변경 | WASM | 99.47141% | 36.93585% | 100.00% |

내용 픽셀 중심의 자동 보조값으로 사람의 판정 정확도를 추정하지 않는다. 표의 가는 선과 글자의 픽셀 차이는 남아 있다. 인쇄본과 확대 대조한 표 외곽·첫 행·뒤 문단의 위치와 [실제 편집 기록](../assets/pr10518/corrected/drag.tsv)을 함께 확인했다. [이슈](https://github.com/edwardkim/rhwp/issues/10403)에는 완료된 동작과 두 대조본을 게시한다.
