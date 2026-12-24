# PR #10753 검토 — 묶음 안 글맵시와 알 수 없는 개체의 HWPX 보존

## 최종 판정

**메인터너 보정 후 수용 가능 — HWPX 개체 저장과 공개 필드 호환성의 로컬 검증 완료.**

[통합 PR #10761](pr_10761_review.md)의 [코드 CI](../assets/issues-oldest-batch32-20261224/code-ci.json)가 통과했다.

## 접수와 메인터너 보정

[원 PR #10753](https://github.com/edwardkim/rhwp/pull/10753), planet6897, 대상 `devel`. 원 head
`b0c3a10a31e379514d3e55ab5355ba0e216a6ba7`의 커밋 3개를 기준
`6e915519ba90b9b71b569db692c106176d2fd1ca` 위에 적용했다. 검토 담당자는 `jangster77`이다.
[문서 #1276](https://github.com/planet6897/rhwp-issue-docs/issues/1276)과
[문서 #1277](https://github.com/planet6897/rhwp-issue-docs/issues/1277)은 기여자의 문서 저장소 항목이다.

원 PR은 `hp:textart`와 `hp:unknownObj`의 원문과 저장 순서를 보존한다. 묶음 속 개체가
부모의 원래 크기와 회전 중심을 덮는 문제도 해결한다. 유지할 수 없는 묶음 풀기는 저장본이 변하기 전에
오류를 반환한다. `--verify`는 원문·개수·순서가 달라진 경우 차이를 보고한다.

메인터너 보정 `f7c39be4319f46ec2c76424fc01a798d20486415`는 기존 공개 Rust 필드명과
Serde 키 `text_art_xml`을 보존한다. 필드 접근 및 구조체 리터럴의 호환성을 유지하며, #9360
회귀에서 Rust 필드와 JSON 값이 일치하는지 검사한다. [보정 분석](../../tech/investigations/pr10753/unknown-control-compatibility.md).

## 저장 검증

| 실제 입력과 진입점 | 수정 전 | 후보 |
| --- | --- | --- |
| `2509855.hwpx`, Native `export-hwpx --verify` 두 차례 | 글맵시 10→0개, 묶음 원래 폭 12,756→14,173 HU | 글맵시 10개, 다섯 묶음의 원래 폭 12,756 HU 유지 |
| `cgmp_evaluation_table.hwpx`, 같은 진입점 | `unknownObj` 4→0개 | 4개 원문·순서 유지, 48쪽 |
| fresh WASM 편집 및 저장·재열기 | 기존 소실을 Native 기준 저장본으로 재현 | 원문 10개와 4개 유지. 폭 1.4배·높이 0.7배의 행렬과 다시 묶기의 네 개체 단계 검증. 풀기 거절 뒤 저장 바이트 동일. |
| `2509855.hwpx`, 데스크톱 한컴 2024 Print | 원본 1쪽 | 후보 두 번 저장본 1쪽, 96 DPI의 모든 픽셀이 원본과 같음 |

국가법령정보센터에서 #1276의 공개 원본 `2804245.hwpx`를 확보했다. SHA-256은 원 PR의
`8f5a0d038a2a616c0a48110bc8630ee9f10eb3762e7059268334403a43b9d56d`와 같다.
두 번 저장한 기준판에서는 개체 4개가 사라졌고, 후보는 개체 원문 4개를 그대로 유지했다.
데스크톱 한컴 2020 및 2024의 원본·재저장 인쇄는 모두 2/2쪽 픽셀 일치다.
[공개 원본의 출처와 해시](../assets/issues-oldest-batch32-20261224/10753/2804245-storage.json) ·
[두 한컴 버전의 Print 대조](../assets/issues-oldest-batch32-20261224/10753/2804245-print-comparison.json).
`2509855`의 글맵시 렌더링은 기존 뷰어에서 지원 범위 밖이다. Native 보조 실루엣 68.35%와
PNG가 기준·후보에서 같다. 해당 문서는 위 한컴 인쇄와 저장 구조로 판정했다.

[개체 저장 대조](../assets/issues-oldest-batch32-20261224/10753/preserved-object-comparison.json) ·
[WASM 편집 결과](../assets/issues-oldest-batch32-20261224/wasm-storage-comparison.json) ·
[한컴 인쇄 픽셀 대조](../assets/issues-oldest-batch32-20261224/hancom-print-raster-comparison.json).

## 시각 증적

CGMP는 원 PR의 데스크톱 한컴 2024 PDF를 사용했다. Mac의 초기 28쪽에서는 한양신명조 굵은
부칙 제목의 위치가 달라 94.41%를 기록했고, 같은 PNG를 기준에서도 확인했다.
시험에 공급한 신명조 계열 파일 `HCHGSMJ.otf`로 28쪽 100.00%를 재현한 뒤 전체 48쪽을 재검사했다.
두 경로 모두 최저 **99.97%**(43쪽), 후보·기준 PNG 동일 **48/48쪽**, 원 PR보다 낮은 쪽 **0**이다.
28쪽은 제목 글자의 위치가 맞고, 43쪽의 로고와 45쪽의 신청서 도식에 누락이 없다.

[전체 비교와 글꼴 해시](../assets/issues-oldest-batch32-20261224/10753/cgmp-comparison.json) ·
[Native TSV](../assets/issues-oldest-batch32-20261224/10753/native/cgmp-silhouette.tsv) ·
[fresh WASM TSV](../assets/issues-oldest-batch32-20261224/10753/wasm/cgmp-silhouette.tsv) ·
[45쪽 Native review](../assets/issues-oldest-batch32-20261224/10753/native/cgmp-p045-review.png) ·
[45쪽 fresh WASM review](../assets/issues-oldest-batch32-20261224/10753/wasm/cgmp-p045-review.png).

## 로컬 검증

코드 후보 `f7c39be4319f46ec2c76424fc01a798d20486415`에서 전체 nextest 15,995건, Native Skia 277건, 5,264 보호 페이지와 최종 CLI·WASM 대표 출력 대조를 통과했다.
[로컬 검증](../assets/issues-oldest-batch32-20261224/local-validation.json) · [보호 비교](../assets/issues-oldest-batch32-20261224/protected-validation.json) · [최종 경로 비교](../assets/issues-oldest-batch32-20261224/final-runtime-comparison.json).

배포판 v0.9.3의 HWP·HWPX 저장본과 원본을 사용한 실제 편집·저장·재열기 10건의 [호환 검증](../assets/issues-oldest-batch32-20261224/legacy-v0.9.3-save.json)을 마쳤다.

## 병합 뒤 원 PR 검토

원 PR에 게시할 Comment review는 정확한 원 head와 보정 SHA, 공개 필드 호환성, 공식
인쇄의 1쪽 픽셀 동일성 및 CGMP 28·45쪽 review·overlay를 담는다. 합쳐진 실제 SHA의 raw URL을
확인하고 첫 게시부터 이미지가 표시되게 한다. 원 PR head와 종료를 다시 조회한다.
