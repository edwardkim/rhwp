# PR #10979 검토 — 표와 다른 개체가 놓인 줄의 높이

## 최종 판정

**승인**

아래 원본 변경을 통합 후보에서 검증했다. 검증한 코드와 입력은 `86adadace9dd`이다. 통합 PR의 최신 CI 통과와 충돌 여부, 작업지시자의 병합 승인을 확인한 뒤 병합한다.

## 반영 범위

[turbobit의 원 PR](https://github.com/edwardkim/rhwp/pull/10979)에서 검토한 head는 `79bc5fb9b3327617289d5934c9f9920f5fa705f2`이다. [통합 검토 기록](../assets/layout9-20261228/README.md)의 기준판과 후보에서 확인했다. 원 저자와 커밋 메시지를 보존했다. 체리픽과 리베이스에서 충돌은 없었다.

| 순서 | 원본 커밋 | 통합 커밋 |
| ---: | --- | --- |
| 5 | `987b04405b4ea37b925af3a0584a137a8714c0b1` | `109a48f2fa93928100438b28012f801be53e0075` |
| 6 | `79bc5fb9b3327617289d5934c9f9920f5fa705f2` | `977da45e4a7255f98ccedc14f2948271ec7e5721` |

## 조판 원칙과 구현 검증

[이슈 #10910](https://github.com/edwardkim/rhwp/issues/10910)의 측정 기준은 표만 있는 줄의 뒤 문단이다. 표와 각주·책갈피·누름틀·수식을 같은 줄에 둔 경우를 표 단독 배치와 대조했다. 줄 안의 개체 순서가 바뀌어도 표의 점유 높이가 빠지지 않아야 한다. 저장 줄 기록을 다시 만드는 경우도 HWP와 HWPX 재열기로 확인했다.

별도 선행 PR은 없다. #10980과 줄 구성 경로를 공유하므로 넓은 표가 다음 줄에 놓이는 경우를 함께 확인했다.

[`issue_10910_edited_object_line_heights`](../../../tests/cases/issue_10910_edited_object_line_heights.rs) 3건 통과. [메인테이너 보정과 반례](../assets/layout9-20261228/README.md)는 `f4b32307ad25`, 회귀 검사는 `ee356aa0626e`에 반영했다.

| 인쇄 대조 문서 | 쪽수 | Native 최저 | fresh WASM 최저 |
| --- | ---: | ---: | ---: |
| table-line-heights | 1 | 99.15% | 99.21% |

[입력·독립 Print PDF](../assets/layout9-20261228/inputs.tsv)와 [전체 페이지 값](../assets/layout9-20261228/source-pages.tsv)을 확인했다. 기준판보다 낮아진 쪽과 쪽수 불일치는 없다. 제출값보다 낮은 쪽이 없다.
