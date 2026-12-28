# PR #10979 검토 — 표와 다른 개체가 놓인 줄의 높이

## 최종 판정

**승인**

아래 원본 변경을 통합 후보에서 검증했다. 검증한 코드와 입력은 `86adadace9dd`이다. [통합 PR #11070](https://github.com/edwardkim/rhwp/pull/11070)의 [코드 제출본 `7bc15a150148`의 CI](https://github.com/edwardkim/rhwp/actions/runs/52259450797)가 통과했다. 최종 문서 커밋의 검사와 병합 가능 여부를 다시 확인한다.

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

## Merge 후 contributor PR comment 계획

원 head와 위 커밋 대조표를 기준으로 [통합 검토](pr_11070_review.md)의 병합 SHA, 원 저자, 보정 범위와 검증 결과를 Comment 리뷰에 남긴다.

표와 각주·책갈피·누름틀·수식이 함께 있는 줄에서도 표 높이가 반영됐습니다. 개체 순서를 바꾼 경우와 두 형식으로 다시 연 경우에 뒤 문단이 표 아래에 남았습니다.

독립 인쇄본과 대조한 아래 2개 출력의 [판독·겹침 이미지](../assets/layout9-20261228/closing/)를 병합 SHA에 고정한다. [전체 수치](../assets/layout9-20261228/closing.tsv)의 pixel match와 visual_accuracy_proxy_percent는 자동 일치율 보조값이다. 최종 판정에는 위 본문·개체 관계와 원본 대조를 함께 적용했다.

| 입력과 쪽 | 경로 | 픽셀 일치율(%) | 내용 픽셀 일치율(%) | 실루엣(%) |
| --- | --- | ---: | ---: | ---: |
| table-line-heights 1쪽 | [native](../assets/layout9-20261228/closing/native/table-line-heights-001.png) · [겹침](../assets/layout9-20261228/closing/native/table-line-heights-001-overlay.png) | 98.18357 | 37.38101 | 99.15 |
| table-line-heights 1쪽 | [wasm](../assets/layout9-20261228/closing/wasm/table-line-heights-001.png) · [겹침](../assets/layout9-20261228/closing/wasm/table-line-heights-001-overlay.png) | 97.96603 | 31.93855 | 99.21 |
