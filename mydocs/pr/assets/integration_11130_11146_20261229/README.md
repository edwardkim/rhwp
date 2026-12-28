# 문서 편집과 출력 통합 검증

기준 `7acbe9e8bfa7bffbaae3a022d18a38016ab0e3b1` 위에 착수 시점의 일반 PR 9건에서 고유 커밋 22개를 반영했다. 오래된 이슈 10건도 함께 검사했다. [체리픽 목록](picks.tsv)에서 `prior-11142`는 두 원 PR에 공통으로 들어 있던 선행 커밋 6개다. 선행 반영분을 다시 적용하지 않았다. [#11132](https://github.com/edwardkim/rhwp/pull/11132)의 첫 head 적용 뒤 갱신된 `83d78f35b5`와 대조해 기존 단 전환 처리를 보존했다.

Rust 최종 코드 `f03abe846985e78789bd5e01d53982329dcc611f`의 Native Skia와 새 WASM을 검사했다. [빌드 해시와 저장·재열기, 색상 검사](edit-and-color.json)에 실제 사용한 바이너리를 기록했다. macOS에서 `cargo build --locked -p rhwp-cli --bin rhwp --profile release-test --features native-skia`와 `scripts/wasm-pack-locked.sh --target web --out-dir <격리된 pkg> --no-opt`로 빌드했다. 후자는 로컬 대체 빌드이며 Docker 최적화 빌드는 이 기록의 검증 범위에 없다.

## 한컴 인쇄본 대조

[입력과 PDF, 조판 세대, 글꼴 공급 해시](inputs.json) · [전쪽 TSV](claims.tsv) · [그림 목록](panels.tsv) · [보조 지표와 이미지 해시](panel-metrics.tsv) · [기호·구조 검사](structure.tsv)

21개 비교 조건의 65쪽을 경로별로 검사했다. 130건 중 98% 미만은 0건이며 최저 98.88%다. 한컴 인쇄본에서 2px 이웃을 허용한 raw 실루엣을 소수 둘째 자리로 비교했다. 픽셀과 내용 픽셀 중심 자동 일치율은 보조 지표다. 후보 그림 65쌍을 저장했다. 전체 검사에서 구조·기호 후보는 0건이다. 기존 1쪽 문서가 2쪽으로 복원된 경우 기준판 2쪽은 비워 두었다.

| 구분 | 입력 | Native 최저 | WASM 최저 |
| --- | --- | ---: | ---: |
| [#11131](https://github.com/edwardkim/rhwp/pull/11131) | WMF의 XOR 띠와 투명 그림 | 98.88% | 98.88% |
| [#11132](https://github.com/edwardkim/rhwp/pull/11132) | 분할 표 뒤의 표, 두 단 칸과 개행 | 99.84% | 99.84% |
| [#11134](https://github.com/edwardkim/rhwp/pull/11134) | 가로 반전한 머리말의 글자 방향 | 100.00% | 100.00% |
| [#11137](https://github.com/edwardkim/rhwp/pull/11137) | 세 쪽 이상 이어진 표의 마지막 조각 | 99.36% | 99.37% |
| [#11140](https://github.com/edwardkim/rhwp/pull/11140) | 표를 삽입한 HWP 다시 열기 | 99.93% | 99.93% |
| [#11144](https://github.com/edwardkim/rhwp/pull/11144) | 겹친 첫 글자의 HWP 저장 | 100.00% | 100.00% |
| [#11145](https://github.com/edwardkim/rhwp/pull/11145) | 설치형 Native 기호 글꼴 | 99.93% | 99.89% |
| [#11146](https://github.com/edwardkim/rhwp/pull/11146) | 중첩 표 행 사이에서 나뉜 칸의 가운데 정렬 | 99.71% | 99.67% |
| [#5890](https://github.com/edwardkim/rhwp/issues/5890) | 연결선 이동과 원본 복원 | 100.00% | 100.00% |
| [#10797](https://github.com/edwardkim/rhwp/issues/10797) | 겹친 그림의 저장 순서 | 100.00% | 100.00% |
| [#10825](https://github.com/edwardkim/rhwp/issues/10825) | 그림 밝기·대비와 투명도 | 100.00% | 100.00% |
| [#10890](https://github.com/edwardkim/rhwp/issues/10890) | 구형 차트 정수 셀과 범례 | 99.98% | 100.00% |

원 PR 제출값보다 낮은 측정 30건을 포함해 88건을 별도 빌드한 원 PR과 같은 환경에서 다시 비교했다. 그중 88건이 원 PR 재측정과 픽셀까지 같았다. 재측정한 원 PR보다 낮은 쪽은 없었다. 제출 수치는 그대로 보존했다.

- [색조 검사](10825/tone.tsv)에서 그림 7·8번의 검은 표본이 RGB(197, 197, 197)인지 확인했다. [보정 전](10825/before-wasm-2020.png)과 [보정 후](10825/after-wasm-2020.png)를 구별했다.
- 겹친 그림은 실루엣과 별개로 앞뒤 색을 대조했다. 연결선은 원본 크기와 로컬 변환을 재저장 후 확인했다. 구형 차트는 정수 셀 20개와 직접 PDF의 범례와 축을 검사했다.
- [미주 첫 입력](9663/first-edit.json)과 [근호·위첨자](9663/equation-before-after.tsv)는 독립 측정이다. 미주 조판 재생 횟수는 10,649회에서 6,787회로 줄었다. 첫 입력 시 문서 전체를 재조판할 수 있는 조건은 남아 있다.

## 최신 devel의 분할 표 변경과 함께 검사한 결과

검증 중에 [#11154](https://github.com/edwardkim/rhwp/pull/11154)가 병합됐다. `1914278813`에서 분할 표의 수식·도형·그림·중첩 표 처리를 분리했다. 이 통합의 `table_partial.rs` 변경은 한 칸에 고정한 중첩 표가 행 경계에서 갈라질 때의 중앙 정렬 조건이다. 병합 결과에도 이 분기가 남았다.

기존 기준과 검증 브랜치의 이력을 유지하고 `git merge-tree --write-tree`로 만든 트리 `273341fe659f4d0641926cbee4a78bcf079f5a22`와 새 기준을 각각 빌드했다. [빌드 해시](merge-11154-build.json)와 [쪽별 출력](merge-11154.tsv)을 대조했다. 표 관련 6종에서 새 기준과 이전 기준을 비교한 66건, 통합 후보와 병합 결과를 비교한 130건은 모두 RGB가 같았다. 재열기 예제의 기존 1쪽 출력은 쪽수 불일치로 기록했다. 병합 결과의 두 경로에서 최저 98.88%를 유지했다. 다음 절의 보호문서 전쪽 및 전체 회귀는 통합 후보를 대상으로 실행했다.

## 보호문서와 기준 파일

[24종 5,264건](protected.tsv) · [실행 조건](protected.json) · [추가 PDF 16개 검사](pdf-delta.tsv)

최저 98.81%, 공식 하한 미달 0건, 공식 하한 초과 0건이다. 로컬 기준은 앞선 검증과 코드 및 입력 조건이 같은 출력을 재사용했다. 후보는 두 경로 모두 전쪽을 다시 출력했다. 편람 HWP·HWPX를 포함했고 중복 검사하지 않았다. sample10 WASM에서는 연결 그림 3개를 공급했다. 기여자 공통 검사 8건도 통과했다. 보호 하한은 변경하지 않았다.

[50 MiB 이상 PDF 로컬 보관 규칙](../../../manual/pr_review/visual_fixture_evidence.md#원본-fixture와-기준-pdf-보존)을 적용했다. 중간 커밋을 포함한 추가 PDF 16개의 최대 크기는 856,971바이트다. 한컴 2020·2024와 Hancom PDF 정보를 확인했고 대용량 PDF나 LFS 포인터를 추가하지 않았다. 저장소 전체 검사는 로컬에 Finder 메타데이터만 남은 `pdf-large/` 경로와 기존 `pdf/issue8371/hwp3-sample10-2020.pdf`(96,185,197바이트)를 지적했다. 전자는 두 Git 트리에 없고 후자는 두 트리에서 동일한 기존 blob이다. 이번 변경분의 검사와 저장소 전체 검사 결과를 구분한다.

## 제품 경로와 회귀

- 집중 회귀 151건 통과, 16,468건 제외, 전체 회귀 16,576건 통과, 43건 제외입니다. 보호문서 24종의 두 경로 5,264건에서 같은 환경의 기준판보다 내려간 쪽은 없습니다. Native Skia 라이브러리 및 CI가 지정한 대상 21개와 문서 예제를 확인했다. 포맷과 기본·WASM·워크스페이스 Clippy, 워크스페이스 빌드, release 빌드·라이브러리 검사를 통과했다.
- Studio 보정 `4af8a0df90260a15c25c540b05547f610227ecac`에서 TypeScript와 렌더러 계약, CanvasKit 글꼴 검사 및 단위 검사 3,124건이 통과했고 2건은 제외됐다. 최종 WASM의 실제 응답 해시를 확인한 브라우저 조작 검사 6건이 통과했다.
- [Studio 화면별 요청과 선택](studio.json)에서 기준 canvas2d 23건 · canvaskit-compat 21건 · canvaskit-default 19건, 후보 canvas2d 28건 · canvaskit-compat 19건 · canvaskit-default 19건이다. 기준에 없던 삽입 표 2쪽을 후보에 추가했다. 기존에 오류 문구가 보인 구형 차트가 실제 SVG로 복원되면서 CanvasKit 기본·호환 모드의 직접 재생 제한에 걸려 두 요청 모두 Canvas2D로 전환된다. 전환된 실행은 CanvasKit 성공으로 세지 않았다. 과업지시서의 복합 SVG도 Canvas2D로 그린다. [실제 Studio 보정 전후, 인쇄 경로와 색상 측정](studio-images/README.md)에 차이를 기록했다. 주간계획은 [사각 숫자 복원](weekly-plan-studio/screens.tsv)을 확인했다.
- Linux Native 기호 글꼴은 일반 공급 경로를 격리해 검사했다. Windows에서는 표 칸 안 쪽 이동과 스크립트 호환성을 검사했다. 별도 측정의 조건과 한계는 [개별 분석](../../../tech/investigations/integration_11130_11146_20261229)과 원 PR별 검토 기록에 적었다.
