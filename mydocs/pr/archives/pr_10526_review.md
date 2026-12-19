# PR #10526 리뷰 — 오래된 열린 이슈 10건 검토, 중첩 표 종료 줄 및 그림 어울림 편집 복원

## 최종 판정

**승인** — 최초 보고 원본에서 재현한 #7206과 #7484의 결함을 공통 조판·편집 경로에서 해결했습니다. 실제 원본 및 독립 한컴 2024 Hancom PDF Print 전쪽 비교, 반복 저장, 집중 및 전체 회귀를 확인했습니다.

## 검토 범위 및 원인

기준 `devel@b4dd686a08badf192d9e12061c4388451ebe3182`에서 등록일 순으로 #7169, #7206, #7219, #7282, #7353, #7376, #7440, #7441, #7484, #7499를 검토했습니다. [10건 판정·분석·증적](../assets/issues-oldest-batch03-20261219/README.md).

- #7206은 중첩 표의 같은 종료 여백이 두 번 차감되어 10쪽 마지막 줄이 사라졌습니다. 행 컷과 자식 투영의 종료 여백 소유를 동일하게 보정하고 2쪽의 동일 문단에서 그림과 오버레이 도형의 공통 원점을 사용하도록 수정했습니다. [원인](../assets/issues-oldest-batch03-20261219/issue7206-cause.md).
- #7484의 일반 입력과 빠른 로컬 입력에서 자리차지/어울림 그림의 배제 밴드가 사라지는 문제를 확인하고 실제 그림 프레임의 줄 회피를 보존했습니다. 별도로 초기 전수 회귀에서 발견한 기준 문자 12pt가 10pt로 축소되는 경로는 공통 기준 문자 크기 계산으로 보정했습니다. 한컴 독립 기준 높이를 유지하는 기존 검사와 실제 1200 HU 재저장 결과를 보존했습니다. 기존 좌우 한쪽 흐름 미지원 단위 검사는 실제 지원 정책을 검사하도록 수정했습니다. [원인·후속 회귀](../assets/issues-oldest-batch03-20261219/issue7484-cause.md).
- #7499의 공개 합성 원본 다섯 범위에서는 현재 증상이 재현되지 않습니다. C1a/C1b는 같은 합성 입력의 기본 Print 동작에 한정합니다. [재검증](../assets/issues-oldest-batch03-20261219/issue7499/README.md).
- #7282는 기존 2쪽 원본의 텍스트 겹침 검사가 통과했지만, 후속 KGS 3쪽의 낡은 저장 단 경계 및 본문 재조판 문제를 여전히 재현했습니다. 독립 한컴 2020 Print 자료까지 확보한 상태로 후속 범위를 유지합니다. 기타 이슈의 제보 원본·기대값 미확정 또는 별도 담당·설계 범위는 10건 원장에 기록했습니다.

## 최종 시각 판정

#7206 원본의 실제 형식은 HWP5입니다. 열기 이벤트 없는 기본 스크립트만 제거한 정규화본에서 21개 나머지 스트림의 해시가 모두 동일하며, 원본과 복제본의 Native·WASM PNG도 base/후보 각각 12/12 바이트 일치합니다. 한컴 2024 Print 영수증 전처리 없음, 12쪽으로 확인했습니다. 기존 2022 출력은 참고 기록으로 보존합니다.

| 검증 대상 | base | 최종 후보 |
| --- | ---: | ---: |
| #7206 Native (공식 2024, 12쪽 최저) | 90.68% | 98.70% |
| #7206 fresh WASM (공식 2024, 12쪽 최저) | 90.98% | 98.70% |
| #7484 Native 원본·실제 편집본 (9+9쪽) | 편집 1쪽 45.47% | 전쪽 100.00% |
| #7484 fresh WASM 원본·일반·로컬 입력 (9+9+9쪽) | 원본 정상, 편집에서 겹침 재현 | 전쪽 100.00% |

[공식 전쪽 TSV와 판정](../assets/issues-oldest-batch03-20261219/issue7206/official-2024/summary.json) · [10쪽 Native raw](../assets/issues-oldest-batch03-20261219/issue7206/official-2024/r4/native/raw-010.png) · [PDF](../assets/issues-oldest-batch03-20261219/issue7206/official-2024/r4/native/pdf-010.png) · [review](../assets/issues-oldest-batch03-20261219/issue7206/official-2024/r4/native/review-010.png) · [overlay](../assets/issues-oldest-batch03-20261219/issue7206/official-2024/r4/native/overlay-010.png).

[#7484 로컬 편집 실제 54개 물리 상태](../assets/issues-oldest-batch03-20261219/issue7484/actual-wasm-edit-geometry.json) · [1쪽 WASM raw](../assets/issues-oldest-batch03-20261219/issue7484/wasm-local/raw-001.png) · [review](../assets/issues-oldest-batch03-20261219/issue7484/wasm-local/review-001.png) · [overlay](../assets/issues-oldest-batch03-20261219/issue7484/wasm-local/overlay-001.png).

## 최종 로컬 검증

- Mac 최소 글꼴 전체 nextest 15,527 PASS/0 FAIL/43 skip, 집중 5/5.
- Native Skia 라이브러리 4,037 PASS/0 FAIL, CI와 동일한 통합 모듈 21종 220 PASS/0 FAIL. 생성 suite 매핑을 다시 준비해 최초 0건인 #2083의 실제 테스트 1건을 실행했습니다.
- fmt, diff, native/WASM32·workspace all-targets Clippy, workspace build, suite manifest 및 Print 영수증 확인 통과. 같은 제품 소스의 local fresh WASM no-opt 빌드 완료.
- 보호 48조건 5,264쪽 공식 TSV 하락·상승·누락 0, 공개 글꼴 공통 8/8 PASS. [보호 전쪽 검증](../assets/issues-oldest-batch03-20261219/protected/validation.json) · [로컬 검증 JSON](../assets/issues-oldest-batch03-20261219/validation.json).

## 원격 CI 및 병합 조건

코드 head `98313b3bb3d0fe22c0d0e3ce3b2780fe239b56f5`의 40개 상태 중 성공 34개·생략 6개, 실패 0개입니다. [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/50413738202) · [CI](https://github.com/edwardkim/rhwp/actions/runs/50413739058) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50413738175) · [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/50413738042) · [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/50413738241) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/50413738066) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50417093704). [확정 CI 기록](../assets/issues-oldest-batch03-20261219/code-ci.json). 최초 controller 기동은 실패했으나 후속 controller 및 동일 head의 필수 정책 상태가 성공했습니다.

문서 trailing head의 CI 성공 및 최신 mergeability를 확인한 뒤 병합합니다. #7206·#7484는 해결 대상으로 처리하며, #7499는 재검증 근거를 댓글에 첨부해 종료합니다. #7282는 독립 원본의 잔여 단 배치 범위를 계속 추적합니다.
