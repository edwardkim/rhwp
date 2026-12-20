# PR #10434 리뷰 — 가운데 선과 이중 물결 밑줄·취소선 보존

## 최종 판정

**승인**. 작업지시자가 기존 차이의 한정 수용과 일반 병합, 후속 처리를 승인했다. 문서만 추가한 최종 커밋의 필수 검사와 병합 가능 상태를 다시 확인한 뒤 병합한다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR·작성자·base | [#10434](https://github.com/edwardkim/rhwp/pull/10434) / edwardkim / `devel` 기준 `11684e841d8009d31b2277f80c254c2fef1e34bf` |
| 제품 변경·검토 대상 | 제품 최종 `11601183d36b023047a12d1997a5515de4338cf2`, 검증 자료 포함 `124ed353d315faf5ee1236eab5de2761685eb087`에서 8개 커밋, 237개 파일 |
| 관련 이슈 | [#10416](https://github.com/edwardkim/rhwp/issues/10416) 종료 대상. #10390의 병합을 유지한다. |
| 검토 시점 | 2026-12-17 KST, 작성자 자체 검토. 별도 리뷰어 없이 Open, MERGEABLE/CLEAN. 기준에 병합한 트리는 제출 트리 `25dfff761376ea6d736689a893648262c5a3b554`와 같았다. |

## 변경과 검토 범위

글자 모양의 가운데 선과 독립 취소선을 따로 보존하고 화면에서 겹칠 때만 가운데 선을 우선 표시한다.
이전 표기 `DOUBLE_WAVE`를 읽고 한/글의 `DOUBLEWAVE`로 저장한다. [구현과 형식별 근거](../../report/task_m100_10416_report.md)를 확인했다.
HWP에서 같은 모양과 색으로 합쳐진 두 선의 원래 편집 의도는 구별할 수 없다. Rust에서 `UnderlineType`을 빠짐없이 열거하는 호출자는 `Center`를 처리해야 한다.

## 검증 입력과 결과

[입력과 PDF별 SHA-256](../assets/issue_10416_character_lines/source-files.tsv), [빌드 해시](../assets/issue_10416_character_lines/builds.tsv), [검증 기록](../assets/issue_10416_character_lines/README.md)을 대조했다.
시험용 HWPX와 한/글 2024에서 직접 인쇄한 PDF, 변환본과 이전 저장본을 검토 커밋에서 확인했다. 전처리가 기록된 HWP 재인쇄 3건은 보조 비교로만 사용했다.

| 검토 항목 | 근거 | 판정 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | Linux 호스트에서 Rust 전체 회귀 15,256건, Native Skia 4,257건, Studio 2,942건과 빌드·lint를 통과했다. 최적화 WASM을 Chrome 156에서 확인했다. | 충족 |
| 기존 이슈·해결 PR의 선행 분석 | #10390 병합 직전 `89a59ab8cf`와 직후에 HWPX 변환에서 같은 손실이 있었다. #10238의 #10372 보정 `4fe3629eea`와 #10202의 그림 밑줄 검사도 추적했다. | 충족 |
| 구현 근거와 일반성 | [한컴 HWP 변환 레코드와 위치 판정](../../tech/hwp_spec_errata.md#character-lines)에 따라 비활성 선과 복제 취소선을 구별한다. 문서별 분기가 없다. | 충족 |
| 측정·배치 일관성 | HWP·HWPX → `CharShape` → `text_measurement.rs`의 표시 스타일 → `text_decoration.rs`에서 선을 그린다. 겹칠 때도 저장기에는 독립 속성이 전달된다. | 충족 |
| 리베이스 반영 PR의 기능 보존 | 제출 이후 기준 커밋이 그대로여서 리베이스하지 않았다. | 비해당 |
| 최종 출력 소비 계약 | [Native·Canvas2D·CanvasKit·SVG 대조](../assets/issue_10416_character_lines/backend-detail.png)와 Studio에서 앞 다섯 글자만 편집한 뒤 재열기를 확인했다. | 충족 |
| 분할·이어받기 계약 | 장식선 변경으로 표·문단 분할은 바뀌지 않았다. | 비해당 |
| 줄 소속과 점유 높이 | 기존 줄의 기준선과 그림 하강 거리를 사용하며 글자 폭·줄 높이·쪽 나눔을 바꾸지 않았다. | 충족 |
| 사례와 증거의 독립성 | 합성 입력의 한컴 인쇄본과 대조했다. 기존 빌드에서 사라진 가운데 선 2개와 이중 물결선 4개를 모두 보존했다. | 충족 |
| 기준값 변경 | 정본·허용치와 글꼴 목록은 그대로다. | 비해당 |
| 회귀 추가·변경의 선행 조건 | [관계형 검사](../../../tests/cases/issue_10416_character_lines.rs)의 대상 7쪽은 양쪽 모두 100.00%였다. 기존 그림 밑줄 검사의 기대값을 유지했다. | 충족 |
| 90% 통과 후 확대 판독 | [그림 밑줄 주기](../../report/assets/issue10416/repeat.tsv)가 첫 구현 7.452px에서 양쪽 2.400px로 개선됐다. 한컴은 2.399px였다. 이중 물결선의 농도 차이는 남았다. | 충족 |
| 주장과 검증 범위 | [반복 저장](../../report/assets/issue10416/roundtrip.tsv)에서 각 환경의 저장본 40개, 속성 800개를 검사했다. Studio 대화상자 무변경 적용 10건과 부분 편집 4건을 대조했다. | 충족 |

코드 제출 커밋의 [Full CI](https://github.com/edwardkim/rhwp/actions/runs/49856208619)와
[Render Diff](https://github.com/edwardkim/rhwp/actions/runs/49856208406), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/49856208415),
[인쇄 영수증](https://github.com/edwardkim/rhwp/actions/runs/49856208342), [Adapter](https://github.com/edwardkim/rhwp/actions/runs/49856208566),
[Proptest](https://github.com/edwardkim/rhwp/actions/runs/49856208346)가 통과했다.
[최초 정책 검사](https://github.com/edwardkim/rhwp/actions/runs/49856208020)는 시작되지 않았고, [자동 후속 감사](https://github.com/edwardkim/rhwp/actions/runs/49863087559)에서 같은 커밋의 정책 상태가 성공으로 확정됐다.

## 시각 증적과 남은 차이

[대상·대조군 각 19쪽](../../report/assets/issue10416/controls.tsv)의 96 DPI, 보정 전 2px 실루엣 최저는 Native 98.05%, 브라우저 98.04%였다. 90% 미만과 누락은 없다.
[Native](../assets/issue_10416_character_lines/lines-p001-native-review.png)와 [브라우저](../assets/issue_10416_character_lines/lines-p001-wasm-review.png)에서 선의 위치·모양·색과 편집 경계를 확인했다. 한컴의 이중 물결선이 더 촘촘하고 진하다.

보호 24종은 다시 빌드한 기준과 각 2,632쪽의 정밀 점수·표시값·PNG가 모두 같았다. 정본 판정은 `re_review_required`다.
이번 PR에서 [Native 430행](../assets/issue_10416_character_lines/protected-native-below.tsv)과 [WASM 210행](../assets/issue_10416_character_lines/protected-wasm-below.tsv)의 동일한 기존 미달만 수용했다.
농업직업교육 보고서에 한해 지정 MG.TTF 대신 `MunhwaGothicStd-Regular.otf`를 사용해 양쪽 각 609쪽의 일치를 확인했다.

## Merge 후 contributor PR comment 계획

작성자 자체 PR이다. #10416과 #10434에 병합 커밋, 위 측정 결과와 남은 차이, [Visual Sweep 절차](../../manual/verification/visual_sweep_guide.md#github-merge-comment)를 게시한다.
`https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/issue_10416_character_lines/lines-p001-native-review.png` 형식으로 두 경로의 비교와 겹침 그림을 고정한다.
실제 병합 트리의 증적을 확인한 뒤 UTF-8 본문 파일로 게시하고 API로 본문과 종료 상태를 재조회한다.
