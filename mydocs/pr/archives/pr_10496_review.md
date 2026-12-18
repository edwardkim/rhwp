# #7288 과대 셀의 쪽 경계 수용 검토

## 원인과 실제 인쇄 대조

[이슈 #7288](https://github.com/edwardkim/rhwp/issues/7288)의 2행 1열 문서에서 첫 행의 60개 글줄이 새 쪽 전체를 넘는 경우, 기존 1×1 셀 이월 예외를 통과하지 못해 현재 쪽부터 행 내부를 분할했다. 실제 한컴 2020 Hancom PDF는 첫 행을 다음 쪽으로 통째로 옮긴 뒤 용지 경계에서 잘라 그리고 다음 물리 쪽에는 둘째 행을 배치했다.

원본이 저장한 분할 증거 및 독립 자식 표의 예외를 존중하며, 단일 셀로 이루어진 일반 1열 구조에서 첫 행이 과대하고 후속 행이 새 쪽에 들어가는 경우에 기존 원자 행 이월을 적용한다.

| 입력 | Native 수정 전 | Native 수정 후 | fresh WASM 수정 전 | fresh WASM 수정 후 |
| --- | --- | --- | --- | --- |
| 60줄, 셀 단위 나눔 1쪽 | 0.00 | 100.00 | 0.00 | 100.00 |
| 60줄, 셀 단위 나눔 2쪽 | 82.04 | 100.00 | 82.06 | 100.00 |
| 60줄, 셀 단위 나눔 3쪽 | 16.07 | 100.00 | 16.08 | 100.00 |
| 20·60줄 나머지 대조군 전쪽 | 100.00 | 100.00 | 100.00 | 100.00 |

[원인과 전후 직접 측정](../assets/issue7288-oversized-cell/cause.md) · [Native](../assets/issue7288-oversized-cell/native-validation.json) · [WASM](../assets/issue7288-oversized-cell/wasm-validation.json).

고정형 새 회귀는 실제 Print의 초과 행이 2쪽에서 시작하고 3쪽에 둘째 행만 존재하는 것을 확인하며 행 원점 및 둘째 행 하단을 ±1px로 고정한다. 관계형 검사는 HWPX 재저장·재개방 후 60개 본문 줄 보존 및 다른 분할 모드의 실제 행 내부 분할 유지 여부를 확인한다.

해당 한컴 2020 PDF는 기존 영수증 전처리 표식에 따라 진단 인쇄로 사용한다. PNG 증적 및 동일 입력과 PDF의 해시를 보존했다. 실제 과대 행의 원자 프레임으로 인한 용지 경계 진단 1건은 독립 Print의 클리핑과 구분한다.

## 전체 회귀와 환경 검증

기존 최소 글꼴 실행에서는 테스트에 사용된 프로세스 번호와 동일한 원장이 이전 실행(11:10:49)에 이미 남아 `provenance_contract::every_json_envelope_carries_the_flag`가 중복 기록 exit 3을 반환했다. 제품 코드를 변경하지 않고 새 실행별 임시 디렉터리로 전체 검사를 실행해 해당 검사와 전체 15,466건을 모두 통과했다. 43건은 기존 skip, 554.386초. 최초 실패 및 재검사 로그는 로컬 검증 디렉터리에 보존한다.

[정본 보호 24종, Native/fresh WASM 5,264쪽](../assets/issue7288-oversized-cell/protected/comparison.json)은 공식 두 자리 값 하락·상승·누락 0건이며 후보 TSV의 SHA-256이 공식 TSV와 동일하다. [기여자 공통 보호 검사](../assets/issue7288-oversized-cell/contributor-gate/comparison.json) 8/8 통과. macOS 로컬 fresh WASM은 저장소 지침에 따른 `--no-opt` 패키지로 측정했다.

CI에서 지정한 Native Skia 라이브러리·회귀 모듈 4,257 PASS, 0 FAIL, 11 ignored. Rust/wasm Clippy, workspace build/Clippy, fmt, suite manifest, unit tiers를 포함한 순차 게이트 30/30 통과. [최종 로컬 검증 기록](../assets/issue7288-oversized-cell/validation.json).

## 최신 devel 보존

#10495 코드 head `b46bbb8909`의 기능은 이미 이전 후보의 부모에 포함됐다. 병합 `ab3961c060`으로 8개 커밋을 무충돌 리베이스했고 range-diff 8/8 동일. 리베이스 전후 완성 트리 차이는 오늘할일과 #10495 검토 문서의 archive 이동뿐이다. 소스·회귀·입력 PDF·글꼴 환경·검사 도구의 입력 동일성을 확인하여 앞선 실행 증거를 재사용한다. [리베이스 및 SHA 기록](../assets/issue7288-oversized-cell/validation.json).

## 정확한 code head CI

PR [#10496](https://github.com/edwardkim/rhwp/pull/10496)의 `fd22752d2e77ca99d06eea3b0f1ba3230a615d82` 검증 완료. [CI](https://github.com/edwardkim/rhwp/actions/runs/50218809735), [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/50218809637), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50218809553), [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/50218809819), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/50218809615), [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/50218809556), [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50224007584) 성공. Rollup 40개 (check 31 SUCCESS, 7 SKIPPED, CodeQL 요약 1 NEUTRAL 및 CI Impact Policy SUCCESS). CodeQL workflow의 실제 분석 4개 및 전체 결론 모두 성공. 문서-only 후행 head 검사 후 병합한다.
