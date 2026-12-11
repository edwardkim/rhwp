# PR #10205 검토

**메인테이너 보정 후 수용.** 수용 PR #10218을 `devel`에 일반 병합했다. 병합 커밋은 `dee94b6fac7e862be1c18b29fd7842caba759d70`이며 원 기여 커밋을 포함한다. [수용 PR](https://github.com/edwardkim/rhwp/pull/10218) · [최종 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/48791497157)

- [원 PR #10205](https://github.com/edwardkim/rhwp/pull/10205), 제출 커밋 `18928f2b8a89aa7730d9d4ca12e79615eeb15c2b`, 검토 기준 `devel` `407c10cf24e1c5c27d73860335f50e43fb9307c3`. 원 커밋의 [필수 CI](https://github.com/edwardkim/rhwp/actions/runs/48731582035)와 Native Skia, CodeQL, Canvas visual diff, Adapter, Proptest가 통과했다.
- 리뷰어가 미지정이라 `edwardkim`으로 지정하고 API로 재확인했다. #10158과 개별 병합 시뮬레이션을 한 뒤 공용 로컬 검증 트리 `d1f78198273b29c3d86083965a222e1a51dbcf97`을 사용했다. 표 경계 옮기기 API는 #10205에 있다.
- 검토 중 #10184·#10194·#10193이 반영된 `devel` `af9bb75266a29ad1ff25df6cedf2931533035d56`을 가져왔다. 원 제출 커밋의 병합 시뮬레이션도 통과했으며 트리는 `36f9a1d141b79562476ad1354272b758ae4acdd4`다. 인쇄 재현의 출처는 위의 로컬 검증 트리다.
- [#9146](https://github.com/edwardkim/rhwp/issues/9146)은 이미 종료됐다. 이 PR의 범위는 Native/WASM의 표 경계 이동 API이며, Studio 단축키 연결은 후속 범위다.

## 확인한 동작

저장소의 공개 글꼴 5개만 노출한 환경에서 표 경계 이동 회귀 8건과 기존 중첩 표 분할·합치기 8건을 통과했다. HWP와 HWPX에서 각각 두 차례 저장·재열기를 검사했다. 일반 3×3 표의 너비 이동과 중첩 표의 경계 이동은 한컴 저장본과 격자·표 크기가 같다.

한컴 2022가 저장한 기준 문서와 rhwp 편집 저장본을 Windows 한컴 2020 `11.0.0.9172`의 `Hancom PDF` 프린터에서 인쇄했다. MCP의 `pdf_print_method=0`과 `pdf_output_mode=hancom2020_pdf_driver_one_up`을 확인했다. 일반 표, 병합 셀 표, 중첩 표, 70행 표의 편집 뒤 Native 출력 5쪽은 96dpi raw 실루엣 100.00%였다. 확대 대조와 저장 격자 검사에서는 다음 차이가 확인됐다.

## 병합 셀에 남은 차이

1. [`edge_merged.hwpx`](../../../tests/fixtures/issue_9146/edge_merged.hwpx)를 열고 B2를 셀 블록으로 지정한다. 한컴에서 `Shift+↑`를 한 번 누른 [대조 저장본](../../../tests/fixtures/issue_9146/edge_hancom2022_merged_merged_big_f5_s_u.hwpx)을 사용한다.
2. rhwp에서 `moveTableCellEdge(0, 1, 0, 3, 1, 2, "height", -283)`을 호출한다. 편집한 문서를 HWP와 HWPX로 각각 두 번 저장하고 다시 열었다.
3. 표 전체 높이 3946 HWPUNIT와 B2의 1282 HWPUNIT는 양쪽에서 같다. 한컴은 3행으로, rhwp는 4행으로 저장한다. B4/C4는 각각 1382와 1349 HWPUNIT다.
4. 두 저장본을 같은 프린터로 인쇄하면 한컴에서 일직선인 셋째 행 위쪽 괘선이 rhwp 저장본에서 왼쪽 셀과 오른쪽 셀 사이에서 어긋난다. 왼쪽 셀의 `m나`와 `m바`도 각각 0.599345pt 아래에 있다. HWP와 HWPX 재인쇄에서 각각 709개 RGB 픽셀이 달랐다.

높이 이동은 `drawn_row_bounds`의 기존 측정 결과를 사용한다. 그 결과를 `plan_cell_edge_move`에서 셀 내용 높이로 제한한 뒤 `regrid_rows_from_heights`가 경계·행 소속과 선택된 셀의 선언 높이를 바꾼다. 한컴이 합친 칸만 지나는 행에 배정한 남는 높이는 기존 rhwp 측정에서 다른 행으로 분배된다. 새 API가 그 배치를 저장 격자로 기록하면서 편집한 범위 밖에서도 괘선과 글자 위치가 바뀐다. 2px 이웃을 허용하는 raw 실루엣 수치와 별도로 이 차이를 판정했다.

70행 표는 선언 높이가 62818에서 89740 HWPUNIT로 바뀌었다. 이번 표본은 한컴 편집본과 rhwp 편집 HWPX의 한컴 재인쇄가 두 쪽 모두 픽셀 단위로 같다. 이 표본에서는 선언값 차이로 인한 쪽수나 내용 이동이 관찰되지 않았다.

## 메인테이너 보완과 Native 재검증

작업지시자가 로컬 보완을 승인했다. [보완 계획](pr_10205_review_impl.md)에 따라 원 PR을 `af9bb75266`에 합친 뒤, 측정과 미측정 전체 표 배치에서 같은 행 높이 계산을 사용하는 커밋 `6fb80e7792`를 추가했다. 엇갈린 병합 칸이 위·아래 경계를 정한 유일한 미확정 행은 기존 줄·여백 높이에 전체 표의 절대 높이 차이를 더한 결과로 결정한다. 편집 명령은 이 행 경계로 이동 가능 거리와 저장 격자를 계산한다.

| 확인 항목 | 원 제출본 | 보완본 | 독립 한컴 저장본 |
| --- | ---: | ---: | ---: |
| HWP·HWPX 두 번째 저장의 행 수 | 4 | 3 | 3 |
| 아래 B4·C4 셀 높이(HWPUNIT) | 1349 | 1382 | 1382 |
| 표 전체 높이(HWPUNIT) | 3946 | 3946 | 3946 |
| 같은 한컴 2020에서 재인쇄한 96dpi 차이 픽셀(각 형식) | 709 | 0 | 0 |

보완본의 두 저장 형식에서 행·열 주소와 병합 폭, 각 셀의 너비·높이·텍스트가 대조 저장본과 일치한다. 두 재인쇄 PDF는 288dpi에서도 차이 픽셀 0개이며, 추출한 문자와 글자 경계 좌표가 같다. 보완본 Native 직접 출력은 병합 셀 원본과 두 저장 형식, 일반 표, 중첩 표 안팎, 70행 표의 전 8쪽이 96dpi raw 실루엣 100.00%다. 표 경계 이동 8건, 병합 행 이어받기 2건, 기존 중첩 표 분할·합치기 8건이 통과했다.

Native 검증 결과는 `output/pr-review/anthem82-20261211/current-10205/`의 `native-grid.tsv`, `native-visual/summary.json`, `reprint/pixel-compare.tsv`에 있다.

## fresh WASM 재검증

현재 보완 소스를 Rust에서 다시 컴파일하고 `wasm-opt`까지 완료했다. 브라우저가 이 패키지로 일반·70행·병합·중첩 표의 경계 이동 7개를 실행하고 각각 HWP·HWPX로 두 번 저장했다. 14개 결과의 표 격자, 셀 크기와 내용이 한컴 저장본과 일치했다. 70행 표는 위에서 확인한 표 선언 높이 차이를 비교에서 제외했다. 병합 표의 3행 저장본과 두 너비 이동 대조군을 포함한 브라우저 직접 출력 전 10쪽은 한컴 Print 대비 96dpi raw 실루엣 100.00%였다. [전쪽 측정] · [Native 확대 비교] · [WASM 확대 비교]

기존 병합 행 회귀를 두 저장 형식의 첫 저장본과 두 번째 저장본에서 한컴의 전체 격자와 비교하도록 강화했다.

## 최종 후보와 최신 devel 대조

- 검증 기준은 `upstream/devel` `ec06d8429c29ad027a1cefbf8fa3752b5a491a23`이고, 생산 소스는 `50978b830869ccdecb55c9b6772db448d1d8ea9d`다. 원 기여 `18928f2b8a89aa7730d9d4ca12e79615eeb15c2b`를 조상 커밋으로 보존했다. 기준의 병합 시뮬레이션과 로컬 후보 트리가 같다.
- 기준 Native·WASM은 #10158의 병합 검증에 사용한 소스 `18bd13d173af16c28e41bf1dff0ba726ca16e788`에서 빌드했다. 그 트리는 실제 병합 커밋 `b1a0459026f1e5e386f1948e5b97a41c05dec2e4`과 같고, 이후 `ec06d8429c`까지는 검토·인쇄 기록만 추가됐다.
- 최종 Native 실행 파일 SHA-256은 `819c3180699f70fcaba215bce43b7c48a90e5c1c9d50f8f4eb3a4617d38de3ad`, 새로 최적화한 WASM은 `9343596157a9d36b2b76e4d03cc44d5f9c2c376634484d733674562e587caf9b`다.
- 집중 회귀 37건과 `release-test` 전체 14,953건이 통과했다. 전체 검사의 skip은 45건이었다. CI의 Native Skia 라이브러리와 통합 모듈 21개에서 4,255건이 통과했고 라이브러리 ignore는 12건이었다.
- 포맷·Native/WASM32/workspace Clippy·workspace 빌드와 테스트 집계 매니페스트 검사를 통과했다. WASM 바인딩 계약 5건, Rust suite manifest 계약 24건, Studio 집중 검사 13건도 통과했다.
- 기준에 들어온 [#10158](https://github.com/edwardkim/rhwp/pull/10158)의 수식·새 번호·중첩 셀 단 나누기를 실제 Studio에서 다시 실행했다. HWPX 저장 결과 3개는 #10158 병합 검증본과 바이트 단위로 같다. [#10194](https://github.com/edwardkim/rhwp/pull/10194)의 표 셀 배경 그림은 최종 Native 집중 검사에서 유지됐다.

최종 후보의 병합 셀 HWP·HWPX 저장본은 각각 독립 재인쇄에 사용한 파일과 바이트 단위로 같다. 글자처럼 취급한 표와 빈 서식에도 실제 브라우저 경계 이동을 실행했다. 두 차례 저장·재열기 후 두 형식 모두 한컴 저장본과 표 격자, 칸 크기, 문단 수·내용이 같다. 빈 서식은 7개 칸의 41개 문단을 보존했다.

한컴 Print와 대조한 최종 Native 12쪽·fresh WASM 14쪽의 raw 실루엣 일치율은 모두 100.00%다. 이 범위에는 빈 서식의 양 형식 4개 출력이 포함된다. 빈 서식의 편집 결과는 저장 구조로 판정했다. [TSV 원본 목록] · [전쪽 측정] · [표본별 비교]

### 정본 보호

정본 `final.tsv`의 SHA-256은 `db73d2a0ef0535ee68cb169d99314687166c2edd04c715edd75646d30c377eca`다. 공급 매니페스트 SHA-256은 `dfec350cb2dd7ec5eedda874468bf3ff6f93e1deb31ba72071936f49d0113fdf`다. 최신 `devel`과 후보를 같은 입력·독립 Print PDF·DPI·조판 세대·글꼴 공급 순서에서 실행했다.

| 검증 범위 | 대조 쪽수 | 기존 정본 하한 미달 | 두 빌드의 최저 일치율 |
| --- | ---: | ---: | ---: |
| 지정 글꼴 · Native | 2,023 | 223 | 92.40% |
| 지정 글꼴 · fresh WASM | 2,023 | 27 | 92.57% |
| 농업직업교육 보고서 · Native | 609 | 235 | 92.67% |
| 농업직업교육 보고서 · fresh WASM | 609 | 203 | 92.55% |

농업직업교육 보고서의 지정 `MG.TTF`(`7a91c5c5bca026d7a8c4889622e9693ab95faa85794875b3b6c9d4d4a8377ffd`)는 확보하지 못했다. 설치본 `MG.TTF`(`d84a02bf8ff71ba66d3ed51683bebd78b205bcd635c81073fdfa5abddc1951c4`)를 Native에 공급했다. Chrome에서 설치본 적재가 거절되어 WASM에는 `MunhwaGothicStd-Regular.otf`(`2a21cc8f1ec413efbdc5dfbc792724d14bc9345b8ab3e6e39de903ff68de9c62`)를 공급했다. 작업지시자가 backend별 두 빌드의 전쪽 점수와 PNG가 같을 때에 한해 이번 검증에 허용했다.

보호 문서 24종의 Native·fresh WASM 5,264쪽 모두 최신 `devel`과 후보의 점수 및 PNG SHA-256이 같다. 새 하락·누락은 0쪽이다. 정본 하한 미달 688쪽은 두 빌드에 동일한 기존 차이로 기록했다. 대체 글꼴을 공급한 농업직업교육 보고서도 두 backend 각각의 609쪽이 일치해 작업지시자의 이번 검증 조건을 충족했다.

행정업무운영 편람 HWPX의 Native 383쪽은 두 빌드가 같고 최저 일치율 99.97%였다. [보호 전쪽 대조]

## 병합 후 기여자 안내 계획

원 기여의 경계 이동 API와 합친 셀의 인쇄·저장 보정을 각각 기록한다. 병합한 커밋에 고정된 표본별 비교 그림과 Native·WASM TSV를 원 PR에 연결한다. 70행 표의 기존 저장 높이 차이와 두 쪽의 한컴 인쇄 보존을 함께 설명한다. #9146의 종료 상태를 확인하고 검토 기록을 보존한다.

[TSV 원본 목록]: ../assets/pr10205/silhouette-files.tsv
[표본별 비교]: ../assets/pr10205/comparisons
[보호 전쪽 대조]: ../assets/pr10205/protected-page-comparison.tsv
[전쪽 측정]: ../assets/pr10205/merged-page-metrics.tsv
[Native 확대 비교]: ../assets/pr10205/merged-edited-native.png
[WASM 확대 비교]: ../assets/pr10205/merged-edited-wasm.png
