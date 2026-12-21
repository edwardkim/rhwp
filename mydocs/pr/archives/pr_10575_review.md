# PR #10575 검토 — 부록 표지 복합 채움 및 재저장 보존

## 최종 판정

**승인** — 원 PR의 부록·재저장·실제 CanvasKit 검증을 완료했다.

원 PR `planet6897/rhwp@28315d3a3ee6c2db588968850f6f0b90f7a0336f`, 검토자 `jangster77`. 고정 upstream/devel `69604b1408d2ba01fb7b45e74d67055624ed8fc6` 위에 원 PR의 18개 커밋을 순서대로 적용했다. 제출 head의 CI 성공 34개, 정상 생략 6개를 확인했다. 통합 후보의 로컬 검증을 별도로 수행한다. 최초 누적 적용은 일시적 index lock으로 한 커밋이 누락되어 다음 커밋의 문단 조판 충돌이 나타났다. 해당 적용 전체를 취소하고 고정한 시작점에서 18개를 차례로 다시 적용했다. 동일 원본 18개가 누락 없이 반영되었으며 제품 코드에 대한 원 PR 별도 메인터너 보정은 필요하지 않았다. [커밋 감사](../assets/issues-oldest-batch12-20261221/pr10575/cherry-pick.json).

## 변경 범위

- 복합 BorderFill의 단색/무늬를 그림 밑에 그려 겹친 뒤 표의 문자가 비치는 문제를 고친다. EMF 반복 크기와 Skia의 실제 래스터 크기, 저장 줄의 탭과 표 문단 괘선·배경의 원점을 검토한다.
- HWP/HWPX 재저장 시 배경 브러시·그림 참조·투명도를 보존하고, 기존 CFF·TTF 글꼴 및 저장 좌표 경계를 검토한다.
- Studio CanvasKit의 소수 SVG 크기 디코딩을 직접 승인한 정수 픽셀 크기와 대조한다. 입력 한도와 임의 크기 불일치 거부의 기존 동작을 유지한다.

## 현재 직접 검증

- 한컴 2024 `13.0.0.4225`, `Hancom PDF 1.3.0.550`, 56쪽 PDF를 pdfinfo로 확인했다. 원 PR의 실제 인쇄에 사용한 휴먼둥근헤드라인과 KoPubWorld돋움체 Bold 프로그램은 Ubuntu의 같은 SHA-256 파일을 확보했다. 비공개 글꼴 파일은 커밋하지 않는다.
- R14 Native 직접 전쪽 결과 최저 99.57%, 98% 미만 0쪽. 원 PR의 Native TSV와 55쪽 표시값이 동일하고 51쪽은 99.91%에서 99.92%로 상승했다. 원 PR 대비 하락 0쪽. 고정 devel의 56쪽 최저 41.80%. 중간 R18의 Native 전쪽 PNG는 위 검증 결과와 일치했다.
- 통합 R14 최소 글꼴 집중 회귀 21건 통과(부록 신규 5건 포함), Studio unit 3,002건 통과/2건 정상 skip. 최종 최신 코드의 결과는 아래에 기록한다.

## 최종 전쪽 비교 및 실제 경로

| 경로 | 원 PR 제출 기록 | 동일 Mac 원 PR | 통합 후보 R18·최종 R19 동일 | 원 PR 동일 조건 하락 |
|---|---:|---:|---:|---:|
| Native 56쪽 | 99.57% | 원 Native 제출 TSV 대조 | 99.57% | 0쪽 |
| WASM 56쪽 | 99.56% | 99.55% | 99.55% | 0쪽 |

Native는 55쪽 일치·51쪽 0.01%p 상승했다. WASM은 제출 기록 대비 8쪽의 0.01%p 차이를 확인하여 원 head를 Ubuntu에서 별도 fresh WASM으로 빌드했다. Mac의 동일 입력·인쇄 PDF·Visual Sweep·공급 글꼴로 두 WASM을 비교한 전체 56개 PNG의 SHA-256이 모두 같았다. 원 PR의 8쪽 99.56%와 이 Mac 원 head의 99.55% 차이는 검증 환경에서 이미 나타난다. 원 PR 대비 통합 변경의 하락은 없다.

- [Native 전쪽](../assets/issues-oldest-batch12-20261221/pr10575/final/native/appendix/silhouette.tsv), [WASM 전쪽](../assets/issues-oldest-batch12-20261221/pr10575/final/wasm/appendix/silhouette.tsv)
- [원본 동일 조건 비교](../assets/issues-oldest-batch12-20261221/pr10575/source-same-condition/comparison.json), [원본 8쪽 review](../assets/issues-oldest-batch12-20261221/pr10575/source-same-condition/source-review-008.png), [overlay](../assets/issues-oldest-batch12-20261221/pr10575/source-same-condition/source-overlay-008.png), [후보 8쪽 review](../assets/issues-oldest-batch12-20261221/pr10575/source-same-condition/candidate-review-008.png), [overlay](../assets/issues-oldest-batch12-20261221/pr10575/source-same-condition/candidate-overlay-008.png)
- 재저장 대조군 `36382669` 8쪽은 동일한 원본 프로그램을 공급한 최신 기준·후보 WASM PNG가 전쪽 일치하고 최저 99.81%이다. [재저장 대조](../assets/issues-oldest-batch12-20261221/pr10575/control/comparison.json)
- 실제 Studio에서 처음 열기 경로와 로컬 글꼴 API를 거쳐 CanvasKit 기본·호환 모드와 Canvas2D로 표지를 출력했다. CanvasKit 화면은 그림 디코딩 실패 0건이며 [실제 경로 검증](../assets/issues-oldest-batch12-20261221/pr10575/studio/results.json)과 [CanvasKit 표지](../assets/issues-oldest-batch12-20261221/pr10575/studio/canvaskit-default.png)를 보존했다.

- 통합 전체 회귀는 첫 실행 15,716/15,720건이었다. #9865의 이름 중복 누름틀 검사의 기존 선택 전제와 #10020의 일반 편집 경로 대조군을 올바르게 수정했다. #9866에서 기존 빈 문단 그림 삽입의 순서를 보존하도록 별도 보정했으며, #8199의 기존 회귀는 유지했다. 집중 19건 및 전체 15,720건 재실행이 모두 통과했다. #9866의 Studio 표 선택 전용 논리 좌표 조회 추가 후 Studio 단위 검사 3,002건 통과/2건 정상 생략을 확인했다.
- 중간 R18 정본 보호 문서 24종 Native·WASM 5,264쪽 전쪽이 공식 두 자리 표시값과 동일했다. [검증 기록](../assets/issues-oldest-batch12-20261221/protected-validation.json).

중간 R18 제품 SHA `e45504ef5c26088f8526d8b69a5bc863426deb28`에서 Native와 fresh WASM 전쪽을 재측정했다. 56쪽의 PNG는 이전 확인 결과와 모두 동일했고, 실제 Studio 표지 3개도 PNG 해시가 모두 동일했다. 최소 글꼴 전체 회귀는 15,724건 통과, 실패 0건, 정상 생략 43건이다.

#10581을 추가한 최종 제품 `2d5c0a40f4c089d01ba5b5df393399c813b5b37c`의 양쪽 56쪽 PNG와 실제 Studio 표지 3개는 R18 기록과 동일하다. [최종 직접 비교](../assets/issues-oldest-batch12-20261221/direct-validation.json).

## Merge 후 contributor PR comment 계획

통합 PR의 최종 CI와 병합 SHA 확인 후 원 PR에 원 head 동일 환경 대조, 전쪽 TSV, 주장 쪽의 raw review·overlay, Visual Sweep 지침을 연결한 존댓말 코멘트를 게시하고 API로 확인한 뒤 통합 반영으로 종료한다.

최종 재저장 대조군 `36382669` 8쪽은 Native 99.82%, fresh WASM 99.81% 최저값으로 devel 및 R15의 전쪽 TSV와 동일하다. Native PNG는 전쪽 동일하고, WASM 1·3·5·7쪽에서 제목·하단 글자 획 경계와 쪽 번호의 안티앨리어싱이 달라 직접 확대 판독했다. 조판·쪽수·공식 표시값에는 차이가 없다. [최신 비교](../assets/issues-oldest-batch12-20261221/pr10575/control/comparison.json) · [Native 4쪽](../assets/issues-oldest-batch12-20261221/pr10575/control/native/review-004.png) · [overlay](../assets/issues-oldest-batch12-20261221/pr10575/control/native/overlay-004.png) · [WASM 4쪽](../assets/issues-oldest-batch12-20261221/pr10575/control/wasm/review-004.png) · [overlay](../assets/issues-oldest-batch12-20261221/pr10575/control/wasm/overlay-004.png).

## 최종 통합 검증

최종 제품 `2d5c0a40f4c089d01ba5b5df393399c813b5b37c`의 파생 suite를 갱신한 최소 글꼴 전체 회귀 15,727건이 모두 통과했다(정상 생략 43건). Native Skia 4,037건 및 CI 개별 검사 220건, fmt, 일반·WASM·workspace Clippy, workspace 빌드, 문서 테스트, 신규 HWP 6종 보안 검사 6건, Studio 3,002건 및 실제 편집·저장·표지 경로를 확인했다. 정본 보호문서 Native·WASM 5,264쪽 공식값과 일치하고 직접 검증 20종 양쪽 1,202쪽에서 98% 미만이 없다. [최종 로컬 검증](../assets/issues-oldest-batch12-20261221/local-validation.json) · [직접 비교](../assets/issues-oldest-batch12-20261221/direct-validation.json) · [보호 비교](../assets/issues-oldest-batch12-20261221/protected-validation.json).
공통 보호문서 4종 양쪽 모두 100.00%를 재확인했다. [공통 문서 시각 증적](../assets/issues-oldest-batch12-20261221/pr10575/common-controls/comparison.json).
