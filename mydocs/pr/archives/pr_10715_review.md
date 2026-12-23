# PR #10715 셀프 리뷰 — 기존 차트 종류 변환

## 최종 판정

**승인.** 기존 묶은 세로 막대형·묶은 가로 막대형·일반 꺾은선형 간 여섯 방향의 변환을 검토했다. 한컴에서 직접 변환한 결과와 재인쇄가 일치했고, 값과 종류를 동시에 편집한 뒤 한 번의 실행 취소로 복원됐다. 표시 차이에 대한 수용은 아래에 명시한 이번 PR의 대조 결과에만 적용한다.

## 접수 정보

- 2026-12-24, [PR #10715](https://github.com/edwardkim/rhwp/pull/10715), 작성자 `edwardkim`의 셀프 리뷰. 별도 리뷰어를 지정하지 않았다.
- [#10687](https://github.com/edwardkim/rhwp/issues/10687)은 [#3683](https://github.com/edwardkim/rhwp/issues/3683)의 B3에 해당한다. 두 이슈는 참조로 연결했다. 신규 차트 삽입과 외부 프로그램의 OLE 미리보기 갱신은 이 변경에 포함하지 않았다.
- 코드 후보 `444018e4d5b3599134fc2004826694c5d102d4be`와 CI 당시 `devel` 기준 `0d63fd44d16d7977f59ab03b18a85774f50af4d9`을 확인했다. 검토 중 병합된 [#10716](https://github.com/edwardkim/rhwp/pull/10716)의 변경 21개는 모두 문서와 검증 자료다. 새 기준 `a4f4bbe52573eade17780b6430700afe21616e5f`과 코드 후보의 병합 시뮬레이션도 충돌 없이 끝났다.

## 변경과 검토 범위

1. [변환기](../../../src/document_core/commands/object_ops/chart/conversion.rs)는 도표 한 개, 두 축의 교차 참조, 계열별 서식을 검사한다. 막대 방향과 축 위치를 함께 바꾸고 변환 뒤 XML을 다시 읽는다. 복합 차트·지원하지 않는 표식·별도 간격은 변환을 거부한다.
2. [편집 명령](../../../src/document_core/commands/object_ops/chart.rs)은 HWP의 중첩 OLE와 HWPX의 차트 파트를 각각 패치한다. 재포장과 슬롯 확보 가능 여부를 쓰기 전에 검사한다. 복사본이 공유하는 차트 파트와 대체 OLE를 분리하므로 원래 차트까지 바뀌지 않는다.
3. [Studio 대화상자](../../../rhwp-studio/src/ui/chart-data-dialog.ts)는 저장 직전 주소와 내용을 다시 확인한다. 순번만 이동한 경우 새 순번을 사용하고, 내용이 달라졌으면 덮어쓰지 않는다. 지원하는 대상에만 종류 선택을 표시한다.
4. [그리기](../../../crates/rhwp-ooxml-chart/src/renderer.rs)는 그래프와 범례에서 같은 계열 표식 조건을 사용한다. 도표 전체의 표식 설정이 켜져도 계열의 명시적인 `symbol=none`을 따른다. 본문 줄, 표, 쪽 나눔 계산은 변경하지 않았다.

## 검증 입력과 결과

- [실행 기록](../../report/task_m100_10687_report.md)과 [최종 빌드의 입력·결과 대조](../../working/task_m100_10687_stage9.md)를 확인했다. `cargo nextest run --locked --cargo-profile release-test --tests`에서 15,925건 통과·43건 제외, [Native Skia](../../report/assets/issue10687/skia.tsv) 4,259건 통과·11건 무시. [차트 회귀 5건](../../../tests/cases/issue_10687_chart_conversion.rs)은 종류·값·재열기·참조와 표식 관계를 검사한다.
- Studio 타입 검사와 `npm run build` 성공, `npm test` 3,057건 통과. Chrome에서 한·영 화면과 언어 전환, 취소·실행 취소·다시 실행을 포함한 14개 시나리오를 통과했다.
- [한컴 2020 인쇄·저장 비교](../../working/task_m100_10687_stage5.md)에서 HWP·HWPX 36건의 재인쇄 결과가 한컴 직접 변환본과 144dpi RGB 기준 0픽셀 차이였다. [변환본](../../working/assets/issue10687/submission/inputs/)과 [한컴 인쇄본](../../../pdf/issue10687/)을 연결해 확인했다.
- 코드 후보의 [CI와 필수 Build & Test](https://github.com/edwardkim/rhwp/actions/runs/51364212648), [Adapter](https://github.com/edwardkim/rhwp/actions/runs/51364212639), [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/51364212710), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/51364212708), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51364212714)이 성공했다. CodeQL은 Rust와 JavaScript·TypeScript를 분석했다. 선택되지 않은 Python과 Actions 구성에 대한 별도 집계는 중립이었다.
- [정책 감사의 첫 실행](https://github.com/edwardkim/rhwp/actions/runs/51364212266)은 시작에 실패했다. [후속 감사](https://github.com/edwardkim/rhwp/actions/runs/51372121977)와 같은 코드 SHA의 `CI Impact Policy` 상태는 성공이었다. 기록 커밋의 필수 검사 및 실제 재사용 판정, 최신 기준과의 병합 가능 여부는 병합 직전에 다시 확인한다. 작업지시자는 CI 성공 후 셀프 리뷰와 일반 병합을 승인했다.

## 시각 증적과 남은 차이

- [차트 전쪽 비교](../../working/assets/issue10687/submission/chart-check.tsv)에서 변환본 12개와 대조군 10개는 각각 한 쪽이다. Native와 브라우저 WASM 모두 변환본 12개가 같은 형식의 목표 종류 원본과 점수·PNG가 같았다. 90% 미만이나 누락은 없었다.
- [확대 그림](../../working/assets/issue10687/bar-line.png)과 [표식 대조군](../../working/assets/issue10687/markers-original.png)에서 세 계열, 범례와 축 레이블을 확인했다. 꺾은선으로 바꾼 네 파일은 같은 파일을 이전 렌더러로 열었을 때보다 한컴 대비 실루엣 일치율이 Native 97.90%에서 97.85%, WASM 98.07%에서 97.99%로 내려갔다. [변경 픽셀](../../working/assets/issue10687/submission/marker-delta.tsv)은 한컴에는 없는 점 12개와 범례 기호 3개 영역에만 있었다. 그 밖의 차이는 0픽셀이었다. 표식 대조군의 최저는 96.70%·96.89%였다. 원본과 같은 그래프 폭·축 레이블 위치·표식 크기 차이만 수용했다.
- [보호 문서 24종](../../working/assets/issue10687/submission/page-check.tsv)은 각 2,632쪽의 점수와 PNG가 기준판과 전부 같았다. [기존 하한 미달](../../working/assets/issue10687/protected-pages.tsv) Native 431쪽·WASM 210쪽과 농업직업교육 보고서 양쪽에 동일하게 공급한 `MunhwaGothicStd-Regular.otf`만 한정 수용했다. 전역 하한과 글꼴 정책은 유지했다.

## Merge 후 contributor PR comment 계획

작성자 본인의 PR이다. 별도 결과 게시가 승인되면 [게시 절차](../../manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라 병합 커밋과 CI 링크를 함께 제공한다.

- 가로 막대에서 꺾은선으로 변환한 HWPX 1쪽의 [Native 비교](../assets/pr10715/bar-line-native.png)와 [WASM 비교](../assets/pr10715/bar-line-wasm.png), [겹쳐 보기](../../working/assets/issue10687/submission/images/)를 사용한다. 두 경로의 `pixel_match`는 99.12299%·99.12052%, `visual_accuracy_proxy_percent`는 29.85276%·30.59001%다. 흰 배경을 포함한 값과 잉크 영역의 값은 위치 차이에 대한 민감도가 다르다. 실루엣 전용 검사는 구조 분석의 `flagged`를 집계하지 않았다. 이 쪽은 두 경로 모두 98% 미만이라 직접 판독했다.
- 병합 뒤 `devel`에서 자산을 확인하고 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/pr10715/bar-line-native.png`와 같은 경로의 `bar-line-wasm.png`를 사용한다. 게시 시 `--body-file`로 전달하고 API에서 본문과 이미지를 다시 확인한다.
