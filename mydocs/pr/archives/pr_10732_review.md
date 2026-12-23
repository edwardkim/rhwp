# PR #10732 리뷰 — 차트 구조 편집 후 한컴 데이터 적재와 인쇄본별 검증

## 최종 판정

**승인.** 한컴오피스 2020에서 기존 참조 수식의 끝을 넘는 행과 계열까지 표시됐다. [#5447의 남은 질문 S2](https://github.com/edwardkim/rhwp/issues/5447#issuecomment-5966575884)에 답할 수 있는 실측 자료와 재검증 도구를 확인했다. 문서 추가 후 최종 커밋의 CI와 병합 가능 여부는 다시 확인한다.

## 접수 정보

| 항목 | 확인 결과 |
| --- | --- |
| PR·이슈 | [#10732](https://github.com/edwardkim/rhwp/pull/10732) · [#5447](https://github.com/edwardkim/rhwp/issues/5447) 종료 대상 |
| 작성자·검토 | edwardkim 셀프 리뷰. 일반 PR이며 별도 리뷰 요청은 없다. |
| 대상 | devel `319cbad521964140f0c910e7001fca81ef3b2e7f` |
| 검증한 커밋 | `caa59c4b794f82129cdd0bec747ac0e879f36358` · 병합 시뮬레이션 결과가 제출 트리와 같다. |

## 변경과 검토 범위

[#5647](https://github.com/edwardkim/rhwp/pull/5647)의 실험, [#6001](https://github.com/edwardkim/rhwp/pull/6001)의 엔진, [#6209](https://github.com/edwardkim/rhwp/pull/6209)의 Studio 구현 이후 남은 편집기 적재를 검토했다. 제품의 참조 수식 보존, 점 개수 재계산과 점 번호 갱신 정책은 유지했다.

- [실험 원장](../../../samples/issue5447/MANIFEST.json)과 [엔진 원장](../../../samples/issue5652/MANIFEST.json)의 현행 PDF와 한컴 2022 보관본을 분리했다. 각 인쇄본의 경로, 파일 해시, 래스터 해시가 같은 판본을 가리키는지 확인했다.
- [편집기 검사](../../../tools/hancom_chart_editor_verify.py)가 화면을 사람이 판독한 격자와 차트 XML의 표제·범주·값·순서를 비교하고, 실제 저장본을 공급하면 두 회차의 파일과 차트 XML을 확인하는지 검토했다.

## 검증 입력과 결과

| 검사 | 결과 |
| --- | --- |
| 한컴 2020 한글 11.0.0.9172 | 엔진 32건, Studio 첫 저장 25건, 현재 Native 재생성 중 파일이 달라진 13건의 편집창을 확인했다. 7개 표본군에서 누락이 없었다. |
| 재저장 | Studio 저장·재저장 50개의 차트 XML이 엔진 표본과 일치했다. Native 재생성 32건은 차트 XML이 모두 일치했고, 그중 19건은 문서 전체 바이트도 같았다. |
| 인쇄본·검사 도구 | 현행 70개와 보관본 70개에서 파일 및 두 래스터 경로를 검증했다. 도구 검사 13건과 편집기·실제 저장본 대조를 통과했다. |
| 회귀·브라우저 | Rust 차트 편집 61건과 표본 생성기 1건, Chrome 시나리오 2건을 통과했다. [검증 보고서](../../report/task_m100_5447_report.md) |
| 제출 커밋 CI | [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/51404163632), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51404163437), [Adapter](https://github.com/edwardkim/rhwp/actions/runs/51404163425), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/51404163411), [인쇄 영수증](https://github.com/edwardkim/rhwp/actions/runs/51404163304)이 성공했다. |
| 정책 | [최초 실행](https://github.com/edwardkim/rhwp/actions/runs/51404163196)은 작업 시작 전에 실패했다. CI와 CodeQL 완료 후 [자동 재평가](https://github.com/edwardkim/rhwp/actions/runs/51410112456)가 같은 커밋에 성공 상태를 게시했다. |

## 시각 증적과 남은 차이

[행 추가 화면](../../working/assets/issue5447/row-added.png)에서 범주 참조가 A5에 끝나도 A6~D6의 추가항목과 45, 44, 43을 읽을 수 있다. [계열 추가 화면](../../working/assets/issue5447/series-added.png)에서도 E열의 마지막 값까지 확인했다. [편집창 판독과 입력의 대응](../../working/task_m100_5447_editor_stage2.md)에 중복 화면과 재사용한 관측을 구분했다.

새 인쇄 실험은 하지 않았다. 편집·저장·렌더링 코드를 바꾸지 않아 조판 변경용 Native·WASM 전쪽 비교는 적용하지 않았다. 외부 데이터 연결 차트와 다른 버전의 편집창 동작은 이번 결론의 범위 밖이다.

## 병합 후 처리

검토 기록과 오늘할일만 추가한 커밋의 필수 검사, 정책 판정과 최신 devel 병합 가능 여부를 확인한 뒤 셀프 리뷰를 게시한다. 병합 뒤 실행 시간 자료 게시 결과와 동기화를 확인하고 #5447에 실측 근거와 종료 결과를 남긴다. 메인테이너가 직접 제출한 PR이므로 별도의 원 기여자 PR은 없다.
