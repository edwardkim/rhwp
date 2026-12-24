# PR #10752 검토 — 금칙 문자와 MS_WORD 호환 설정의 왕복 저장

## 최종 판정

**승인**

[통합 PR #10761](pr_10761_review.md)의 [코드 CI](../assets/issues-oldest-batch32-20261224/code-ci.json)가 통과했다.

## 접수와 변경

[원 PR #10752](https://github.com/edwardkim/rhwp/pull/10752), planet6897, 대상 `devel`. 원 head
`bc005e6c19267e8d612f5ed0f25a4c9c507fe617`의 커밋 6개를 기준 `6e915519ba90b9b71b569db692c106176d2fd1ca` 위에 적용했다.
검토 담당자는 `jangster77`이다. [문서 이슈 #1289](https://github.com/planet6897/rhwp-issue-docs/issues/1289)와
[#1290](https://github.com/planet6897/rhwp-issue-docs/issues/1290)은 기여자의 문서 저장소 이슈다.

HWPX의 금칙 문자 목록을 HWP DocInfo 태그 94에 저장하고 HWPX로 돌려쓸 때 복원한다.
MS_WORD 호환 태그 30·31은 한컴이 쓰는 값을 유지한다. 태그로 표현할 수 없는 개별 설정은
`/RhwpLayoutFlags`에 보존하고, 재열기에서 저장한 태그 내용과 일치할 때 HWPX 헤더로 돌려쓴다.
스트림이 없거나 유효하지 않으면 HWP 레코드에서 읽은 설정을 사용한다.

## 검증

| 입력 | 확인한 범위 | 결과 |
| --- | --- | --- |
| `20804791.hwpx`, `20804793.hwpx` | Native CLI 및 fresh WASM HWPX → HWP → HWPX | 두 입력 모두 표준 목록의 길이 `[0, 0, 92, 51]`과 본문을 보존했다. 기준 저장본은 두 목록을 잃었다. |
| `22012403.hwpx`, `22012513.hwpx` | 두 출력 경로의 왕복 저장과 데스크톱 한컴 2024 열기 | 명시 설정 35개와 태그 30·31의 호환성을 보존했다. 원본·후보 HWP 인쇄 각 1쪽의 픽셀이 같다. |
| 원본 네 건 | 한컴 2020 Hancom PDF Print, 96 DPI | **14/14쪽 픽셀 동일**. 같은 입력을 기준에서 읽고 후보 재저장본을 다시 읽어 그린 SVG도 **14/14쪽 바이트 동일**. |

`20804793`은 기준과 후보의 `layout-anomaly` **2쪽**에서 같은 표 상자 원점 y=-96.51px를 보고했다.
두 SVG가 동일하고 재저장한 HWP를 데스크톱 한컴에서 다시 인쇄해도 5쪽 픽셀이 같다.
신규 입력의 기존 진단 1건만 등록했으며 조판이나 페이지 표시는 동일하다.

[파일·Print 영수증](../assets/issues-oldest-batch32-20261224/10752/reference-print.json) ·
[헤더 대조](../assets/issues-oldest-batch32-20261224/10752/docinfo-comparison.json) ·
[독립 인쇄 대조](../assets/issues-oldest-batch32-20261224/hancom-print-raster-comparison.json) ·
[SVG 동일성](../assets/issues-oldest-batch32-20261224/storage-layout-identity.json) ·
[기준 off-canvas](../assets/issues-oldest-batch32-20261224/10752/20804793-base-off-canvas.json) ·
[후보 off-canvas](../assets/issues-oldest-batch32-20261224/10752/20804793-candidate-off-canvas.json).

## 로컬 검증

코드 후보 `f7c39be4319f46ec2c76424fc01a798d20486415`에서 전체 nextest 15,995건, Native Skia 277건, 5,264 보호 페이지와 최종 CLI·WASM 대표 출력 대조를 통과했다.
[로컬 검증](../assets/issues-oldest-batch32-20261224/local-validation.json) · [보호 비교](../assets/issues-oldest-batch32-20261224/protected-validation.json) · [최종 경로 비교](../assets/issues-oldest-batch32-20261224/final-runtime-comparison.json).

배포판 v0.9.3의 HWP·HWPX 저장본과 원본을 사용한 실제 편집·저장·재열기 10건의 [호환 검증](../assets/issues-oldest-batch32-20261224/legacy-v0.9.3-save.json)을 마쳤다.

## 병합 뒤 원 PR 검토

병합 SHA로 고정한 헤더 대조와 인쇄 동일성 링크를 원 PR의 Comment review에 게시한다.
원 PR head가 검토한 SHA에 머무르는지 확인하고 통합 근거와 종료 상태를 다시 조회한다.
