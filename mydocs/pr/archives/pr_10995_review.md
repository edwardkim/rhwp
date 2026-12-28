# PR #10995 검토 — 농식품부 제안요구서의 표 조각 소속

## 최종 판정

**승인**

아래 원본 변경을 통합 후보에서 검증했다. 검증한 코드와 입력은 `86adadace9dd`이다. 통합 PR의 최신 CI 통과와 충돌 여부, 작업지시자의 병합 승인을 확인한 뒤 병합한다.

## 반영 범위

[seo-rii의 원 PR](https://github.com/edwardkim/rhwp/pull/10995)에서 검토한 head는 `24558b969a1fd628903336d052a3e48b774822bb`이다. [통합 검토 기록](../assets/layout9-20261228/README.md)의 기준판과 후보에서 확인했다. 원 저자와 커밋 메시지를 보존했다. 체리픽과 리베이스에서 충돌은 없었다.

| 순서 | 원본 커밋 | 통합 커밋 |
| ---: | --- | --- |
| 19 | `b007625ca9b7cf525cb2aa5f0cdcc3000eaf27ed` | `ed28a9df70244b829e753955893fa04c80c5d62f` |
| 20 | `edbf70bb02162eb8da9b69a16685fe5ac9d24ace` | `76c9e616908d3bafa088162e163e047e951fd553` |
| 21 | `24558b969a1fd628903336d052a3e48b774822bb` | `645059b7ad156701381daa5466404adfa94d533c` |

## 조판 원칙과 구현 검증

[관련 이슈 #8302](https://github.com/edwardkim/rhwp/issues/8302)와 [기존 HWPX 수정 #10190](https://github.com/edwardkim/rhwp/pull/10190)을 확인했다. `row_physical_band.rs`에서 HWPX 저장 줄을 이어받은 HWP의 원점·되감김에 같은 조각 경계를 적용한다. 편집하거나 재분할한 줄과 실제 높이가 예산을 넘는 경우를 저장 줄과 구분한다.

29쪽이라는 전체 쪽수만으로는 제목이 한 쪽씩 당겨지는 문제를 알 수 없다. 4번 과제 제목이 8쪽, 난방·환경관리 문장이 9쪽에 남는지 HWP와 HWPX를 번갈아 저장하며 검사했다. #10993의 버전 보존과 함께 검증했다.

[`mafra_stored_row_fragment`](../../../tests/cases/mafra_stored_row_fragment.rs) 3건 통과. [메인테이너 보정과 반례](../assets/layout9-20261228/README.md)는 `f4b32307ad25`, 회귀 검사는 `ee356aa0626e`에 반영했다.

| 인쇄 대조 문서 | 쪽수 | Native 최저 | fresh WASM 최저 |
| --- | ---: | ---: | ---: |
| mafra | 29 | 99.80% | 99.79% |
| mafra-source | 29 | 99.80% | 99.79% |

[입력·독립 Print PDF](../assets/layout9-20261228/inputs.tsv)와 [전체 페이지 값](../assets/layout9-20261228/source-pages.tsv)을 확인했다. 기준판보다 낮아진 쪽과 쪽수 불일치는 없다. 제출값보다 낮은 4건은 같은 환경에서 원 head를 다시 빌드해 확인했다. 후보와 원 head의 PNG 해시가 전부 일치했다. [쪽별 수치와 재측정](../assets/layout9-20261228/drops.tsv)에서 PR 번호 10995을 확인할 수 있다.

[원 PR이 제출한 편람 383쪽과 공통 문서 8행](../assets/layout9-20261228/protection-submitted.tsv)도 후보와 대조했다. 하락한 값이 없다.
