# PR #10921 검토 — EMF 글자의 기준점과 회전, 옛 수식의 글꼴

## 최종 판정

**승인** — [통합 PR #10981](https://github.com/edwardkim/rhwp/pull/10981)에 반영한 범위다.

메인테이너 보정을 포함했다. [8건 통합 검토](../assets/layout8-20261227/README.md)의 5번째 변경이다. [코드 후보 검사와 병합 조건](pr_10981_review.md)을 적용한다.

## 원본과 적용 순서

[planet6897의 원 PR](https://github.com/edwardkim/rhwp/pull/10921)에서 검토한 head는 `448c35c238ac5f2216823c10c2ea47101dfcf149`이다. 뒤에 적용한 #10937과 겹치는 텍스트 중첩 기준 파일에서 각 변경을 모두 보존했다. 별도 선행 PR에 의존하지 않는다. [변경 비교](../assets/layout8-20261227/patches.tsv)와 누적 후보 `99e960f6ee2ebf8d3b2fd3f713925b3a9d2241c2`에서 적용 결과를 확인했다.

| 순서 | 원본 커밋 | 통합 커밋 |
| ---: | --- | --- |
| 7 | `a17fbdca2c38ec6215e3ebf20eba6b5ac1b1533b` | `35de6c9e12451311689da02e2711f6be98a37237` |
| 8 | `1b62fceb43656abce3f9c4f2f384ba3001058cb0` | `0a9991944bac0f1a7ba5cd4f7186acbeb1f997dd` |
| 9 | `448c35c238ac5f2216823c10c2ea47101dfcf149` | `da81b92b52c78c3fe12c4f6f43638767102e6458` |

## 동작과 반례

[문서 이슈 #1252](https://github.com/planet6897/rhwp-issue-docs/issues/1252)의 EMF 정렬·회전과 다음 기준점, 이름이 비어 있는 구형 수식을 확인했다. HWP5의 빈 버전 필드와 출처가 있는 HWPX를 구분한다. 버전과 글꼴 필드가 모두 없는 저장 형식, 임의로 값만 비운 다른 형식과 구분했다. 기준판 저장본 두 형식을 후보로 각각 두 번 편집·저장·재열기했다. 수식 2개의 스크립트, 버전, 글꼴, 기본 크기와 편집한 텍스트가 유지됐다.

**메인테이너 보정** 전에는 단어별 위치를 사용하는 EMF 경로에서 Wingdings 화살표가 원래 문자로 남았다. 단어 위치 경로와 전체 문자열 경로 모두 `text_origin::display_text`로 표시 문자를 결정한다. 이동 폭 배열은 원문의 UTF-16 단위로 소비한다. 합성 EMF와 실물 자료를 포함한 회귀 7건이 통과했다.

산업활동 5·32쪽의 차트 글자, 80쪽 수식과 운문산 21쪽의 세로 글자를 인쇄본과 대조했다. 31쪽은 도표 축의 숫자와 범례 글자 폭이 다르다. 인쇄본에는 GulimChe가 있고 이 Mac의 시스템 글꼴 목록에는 없다. 그림 안 글꼴은 문서에 공급한 파일만으로 브라우저에서 동일하게 선택되지 않았다. 휴먼명조 TTF로 바꾼 별도 진단에서도 개선 폭은 0.02%p였다. 원 커밋과 후보의 해당 쪽 PNG가 두 경로 모두 일치한다.

천안 236쪽은 인쇄용 글꼴 환경을 적용했다. WASM에서 환경을 지정하지 않은 진단은 90.09%, 인쇄용 환경을 적용한 결과는 99.29%다. 두 입력 조건을 섞지 않았다. 보조 문서인 천안·연구 보고서·소비자물가 자료는 원 PR이 제출한 1·2·2쪽을 두 경로에서 대조했다. 소비자물가 17쪽의 글꼴 차이는 본문에도 있고 원 제출값도 98% 미만이다.

[회귀 검사 코드](../../../tests/cases/docs_1252_emf_text_origin.rs) · [통합 검사 결과](../assets/layout8-20261227/README.md#코드-검사)

## 한컴 인쇄본과 대조

[입력과 원 제출 TSV](../assets/layout8-20261227/inputs.tsv) · [쪽별 수치와 PNG 해시](../assets/layout8-20261227/source-pages.tsv) · [공급 조건](../assets/layout8-20261227/tools.tsv) · [측정 기록](../assets/layout8-20261227/manifests.tsv)

| 문서 | 경로 | 대조 쪽 수 | 제출 최저 | 원 head 최저 | 후보 최저 | 제출값 미달 |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| unm | native | 21 | 98.16% | [98.95%](../assets/layout8-20261227/raw/unm-native-head.tsv) | [98.95%](../assets/layout8-20261227/raw/unm-native-candidate.tsv) | 0 |
| unm | wasm | 21 | 98.23% | [98.29%](../assets/layout8-20261227/raw/unm-wasm-head.tsv) | [98.29%](../assets/layout8-20261227/raw/unm-wasm-candidate.tsv) | 6 |
| ind | native | 82 | 99.16% | [97.90%](../assets/layout8-20261227/raw/ind-native-head.tsv) | [97.90%](../assets/layout8-20261227/raw/ind-native-candidate.tsv) | 23 |
| ind | wasm | 82 | 99.14% | [97.76%](../assets/layout8-20261227/raw/ind-wasm-head.tsv) | [97.76%](../assets/layout8-20261227/raw/ind-wasm-candidate.tsv) | 56 |
| che | native | 1 | 99.29% | [99.33%](../assets/layout8-20261227/raw/che-native-head.tsv) | [99.33%](../assets/layout8-20261227/raw/che-native-candidate.tsv) | 0 |
| che | wasm | 1 | 99.21% | [99.29%](../assets/layout8-20261227/raw/che-wasm-head.tsv) | [99.29%](../assets/layout8-20261227/raw/che-wasm-candidate.tsv) | 0 |
| pri | native | 2 | 99.56% | [99.55%](../assets/layout8-20261227/raw/pri-native-head.tsv) | [99.55%](../assets/layout8-20261227/raw/pri-native-candidate.tsv) | 1 |
| pri | wasm | 2 | 99.57% | [99.55%](../assets/layout8-20261227/raw/pri-wasm-head.tsv) | [99.55%](../assets/layout8-20261227/raw/pri-wasm-candidate.tsv) | 2 |
| cpi | native | 2 | 96.42% | [96.50%](../assets/layout8-20261227/raw/cpi-native-head.tsv) | [96.50%](../assets/layout8-20261227/raw/cpi-native-candidate.tsv) | 0 |
| cpi | wasm | 2 | 96.37% | [96.35%](../assets/layout8-20261227/raw/cpi-wasm-head.tsv) | [96.35%](../assets/layout8-20261227/raw/cpi-wasm-candidate.tsv) | 2 |

두 경로 합계 216행에서 원 head와 후보를 같은 글꼴·인쇄 조건으로 다시 측정했다. PNG가 같은 행은 216개이고 원 head보다 점수가 낮아진 쪽은 없었다. 누락, 쪽수 불일치와 90% 미만은 없었다. 제출 수치보다 낮은 90행은 [쪽별 차이](../assets/layout8-20261227/drops.tsv)에서 제출값과 두 재측정값을 비교할 수 있다. [편람 HWPX Native 383쪽](../assets/layout8-20261227/handbook.tsv)에서도 제출값보다 낮은 쪽은 없었다.

[검토 이미지 103건의 픽셀 수치와 위치](../assets/layout8-20261227/panels.tsv) 중 대표 자료를 연결했다. 각 이미지는 왼쪽부터 후보, 한컴 인쇄본, 겹침 비교 순서다.

[ind native 5쪽](../assets/layout8-20261227/closing/ind-native-005.png) · [ind native 31쪽](../assets/layout8-20261227/closing/ind-native-031.png) · [ind native 32쪽](../assets/layout8-20261227/closing/ind-native-032.png) · [ind native 80쪽](../assets/layout8-20261227/closing/ind-native-080.png) · [ind wasm 31쪽](../assets/layout8-20261227/closing/ind-wasm-031.png) · [unm native 21쪽](../assets/layout8-20261227/closing/unm-native-021.png) · [che wasm 236쪽](../assets/layout8-20261227/closing/che-wasm-236.png) · [cpi wasm 17쪽](../assets/layout8-20261227/closing/cpi-wasm-017.png)

## 후속 확인

통합 PR 병합 뒤 원 PR에 반영 범위와 검증 결과를 알리고 종료 여부를 확인한다.
