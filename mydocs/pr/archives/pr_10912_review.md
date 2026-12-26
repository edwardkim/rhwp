# PR #10912 리뷰 — 표 분할과 문단 흐름, 칸 정렬·기호 대체 등 11건 통합

## 최종 판정

**승인** — 기여자 3명의 커밋 24개와 두 건의 보정을 통합한 코드 후보가 로컬 검증과 원격 검사를 통과했다. 이 기록을 포함한 최종 head에서 검사 재사용 근거·필수 검사·병합 가능 상태와 원 PR 11건의 변경 여부를 다시 확인한 뒤 병합한다.

## 접수 정보

- postmelee가 `devel`을 대상으로 연 [통합 PR #10912](https://github.com/edwardkim/rhwp/pull/10912)의 자체 검토다. 검토 시점에 Draft가 아니며 별도 리뷰어 지정 없이 `MERGEABLE`과 `CLEAN`을 확인했다.
- 로컬 기준은 `71afaa4498939f0fa84e8373457c0fe80152f6c0`, 마지막 코드 변경은 `6bdb7cfe106b5485a465dbd101f60f8c45e2b007`이다. 그 위에 기록만 추가한 [`21ae399ea5feeafbf3d924217877dad9915966c2`](https://github.com/edwardkim/rhwp/commit/21ae399ea5feeafbf3d924217877dad9915966c2)에서 전체 CI를 실행했다.
- 종료 대상은 [#10830](https://github.com/edwardkim/rhwp/issues/10830), [#10831](https://github.com/edwardkim/rhwp/issues/10831), [#10791](https://github.com/edwardkim/rhwp/issues/10791), [#10792](https://github.com/edwardkim/rhwp/issues/10792), [#10793](https://github.com/edwardkim/rhwp/issues/10793), [#10794](https://github.com/edwardkim/rhwp/issues/10794), [#10795](https://github.com/edwardkim/rhwp/issues/10795), [#10800](https://github.com/edwardkim/rhwp/issues/10800), [#10846](https://github.com/edwardkim/rhwp/issues/10846), [#10847](https://github.com/edwardkim/rhwp/issues/10847), [#10853](https://github.com/edwardkim/rhwp/issues/10853), [#10861](https://github.com/edwardkim/rhwp/issues/10861), [#10865](https://github.com/edwardkim/rhwp/issues/10865)이다. [#10384](https://github.com/edwardkim/rhwp/issues/10384)는 그림 오프셋만 반영해 참조로 남긴다.

## 원 PR별 변경과 검증

각 검토에 원본과 반영 커밋, 반례, 검증 범위와 인쇄 대조를 연결했다. 표의 검사 이름은 최소 글꼴 환경에서 통합 결과를 확인한 모듈이다.

| 검토 | 확인한 동작 | 회귀 모듈 |
| --- | --- | --- |
| [#10832](pr_10832_review.md) | 표 칸 오른쪽 정렬과 공개 글꼴의 기호 대체 | `right_aligned_cell_ideographic_tail` |
| [#10835](pr_10835_review.md) | 인라인 표가 있는 문단의 마지막 줄과 작은 글자의 기준선 | `issue_10830_inline_tables_in_rows` |
| [#10842](pr_10842_review.md) | 칸 자체 여백을 사용하는 분할 표의 높이 | `issue_10831_own_margin_fit_floor` |
| [#10843](pr_10843_review.md) | 쪽을 넘는 표의 저장 높이와 표 안의 캡션·글자 폭 | `issue_10791_inline_tables_split_cell` |
| [#10849](pr_10849_review.md) | 글자처럼 취급하는 표 앞뒤 상자의 저장 줄 위치 | `docs1158_float_boxes_around_inline_table` |
| [#10850](pr_10850_review.md) | 글 앞·뒤 표 아래의 빈 줄과 편집 위치 | `docs_1265_front_table_blank_lines` |
| [#10856](pr_10856_review.md) | 쪽 첫 줄 인라인 표의 저장 원점 | `issue_10853_reset_tac_origin_tolerance` |
| [#10860](pr_10860_review.md) | 같은 문단에 연결된 어울림 표의 독립 위치 | `issue_10846_square_tables_shared_paragraph` |
| [#10864](pr_10864_review.md) | 글 앞으로 배치된 인라인 표 다음 줄의 흐름 | `issue_10861_overlay_tac_own_next_line` |
| [#10866](pr_10866_review.md) | 칸 안 인라인 그림의 문단 기준 오프셋 | `issue_10384_cell_tac_square_picture_para_offset` |
| [#10867](pr_10867_review.md) | 도형 전용 줄의 끝과 후속 문단 간격 | `issue_10865_shape_line_floor_trailing_spacing` |

측정한 줄·표 조각의 점유 공간과 실제 배치의 원점이 일치하는지, 첫 조각과 마지막 조각에서 여백이 중복되지 않는지, 표 다음 본문과 편집 위치가 유지되는지 확인했다. #10835는 작은 글자 기준선 등을 다룬 후속 세 커밋까지 반영했다.

- #10850은 인쇄할 때 건너뛴 빈 줄에도 편집 위치가 필요해 `096dd467bb844a01a17c1d18eafbaedbc90f2c04`에서 저장 줄과 표 조각을 연결했다. 주 문서는 두 인쇄본과 같은 76쪽이며 [편집 위치 43건](../assets/layout11-20261226/cursor.tsv)을 확인했다.
- #10832는 공개 글꼴의 기호 슬롯을 마지막 코드 커밋에서 보정했다. 기여자의 후속 `f984d1bcfd6ee05a4066870471f83a4ff359d047`과 같은 규칙이다. 추가 검사 두 건은 원 커밋에 남기고 통합본에 대해 별도 실행해 통과했다. 원 PR의 체크아웃 시간 초과와 통합본의 CI 결과를 구분했다.

## 로컬 검증과 시각 증적

[명령·입력·전쪽 검증 기록](../assets/layout11-20261226/README.md)에 따라 nextest 16,169건 통과·43건 제외, Native Skia 통합 21개 모듈 220건 통과, Native·WASM Clippy와 빌드를 확인했다. 이후 [#10913](https://github.com/edwardkim/rhwp/pull/10913)을 포함한 `devel` `47a6145ad559459711e3823e2b4d4e84be4baec3`과의 병합 트리 `ea5bf52c3dc6b6ccf9f367808911381a633415fe`에서 `cargo nextest run --locked --cargo-profile release-test`로 위 모듈과 분할·이어받기·커서 등 5개 모듈을 추가 대조했다. 선택한 60건 모두 통과했다.

주 표본 Native·fresh WASM 각 315쪽에서 최저 98.20%였다. 제출값보다 낮은 310행을 포함해 원 head와 같은 조건에서 다시 측정한 1,112행은 출력이 같았다. 정본 보호 5,264행에 기준판 대비 하락은 없었다. 공식값 미달 286행은 같은 Mac의 기준판에서도 재현됐고 PNG가 같았다.

[#1891 대조](../assets/layout11-20261226/aligned-1891.tsv)는 기준판도 72쪽 대 70쪽이어서 이번 통합에서만 같은 내용인 출력 64쪽과 인쇄 63쪽을 비교했다. 공개 글꼴의 [기호 모양](../assets/layout11-20261226/symbol-review.tsv)은 49쪽 중 33쪽에서 RGB 차이가 줄고 16쪽에서 늘었다. 네모 글머리표가 작아지고 겹동그라미 안쪽 점이 커졌다. 편람 383쪽의 표시값 하락은 없다.

## 원격 검사

첫 시도는 Archive E의 체크아웃과 PDF 도구 설치가 시간 초과로 끝났다. 같은 SHA에서 [CI](https://github.com/edwardkim/rhwp/actions/runs/52002660451/attempts/2)와 [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/52002660402/attempts/2)를 재실행했다. Archive E는 3,276건 통과·11건 제외, [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/52002660451/job/160824343723)는 성공이다. [비교 요약](https://github.com/edwardkim/rhwp/pull/10912#issuecomment-8102429626)에서 Canvas 3/3쪽, 직접 PDF와 호환 PDF 3/3쪽, CanvasKit 8/8건이 통과했다. 공개 보호 문서 측정도 성공했다.

[CodeQL](https://github.com/edwardkim/rhwp/actions/runs/52002660472), [Adapter](https://github.com/edwardkim/rhwp/actions/runs/52002660480), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/52002660409)도 통과했다. 최초 취소로 실패했던 [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/52015713097)는 후속 실행에서 전체 검사 성공을 확인했다.

## Merge 후 contributor PR comment 계획

[Visual Sweep 정본](https://github.com/edwardkim/rhwp/blob/devel/mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment)와 [대표 39쪽의 수치 및 PNG 해시](../assets/layout11-20261226/closing/measures.tsv)를 개별 검토에 연결했다. 자동 후보 2건은 #10832의 표 제목과 단위로 실제 겹침은 없었다. 병합 SHA의 nextest 실행 시간 게시 결과를 확인하고 각 이슈와 원 PR에 해당 쪽의 이미지, 검토 근거와 남은 차이를 게시한다. 통합 PR에도 최종 검사와 게시 결과를 남긴다.
