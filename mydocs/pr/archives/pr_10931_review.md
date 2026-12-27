# PR #10931 리뷰 — 다단 설정의 간격 보존

## 최종 판정

**메인터너 보정 후 수용 가능**. 기여자의 간격 보존 경로를 유지하고 검사 근거를 보완했다. 한국어·영어 40건에서 설정을 그대로 확인하거나 단 수만 변경하면 기존 간격을 보존하고, 직접 변경한 간격은 HWP·HWPX에 두 차례 저장한 뒤에도 유지했다.

- 누적 순서 5/7. 원 커밋 `a80c54dc80a83e9e0d251682ba0ca5054c557055`을 `8bab7024b2674bfcdd6d77f5b47bb23918221ed5`에 병합해 보존했다. 일곱 원본은 개별 적용이 가능하다. #10933 통합 시 #10929와 겹친 한국어·영어 카탈로그에서 두 변경을 모두 유지했다.
- 보완 커밋 `cb2899fdb1d7914484a806466b6fa20221a891c6`. [보완 계획](dragonnite1221_20261227_review_impl.md)과 [최종 로컬 검증](../assets/dragonnite1221-20261227/correction/README.md)에 원본과 수정 결과를 구분했다. 수용 대상은 보완을 포함한 통합본이다.

[통합 PR #10952](https://github.com/edwardkim/rhwp/pull/10952)의 코드 제출본 `688d1becef7f199003839762f71d3fc605e8af54`에서 [CI](https://github.com/edwardkim/rhwp/actions/runs/52077614917)와 [최종 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/52080798410)가 성공했다. [셀프 리뷰와 잔여 조건](pr_10952_review.md)에 검사별 범위를 정리했다.

## 보완 전 원 PR 판정

**머지 보류 — 다단 설정 기능은 통과했다. 새 검사 파일의 입력과 검증 근거를 첫머리에 보완해야 한다.**

## 접수 정보

| PR | 작성자 | 대상 | 변경 파일 | 줄 변화 | 개별 병합 상태 |
| --- | --- | --- | ---: | ---: | --- |
| #10931 | dragonnite1221-lgtm | devel | 4 | +217 / −8 | MERGEABLE / CLEAN |

- [원 PR #10931](https://github.com/edwardkim/rhwp/pull/10931)은 `dragonnite1221-lgtm:fix/column-settings-preserve-gap`에서 `edwardkim/rhwp:devel`로 제출했다. GitHub 자동 종료 대상은 없다.
- 일반 PR로 접수했다. 요청된 사용자와 팀이 모두 비어 있어 2026-12-27 14:51:11 KST에 `edwardkim` 단독 지정을 재확인했다. 지정 전후 head는 `a80c54dc80a83e9e0d251682ba0ca5054c557055`로 같다.
- 로컬에서 기준 `5b180ce8d7772227a3bf285ff3c542149c748371`에 개별 병합한 트리는 `2a18e4f9a42912033d8ee805e4d2166797b79a1a`다. 충돌과 공백 오류가 없다.
- 원 커밋을 유지한 로컬 검토본은 `79d825022ccde820aa82ce9fce7105b20946894e`다. #10927 → #10930 → #10928 → #10929 → #10931 → #10932 → #10933 순으로 합쳤다. 이 순서는 검토 재현용이다.

## 검토 범위와 실행 결과

- `ColumnSettingsDialog`가 원래 단 간격을 기억하고, 화면 표시가 그대로면 반올림하기 전의 정수를 사용한다. 값이 모두 같으면 쓰기와 실행 취소 기록을 만들지 않는다. 단 수만 변경할 때도 간격을 유지한다. 엔진의 단 폭 계산이나 줄 배치 방식에는 변경이 없다.
- 개별 병합본과 누적본에서 각각 Chrome 159 한국어·영어 40건을 통과했다. 2단 간격 2,288 HWPUNIT가 8.1mm로 표시된 상태로 확인하면 쓰기 0회였다. 단 수만 3으로 바꿔 HWP·HWPX로 다시 열어도 2,288로 보존됐다. 5.5mm로 직접 바꾸면 두 형식 모두 1,559였다.
- 단 수 범위, 빈 값, 음수, 표현 범위 밖 간격, 단별 너비가 필요한 설정, 읽기·쓰기 실패, 재시도, 취소와 실행 취소·다시 실행도 확인했다. 오류는 입력을 유지하며 안내했다.
- `samples/issue10074/10074-2col-same.hwpx`의 단 설정을 그대로 확인했다. 두 언어에서 2단·간격 1,134와 변경 상태가 그대로였고, 확인 전후 한 쪽의 SVG SHA-256은 모두 `ff833aeab6ab5a38040067d171686c88c9c6c16d683f11f6d29a7f462594e527`이었다. 이 대조는 미수정 문서가 바뀌는지 확인한 것으로 인쇄 일치율을 나타내지 않는다.
- 이전 커밋 `11eb181ab9`의 테스트에 남은 [CodeQL 의견](https://github.com/edwardkim/rhwp/pull/10931/files)은 `a80c54dc80`에서 문자열 포함 검사로 바뀌었다. 경고 630의 이 PR 병합 참조 인스턴스가 `fixed`임을 재조회했다.

## 증거와 보완 조건

- [검토본과 실행 결과](../assets/dragonnite1221-20261227/README.md)와 [공개 입력의 출처·SHA-256](../assets/dragonnite1221-20261227/inputs.tsv)을 대조했다. 합성 입력은 위 재현 절차를 따른다.
- [비시각 검사 기록 규칙](../../manual/pr_review/visual_fixture_evidence.md#회귀-테스트-파일-첫머리의-측정-근거)에 따라 `rhwp-studio/tests/column-settings-confirm.test.ts` 첫머리에 검사 유형, 갱신 일시, 입력과 기대 동작의 근거, 쪽별 실루엣 측정을 적용하지 않는 이유를 기록한다. 다른 문서의 점수는 인용하지 않는다.
- 검토 과정에서 기여자 브랜치를 수정하지 않았다. 보완 후에는 이 PR의 동작과 변경 범위에 맞는 회귀 검사를 새 커밋에서 재확인한다.

## 최초 검토 시점의 원격 상태

- 제출 SHA의 [CI](https://github.com/edwardkim/rhwp/actions/runs/52062346781)와 [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/52062346740)이 성공했다. `Build & Test`와 `CI Impact Policy`의 최종 상태도 성공이다. 프런트엔드 Canvas 검사 대상이다. Rust 전체 회귀를 실행한 것으로 집계하지 않았다.
- 초기 `pull_request_target` 실행에 `startup_failure` 기록이 남아 있다. 판정 근거는 현재 원 커밋에 게시된 [정책 감사 결과](https://github.com/edwardkim/rhwp/actions/runs/52064820005)다.
- 로컬 판정과 GitHub 승인 리뷰는 별도다. 원격 댓글·승인 리뷰·병합은 실행하지 않았다. 조치 직전에 최신 기준, 원 head와 검사 결과를 재확인한다.
