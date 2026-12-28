# PR #10981 검토 — 조판과 인라인 개체 편집 8건 통합

## 최종 판정

**승인** — 기여자 4명의 변경을 모두 보존하고 잘라내기, EMF 기호, 이모지 뒤 단어 삭제를 보정했다. 코드 후보의 전체 CI에서 차단 사유가 없었다. 검토 문서 커밋의 검사와 원 PR 8건의 최신 상태를 다시 확인한 뒤 병합한다.

| 항목 | 코드 후보 확인 시점 |
| --- | --- |
| PR | [#10981](https://github.com/edwardkim/rhwp/pull/10981) · postmelee → devel |
| 코드 후보 | `b2a9a804a7224a1fd2f5cd961e15298859598566` · 288개 파일, 추가 21,769줄, 삭제 527줄 |
| 기준 | `184c850965972c15de82a46ee42c17d6eea30fbf` · Open · MERGEABLE · CLEAN |
| 범위 | #10877·#10878·#10934·#10886 해결, #8701·#10231 관련 동작과 외부 문서 #1168·#1252·#329 확인 |

## 개별 판정과 보정

| 검토 | 동작 | 적용 |
| --- | --- | --- |
| [#10903](pr_10903_review.md) | 표 격자의 유효 범위와 메모리 사용 | 원 변경 반영 |
| [#10905](pr_10905_review.md) | 표지 다음 제목과 글 뒤로 놓인 꼬리말 그림 | 원 변경 반영 |
| [#10906](pr_10906_review.md) | 한 쪽을 채운 그림과 뒤 문단의 쪽 소속 | 원 변경 반영 |
| [#10907](pr_10907_review.md) | Native 인라인 개체 경계와 글상자 편집 | 메인테이너 보정 후 반영 |
| [#10921](pr_10921_review.md) | EMF 글자의 기준점과 회전, 옛 수식의 글꼴 | 메인테이너 보정 후 반영 |
| [#10935](pr_10935_review.md) | Studio에서 그림이 섞인 단어의 이동과 삭제 | 메인테이너 보정 후 반영 |
| [#10937](pr_10937_review.md) | 표만 있는 줄의 저장 높이와 병합 셀 | 원 변경 반영 |
| [#10938](pr_10938_review.md) | 표 뒤 마지막 빈 문단의 독립된 쪽 보존 | 원 변경 반영 |

[커밋과 처리 순서](pr_10981_review_impl.md) · [원본과 체리픽 대조](../assets/layout8-20261227/patches.tsv) · [로컬 검증](../assets/layout8-20261227/README.md)

## 검증 근거

- 표의 유효 범위를 먼저 계산하고, 줄 높이와 표의 행 합은 저장 줄과 실제 소속을 함께 확인했다. 배경 그림의 표시와 흐름 점유를 구분했다. 빈 문단이 마지막 쪽을 여는 경우와 다음 본문이 그림 뒤에서 새 쪽을 여는 경우를 독립 인쇄본에 대조했다. 표 분할 컷과 이어받기 소유 규칙은 변경하지 않았다.
- [입력과 독립 PDF](../assets/layout8-20261227/inputs.tsv), [실행물·글꼴](../assets/layout8-20261227/tools.tsv), [실측](../assets/layout8-20261227/source-pages.tsv)을 대조했다. 주 문서 6종 전쪽과 보조 문서 3종의 제출 범위에서 Native·fresh WASM 314행의 최저는 각각 주 문서 97.76%, 보조 문서 96.35%다. 쪽수 불일치, 누락, 90% 미만은 없다. 같은 조건에서 원 head 대비 310행 유지, 4행 개선이다. [달라진 이미지 6건](../assets/layout8-20261227/output-changes.tsv)에서 쪽 번호와 표 기호가 인쇄본에 맞았다. 산업활동 31쪽과 소비자물가 17쪽에 남은 글꼴 차이는 원 head에서 재현됐다.
- [정본 보호 5,264행](../assets/layout8-20261227/protected-pages.tsv)에서 하락은 없었다. 공식값보다 낮은 287행은 동일 환경에서 기준판과 후보의 PNG 및 글꼴 관측이 일치했다. [편람 제출 자료 1,532행](../assets/layout8-20261227/handbook.tsv)도 유지했다.
- 전체 Rust 16,290건과 Studio 3,087건 통과. Flutter SDK가 없어 변경된 위젯 테스트는 로컬에서 실행하지 못했다. Native 글상자의 입력과 본문 복귀는 Rust 경로에서 확인했다. 본문과 표 칸의 단어 삭제는 실제 WASM과 브라우저에서 확인했다.
- [CI](https://github.com/edwardkim/rhwp/actions/runs/52113157968)에서 Archive A–E, Native Skia, 프런트엔드 패키지, lint와 Build & Test가 통과했다. [판정 정책](https://github.com/edwardkim/rhwp/actions/runs/52117873820)은 전체 실행이었다. [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/52113157815)는 직접 PDF 3/3쪽, Canvas 3/3쪽, CanvasKit 8/8건 통과, 브라우저 참고 경고 0건이다. 직접 PDF의 최대 차이는 1.986%로 허용치 2.000% 이내였다.
- [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/52113157897), [어댑터 대조](https://github.com/edwardkim/rhwp/actions/runs/52113157877), [왕복 검사](https://github.com/edwardkim/rhwp/actions/runs/52113157837), [인쇄 기록](https://github.com/edwardkim/rhwp/actions/runs/52113157863)도 성공했다. 검사 34건 성공, 조건부 제외 7건이며 실패와 대기가 없었다. 원 PR 8건도 개별 검토의 head에서 모두 병합 가능하고 CI가 통과했다.
- 이 기록은 코드나 검증 입력을 바꾸지 않는다. 코드 후보의 전체 로컬 검사를 반복하지 않고 실제 병합 트리에서 링크, 공백, 오늘할일 보존을 검사한다. 최종 커밋에서 GitHub의 재사용 판정과 필수 검사 결과를 확인한다.
