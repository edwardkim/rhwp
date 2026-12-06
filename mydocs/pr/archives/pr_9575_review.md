# PR #9575 검토 — #7445 하위 이슈 5건

## 최종 판정

**승인.** 제출 소스의 전체 CI, 최소 글꼴 환경의 회귀, Native·WASM 전쪽 비교를 완료했습니다. 이 기록을 포함한 최종 head의 필수 검사와 실제 CI 재사용 판정을 확인한 뒤 병합합니다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR·작성자·base | [#9575](https://github.com/edwardkim/rhwp/pull/9575) · `jangster77` · `devel` |
| 검증 기준 | `80d3dc3d3aea10b402c917de73eb306bee9fda6d` |
| 제출 head | `33b9015a7514f36de7e2b445839d7db50f685a9d` |
| 출력 소스와 회귀 실행 head | 출력 `5e1a5bfb713306d2bbc0ff1a9d0ee167e5bd1ec9` · 전체 회귀 `dcd23d2a1192136fbdb7a0d06ed934687ee49b59` |
| 관련 이슈 | #7445의 실제 하위 이슈 #8044, #8046, #8047, #8048, #8230 |
| 작성 시점 | 작성자 self-review · Open · `MERGEABLE` / `CLEAN` · 제출 head CI 성공 |

## 변경과 조판 검토

- #8044는 원본 범례의 글꼴과 전진 폭으로 행을 구성하고, 플롯 예약과 범례 그리기에서 같은 행을 사용합니다. PrEP 26·27쪽의 제목과 범례 위치가 개선됐고 계열 색상은 유지됐습니다. [변경 쪽과 대조군](../assets/issue7445/subissue-completion/8044/)
- #8046은 수식 문법에서 누락된 피연산자와 구분자를 구별하며, 저장된 줄의 기준선과 수식 배치 결과를 함께 사용합니다. 259건의 제목과 수식 컨트롤의 쪽 소속, 순서, 53쪽에서 54쪽으로 이어지는 경계를 검사했습니다. [66쪽 비교](../assets/issue7445/subissue-completion/8046/)
- #8047은 한컴 2020 `11.0.0.9172`의 1-up 인쇄에서 확인한 정상 WMF·EMF 대조군으로 도형 6건과 빈 영역 3건을 검사합니다. #8048은 한컴 2024 `13.0.0.4225`에서 저장된 넓은 셀과 좁은 셀의 줄 소속을 확인합니다. [벡터 인쇄 증거](../assets/issue7445/metafile-primitives-8047/manifest.json) · [저장 도형 증거](../assets/issue7445/stored-nested-shapes-8048/manifest.json)
- #8230은 바깥 셀의 첫 저장 상자가 소유한 자식 행 범위와 정렬 여백을 조각 예약 및 실제 위치에 적용합니다. 위·가운데·아래 정렬을 비교해 첫 셀, 다음 쪽의 마지막 셀과 누름틀, 활성화 경로를 확인했습니다. 세 대조군은 한컴 2024 `13.0.0.4225` 1-up Print이며, 원본의 1-up Print는 `13.0.0.3901`입니다. [첫 프레임 계산](../../../src/renderer/layout/table_layout/stored_wrapper_opening_frame.rs) · [실행 결과](../assets/issue7445/subissue-completion/8230/) · [원본 Print 기록](../assets/issue_8230/clickhere_split_wrapper/README.md)
- 기존 #6624는 제목 줄과 프레임·플롯의 배치 관계를 검사하도록 보정했습니다. 이전 비교 PDF의 파일명은 기록에 유지했습니다. 동일 OOXML을 담은 스크립트 없는 HWPX 대조군을 한컴 2024 1-up으로 다시 인쇄했으며, 대조군에서 Native 99.57% → 99.69%, WASM 98.71% → 99.00%입니다. [원 해결 PR의 검토](pr_6626_review.md) · [Print 영수증과 대조군](../assets/issue7445/subissue-completion/8044/6624/print-2024/)

## 검증 입력과 결과

- `cargo fmt --all -- --check`, Native·WASM Clippy, workspace all-targets Clippy와 테스트 등록 검사를 통과했습니다. #6624 집중 검사 15건과 `cargo nextest run --locked --cargo-profile release-test --target-dir target/pr-review --tests --test-threads 12 --no-fail-fast`의 14,309건이 통과했습니다. Native Skia 라이브러리 4,036건과 CI 통합 모듈 21개의 194건을 확인했습니다.
- `scripts/wasm-pack-locked.sh --target web`으로 빌드한 최적화 WASM Canvas와 Native Skia에서 `scripts/visual_sweep.py --silhouette-only --dpi 96` Print 경로를 실행했습니다. 입력 12개와 독립 한컴 Print의 쪽수가 일치했고 두 출력의 각 224쪽이 모두 90% 이상입니다. 기준·후보의 동일 조건 448쪽 비교에서 90쪽이 개선됐고 358쪽은 같았습니다. 기준의 90% 미만 25쪽은 모두 하한을 충족했습니다. 원본·PDF·실행 파일·글꼴 공급의 해시와 기준 TSV를 보존했습니다. [원본·후보 TSV와 확대 이미지](../assets/issue7445/subissue-completion/README.md) · [기준 대비 페이지별 비교](../assets/issue7445/subissue-completion/devel-comparison/comparison.tsv) · [비교 조건](../assets/issue7445/subissue-completion/devel-comparison/manifest.json)
- 정본 보호 Native·WASM 46개 조건은 4,046쪽에서 174쪽 개선, 3,872쪽 유지로 통과했습니다. 편람 HWPX Native 383쪽의 최저값은 99.97%입니다. [정본 보호 비교](../assets/issue7445/subissue-completion/protected-comparison.tsv) · [편람 전쪽 결과](../assets/issue7445/subissue-completion/handbook-hwpx-native.tsv)
- 제출 head에서 Build & Test와 Native Skia, Render Diff, CodeQL, Adapter inter-diff, Proptest 및 CI Impact Policy를 확인했습니다. [CI 집계](https://github.com/edwardkim/rhwp/actions/runs/46194313726/job/141140684650) · [Native Skia](https://github.com/edwardkim/rhwp/actions/runs/46194313726/job/141132251729) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/46194313623) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/46194313674) · [Adapter](https://github.com/edwardkim/rhwp/actions/runs/46194313678) · [Proptest](https://github.com/edwardkim/rhwp/actions/runs/46194313666) · [CI 정책](https://github.com/edwardkim/rhwp/actions/runs/46194313596)

## 시각 증적과 남은 차이

PrEP 14쪽과 수식 WASM 56쪽의 기준·후보 PNG가 각각 동일합니다. PrEP의 글자 굵기와 벤젠 뒤 글자 배치 차이는 해당 위치의 기준에서 유지됐습니다. 개선 대상인 범례, 근호와 행렬, 벡터 도형, 저장 줄, 표 분할과 누름틀 위치는 독립 Print와 직접 대조했습니다. [전체 표와 대표 PNG](../assets/issue7445/subissue-completion/README.md)

## Merge 후 contributor PR comment 계획

최종 병합 SHA가 `upstream/devel`에 반영된 것을 확인합니다. 같은 SHA에서 본문 자료와 각 하위 이슈의 PNG 해시를 검증한 뒤 PR에 로컬 결과, 제출 CI, 기록 head의 재사용 판정과 병합 정보를 게시합니다. 하위 5건에 해당 PNG를 본문에 표시하고 해결 근거를 게시한 뒤 닫습니다. 부모의 98개 추적 항목과 95개 하위 이슈를 다시 확인하고 #7445를 닫습니다. [Visual Sweep과 GitHub 게시](../../manual/verification/visual_sweep_guide.md#github-merge-comment)
