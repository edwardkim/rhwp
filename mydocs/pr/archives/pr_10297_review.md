# 통합 PR #10297 셀프 리뷰

## 최종 판정

**승인**

[통합 PR #10297](https://github.com/edwardkim/rhwp/pull/10297)에서 turbobit 님의 두 원 커밋을 보존했다. 메인테이너 edwardkim이 공개 Rust 타입 변경과 기존 출력 차이의 처리 범위를 확인했다. 검토 기록을 추가한 최종 커밋의 필수 검사와 병합 조건을 재확인한 뒤 일반 병합한다.

| 원 PR | 원 커밋 | 판정과 반영 범위 |
| --- | --- | --- |
| [#10268](https://github.com/edwardkim/rhwp/pull/10268) | $p68 | [보완 후 수용](pr_10268_review.md) · 수식 SVG와 배치 상자를 공유하고, 인쇄 시 복제 시점과 화살표 검사를 보완했다. |
| [#10278](https://github.com/edwardkim/rhwp/pull/10278) | $p78 | [원안 수용](pr_10278_review.md) · 미주 단 재생을 이어 갈 수 있는지 검사하는 동작 8건과 호출 경로 2건을 확인했다. |

## 검토 근거

- [수식 공유 보완](pr_10268_review_impl.md) · 보관한 미주 렌더 노드를 복제해도 수식의 SVG와 배치 상자는 캐시의 같은 할당을 가리킨다. 한컴 2024 인쇄 경로에서 구형 HFT 한 줄과 논리 프레임을 먼저 확인한 뒤, 실제 조정이 필요할 때만 배치 상자를 분리한다. 수정 전 제곱근 수식에서 재현한 불필요한 복제가 사라졌다. 공유·편집 분리·인쇄 검사가 모두 통과했다.
- 공개 타입인 `EquationNode`의 `svg_content`와 `layout_box`는 각각 `Arc<str>`, `Arc<LayoutBox>`이다. 소유 값으로 꺼내는 외부 Rust 코드는 [이전 안내](../../../CHANGELOG.md)에 따라 바꿔야 한다. 외부 코드의 생성·참조·수정·소유 값 추출을 확인했다. 10월 교육 HWPX의 수식 1,535개를 직렬화한 결과는 기준판과 바이트 단위로 일치했다.
- [미주 판정](../../../src/renderer/typeset/notes/endnotes/replay_resume.rs) · 실제 호출부가 전달하는 구역과 시작 높이, 읽은 문단의 전역 번호·판과 소유자 변경 여부를 확인했다. 기존 측정·배치·이월 조건은 그대로다. `#[doc(hidden)]`을 붙인 검사 함수도 외부에서 호출할 수 있으므로 검사 용도를 명시했다.
- [로컬 검증](../assets/turbobit-10268-10278/README.md) · 기준 `ea761a992105d61f8c4f0fd513a65d6666f5dff2`을 합친 `6fdd8ce2a1fc4293b121f5ca2cc6f0ee6826dac4`에서 집중 89건, 전체 회귀 15,100건(기본 제외 45건), Native Skia 4,257건, fmt·Clippy·workspace 빌드와 최적화 WASM을 확인했다. Native와 Chrome에서 51개 입력 2,935쪽을 대조했고, 미주 문서 5종의 편집과 HWP·HWPX 두 차례 저장·재열기 결과를 확인했다.
- [6회 중앙값](../assets/turbobit-10268-10278/time-summary.tsv) · 시험지 4종에서 Native `rhwp info`는 12.13~18.98%, Chrome의 문서 생성부터 쪽수 확인까지는 11.27~15.06% 단축됐다. 화면 표시 시간은 측정하지 않았다.

## 인쇄 대조와 이번 수용 범위

[목표 318행](../assets/turbobit-10268-10278/targets.tsv)과 [보호 5,264행](../assets/turbobit-10268-10278/protected.tsv)은 기준판과 후보의 쪽별 점수와 PNG가 모두 일치했다. [확대 비교](../assets/turbobit-10268-10278/panels.tsv)에서 2022년 10월 교육 11쪽 분수·로그의 첨자와 17쪽 벡터 화살표·관계 기호가 유지됐다. 17쪽의 일부 글자 굵기 차이와 2022년 9월 교육 20쪽에서 23번과 27번이 한컴 인쇄보다 위에 놓이는 차이는 양쪽에 남는다.

목표 98% 미달 28행 중 2022년 9월 교육 HWPX 7쪽은 두 경로 모두 90% 미만이다. 보호 하한 미달 457행(Native 246, WASM 211)과 목표 미달은 이번 두 PR에 한해 기존 출력이 같은 경우만 수용했다. 농업직업교육 보고서에는 양쪽 빌드에 `MunhwaGothicStd-Regular.otf`를 공급했다. 브라우저 등록 목록에서는 이 파일이 확인되지 않았다. 정본과 글꼴 허용 목록은 유지했다.

## GitHub 검사

원격 코드 후보 `09b4394df2231343d25d04eef67c9fc19398277d`의 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/49194738226/job/151348913582)가 통과했다. 검사 30건 성공, 조건부 생략 7건, 코드 스캔 중립 1건을 확인했다.

- [CI](https://github.com/edwardkim/rhwp/actions/runs/49194738226)에서 회귀 A–E, Native Skia와 lint가 통과했다. [Adapter](https://github.com/edwardkim/rhwp/actions/runs/49194738190)와 [Proptest](https://github.com/edwardkim/rhwp/actions/runs/49194738225)도 성공했다.
- [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/49194738111)에서 Canvas 비교 3건, PDF 보고서 4쪽과 직접 PDF 호환 검사 3쪽을 통과했다.
- [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/49194738288)에서 Rust 분석 결과가 0건이었다. 변경 범위에 따라 Actions·JavaScript·Python 분석이 생략되어 [코드 스캔 비교](https://github.com/edwardkim/rhwp/runs/151346615986)는 `neutral`이다.
- [초기 정책 실행](https://github.com/edwardkim/rhwp/actions/runs/49194737973)은 작업 생성 전에 `startup_failure`로 끝났다. 같은 코드 후보의 [최종 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/49198686902)가 성공했다.

## 남은 절차

기록만 추가한 커밋의 검사와 정책 판정, 최신 기준과의 병합 가능 여부를 확인한다. 병합 뒤 실행 시간 자료 게시 결과와 두 원 커밋의 포함 여부를 확인한다. 두 원 PR의 검토 기록에 따라 실제 병합 커밋의 증적을 각각 게시한다. [상위 이슈 #10177](https://github.com/edwardkim/rhwp/issues/10177)은 후속 성능 작업을 위해 열어 둔다.
