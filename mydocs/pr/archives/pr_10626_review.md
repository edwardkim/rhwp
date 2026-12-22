# PR #10626 프런트엔드 npm 캐시 중복 저장 방지 검토

## 최종 판정

**승인.** postmelee의 [PR #10626](https://github.com/edwardkim/rhwp/pull/10626)은 [작성자 자체 검토](https://github.com/edwardkim/rhwp/pull/10626#pullrequestreview-6452758517)와 작업지시자 승인을 거쳐 2026년 12월 22일 12시 52분 31초(KST)에 devel로 병합했다. [#9911](https://github.com/edwardkim/rhwp/issues/9911)의 CI 변경이므로 옵션 2에 따라 검토 기록을 분리했다.

| 항목 | 확인 결과 |
| --- | --- |
| 검증한 코드 | `1d95a8484318a29ea20024a5babbd6445de433d0` · 파일 2개, 71줄 추가, 9줄 삭제 |
| 기준 커밋 | CI 시점 `2edbfad2c835dbf6c030ebbe1e11f17b02ae1e60`, 병합 직전 `962a25fa1499cf9fce808042050c692f27bca713` |
| 병합 | [2304f2b69422](https://github.com/edwardkim/rhwp/commit/2304f2b69422e580a830deb51fcd8fed4327a821) · 최신 기준의 모의 병합 트리와 실제 트리 `1b86ce23789da133b17a708274b9a8f459f70c24` 일치 |

## 변경과 검토 범위

같은 키와 버전의 npm 캐시가 PR 9개에 나뉘어 788,699,377바이트를 차지했다. 두 프런트엔드 작업에서 setup-node의 자동 저장을 끄고 기존 패키지 작업과 같은 npm 경로와 잠금 파일 5개의 순서를 사용했다. 잠금 파일 변경 시 일부 다운로드가 필요해도 각 작업의 npm ci는 그대로 실행한다.

저장은 devel 또는 main의 일반 수동 회귀에서 패키지 검사가 성공하고 정확히 일치하는 캐시가 없을 때만 허용했다. PR, 태그, 릴리스 등급 실행과 단위 검사에서는 저장하지 않는다. 기준 커밋이 전진한 동안 해당 워크플로와 정책 검사, npm 잠금 파일은 바뀌지 않았다. 변경은 CI 정의와 정책 검사에 한정돼 제품 조판·렌더링과 시각 검증 입력에는 영향이 없다.

## 검증 결과

| 구분 | 결과 |
| --- | --- |
| 로컬 | 기존 정의에서 새 정책 검사 실패를 재현했다. 변경 후 공백 검사와 actionlint, 워크플로 계약 검사 Python 377건·Node 231건, 추가 검사 Python 51건·Node 394건이 통과했다. |
| [포크 비교](https://github.com/postmelee/rhwp/actions/runs/50833412233) | 기존 방식으로 저장한 캐시를 두 작업이 정확히 복원했다. 잠금 파일에 공백을 추가한 대조군도 부분 복원과 설치에 성공했다. 추가 저장은 없었다. |
| [devel 수동 회귀](https://github.com/edwardkim/rhwp/actions/runs/50840909939/attempts/1) | 기존 정의로 npm 캐시 87,646,933바이트를 저장했다. 이 실행은 변경 후 저장 조건의 운영 실적에 포함하지 않았다. |
| [PR 패키지 작업](https://github.com/edwardkim/rhwp/actions/runs/50847006797/job/156934090974) | 정확한 키로 3초에 복원하고 패키지 설치를 11초에 마쳤다. 저장 단계는 생략됐고 PR 전용 캐시는 0개였다. |

[CI](https://github.com/edwardkim/rhwp/actions/runs/50847006797)는 성공 17개, 조건부 생략 7개였다. [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50847006749), [Adapter](https://github.com/edwardkim/rhwp/actions/runs/50847006765), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/50847006739)가 통과했다. [최초 정책 실행](https://github.com/edwardkim/rhwp/actions/runs/50847006226)은 시작 오류가 났지만 [후속 판정](https://github.com/edwardkim/rhwp/actions/runs/50851714998)과 최종 CI Impact Policy는 성공했다.

설치 실패나 의도하지 않은 저장이 재현되면 두 파일의 변경을 되돌린다.

[실행 시간 자료 게시](https://github.com/edwardkim/rhwp/actions/runs/50966950204/job/157342785675)에서 `published=true`와 병합 커밋에 일치하는 `sourceMergeSha`를 확인했다. [자료 커밋](https://github.com/edwardkim/rhwp/commit/4da9bc9928f90ae5c8d81be06309d90337fdc650)에 반영됐다.

## #9911 집중 개선 전후 비교

| 비교 구간 | PR 수 | 필수 Build & Test | 전체 검사 | 성공 작업의 러너 시간 합계 |
| --- | ---: | ---: | ---: | ---: |
| [#9926](https://github.com/edwardkim/rhwp/pull/9926) 이전 | 243 | 34분 14초 | 35분 9초 | 262분 26초 |
| [#10399](https://github.com/edwardkim/rhwp/pull/10399) 이후 | 106 | 25분 16.5초 | 28분 57초 | 211분 15.5초 |

2026년 11월 22일 0시(KST)부터 12월 16일의 초기 조사까지 수집한 자료 중 #9926 병합 전 CI를 시작한 PR과, #10399 병합 후 12월 22일 12시 50분(KST)까지 생성된 devel 대상 PR 185건 중 조건을 충족한 106건을 비교했다. 두 구간 모두 Dependabot을 제외하고 최종 커밋과 브랜치가 일치하며 CI 첫 시도에서 Archive를 실행하고 전체 검사도 성공한 PR을 집계했다.

각 열은 별도 중앙값이다. 대기 시간은 CI 생성부터 필수 검사와 전체 검사 각각의 완료까지다. 전체 검사에는 최종 정책 판정을 포함했다. 러너 시간은 병렬 작업별 실행 시간을 합산했다. Native Skia·프런트엔드 패키지·Canvas를 모두 실행한 경우에도 전체 검사 중앙값은 103건 36분 36초에서 45건 29분 6초로 줄었다. 실행 환경과 변경 유형의 차이가 있어 개별 수정의 효과를 합산하거나 이번 PR에 전체 단축분을 귀속하지 않는다.

## Merge 후 contributor PR comment 계획

원 PR에는 병합 커밋, 검토 기록, 실험과 실제 PR의 캐시 복원·저장 결과를 연결한다. 추적 이슈에는 검사 범위를 유지한 근거, 표본별 대기 시간과 러너 사용량, 수동·예약 실행의 차이를 구분해 게시한다. 제품 동작에 영향이 없어 페이지별 시각 증적은 해당하지 않는다.
