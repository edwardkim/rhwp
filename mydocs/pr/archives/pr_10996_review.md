# PR #10996 검토 — 공백 문단에 붙은 두 표의 배치

## 최종 판정

**승인**

아래 원본 변경을 통합 후보에서 검증했다. 검증한 코드와 입력은 `86adadace9dd`이다. 통합 PR의 최신 CI 통과와 충돌 여부, 작업지시자의 병합 승인을 확인한 뒤 병합한다.

## 반영 범위

[planet6897의 원 PR](https://github.com/edwardkim/rhwp/pull/10996)에서 검토한 head는 `dd826b69b27ef62f114043bc75dc1f05d4d1beae`이다. [통합 검토 기록](../assets/layout9-20261228/README.md)의 기준판과 후보에서 확인했다. 원 저자와 커밋 메시지를 보존했다. 체리픽과 리베이스에서 충돌은 없었다.

| 순서 | 원본 커밋 | 통합 커밋 |
| ---: | --- | --- |
| 22 | `dd826b69b27ef62f114043bc75dc1f05d4d1beae` | `91b1f420c50bbc74b94763038e320182c444f125` |

## 조판 원칙과 구현 검증

[이슈 #10964](https://github.com/edwardkim/rhwp/issues/10964)에서 공백만 있는 줄도 점유 높이를 가질 수 있다. 구리시 기부자 예우 카드의 앞면 표가 차지한 공간 다음에 인라인 뒷면 표를 배치한다. 뒤 문단이 있는 HWPX와 두 표가 같은 문단에 붙은 3쪽 대조 문서를 확인했다.

별도 선행 의존성은 없다. #10980의 보정은 글이 있는 줄에만 적용하므로 공백 문단을 독립적으로 대조했다. 앞면과 뒷면을 분리한 뒤 남는 글자 겹침 한 건은 ‘구리시장’ 위 직인으로 한컴 Print에서도 보인다.

[`issue_10964_whitespace_host_float_then_inline_table`](../../../tests/cases/issue_10964_whitespace_host_float_then_inline_table.rs) 2건 통과. [메인테이너 보정과 반례](../assets/layout9-20261228/README.md)는 `f4b32307ad25`, 회귀 검사는 `ee356aa0626e`에 반영했다.

| 인쇄 대조 문서 | 쪽수 | Native 최저 | fresh WASM 최저 |
| --- | ---: | ---: | ---: |
| coanchored_float_tac_order | 3 | 99.61% | 99.69% |
| donor_courtesy_card | 1 | 100.00% | 99.99% |
| donor_courtesy_card_following_text | 1 | 99.99% | 99.99% |

[입력·독립 Print PDF](../assets/layout9-20261228/inputs.tsv)와 [전체 페이지 값](../assets/layout9-20261228/source-pages.tsv)을 확인했다. 기준판보다 낮아진 쪽과 쪽수 불일치는 없다. 제출값보다 낮은 9건은 같은 환경에서 원 head를 다시 빌드해 확인했다. 후보와 원 head의 PNG 해시가 전부 일치했다. [쪽별 수치와 재측정](../assets/layout9-20261228/drops.tsv)에서 PR 번호 10996을 확인할 수 있다.
