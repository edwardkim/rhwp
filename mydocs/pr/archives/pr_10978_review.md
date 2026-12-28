# PR #10978 검토 — 그림과 책갈피를 바꾼 직후의 화면

## 최종 판정

**승인**

아래 원본 변경을 통합 후보에서 검증했다. 검증한 코드와 입력은 `86adadace9dd`이다. [통합 PR #11070](https://github.com/edwardkim/rhwp/pull/11070)의 [코드 제출본 `7bc15a150148`의 CI](https://github.com/edwardkim/rhwp/actions/runs/52259450797)가 통과했다. 최종 문서 커밋의 검사와 병합 가능 여부를 다시 확인한다.

## 반영 범위

[turbobit의 원 PR](https://github.com/edwardkim/rhwp/pull/10978)에서 검토한 head는 `37f4ee575c80fc0f4c9446334aa5d02187bf46fb`이다. [통합 검토 기록](../assets/layout9-20261228/README.md)의 기준판과 후보에서 확인했다. 원 저자와 커밋 메시지를 보존했다. 체리픽과 리베이스에서 충돌은 없었다.

| 순서 | 원본 커밋 | 통합 커밋 |
| ---: | --- | --- |
| 3 | `00f2509f94caf7933a3661c35193ebbc58244369` | `92671b117baea5670e5127cf02c8cc726a61f4bf` |
| 4 | `4210edfd74a4fffd4ce7be086f5359b9f1f8f315` | `9dbc0b3b09d741ea47b4cc48cabe5392b6dce7e3` |
| 23 | `cab31bcf3dcaa666189a729c84b7f783648b0e13` | `418765f468b0c7603748a2f7aa9be439c2264f84` |
| 24 | `37f4ee575c80fc0f4c9446334aa5d02187bf46fb` | `efc60888cbf1203a657d597a2470ed9e54c83765` |

## 조판 원칙과 구현 검증

[이슈 #10909](https://github.com/edwardkim/rhwp/issues/10909)의 그림·책갈피·색인 표시 변경을 확인했다. 삽입과 삭제로 인덱스가 달라지는 시점에 뒤 개체의 참조가 갱신돼야 한다. 떠 있는 그림을 수식 앞에 넣었을 때 그림은 하나이며 수식은 본래 문자열 위치에 남는다. 책갈피 앞뒤의 인라인 그림도 재열기 전부터 표시된다.

초기 후보에서 책갈피를 넣었을 때 네 문서의 편집 화면 쪽수가 달라졌다. 추가 두 커밋은 문자와 같은 위치 체계의 저장 줄을 책갈피와 함께 옮긴다. HWPX의 별도 좌표축, 어울림 수식, 줄이 전진하지 않는 기록은 다시 조판한다. 7개 문서의 두 번 삽입과 한 번 삭제, 두 수식의 저장 전후 출력을 [단계별로 대조](../assets/layout9-20261228/bookmarks.tsv)했다. #10977의 그림 삽입 순서 계산과 같은 경로를 함께 확인했다.

[`issue_10909_control_insert_refresh`](../../../tests/cases/issue_10909_control_insert_refresh.rs) 10건 통과. [메인테이너 보정과 반례](../assets/layout9-20261228/README.md)는 `f4b32307ad25`, 책갈피 측정 기록은 c8583f97dcb9에 있다. 혼합 표 회귀 검사는 `ee356aa0626e`에 반영했다.

| 인쇄 대조 문서 | 쪽수 | Native 최저 | fresh WASM 최저 |
| --- | ---: | ---: | ---: |
| control-insert-refresh | 1 | 99.99% | 100.00% |

[입력·독립 Print PDF](../assets/layout9-20261228/inputs.tsv)와 [전체 페이지 값](../assets/layout9-20261228/source-pages.tsv)을 확인했다. 기준판보다 낮아진 쪽과 쪽수 불일치는 없다. 제출값보다 낮은 쪽이 없다.

## Merge 후 contributor PR comment 계획

원 head와 위 커밋 대조표를 기준으로 [통합 검토](pr_11070_review.md)의 병합 SHA, 원 저자, 보정 범위와 검증 결과를 Comment 리뷰에 남긴다.

그림을 넣었을 때 그림이 한 번만 표시되고 뒤의 수식과 도형이 남습니다. 추가 두 커밋을 포함해 문서 7종에서 책갈피를 두 번 넣고 한 번 지운 매 단계의 편집 화면과 HWP·HWPX 재열기 쪽수가 일치했습니다. 수식 두 사례도 재조판 후 확인했습니다.

독립 인쇄본과 대조한 아래 2개 출력의 [판독·겹침 이미지](../assets/layout9-20261228/closing/)를 병합 SHA에 고정한다. [전체 수치](../assets/layout9-20261228/closing.tsv)의 pixel match와 visual_accuracy_proxy_percent는 자동 일치율 보조값이다. 최종 판정에는 위 본문·개체 관계와 원본 대조를 함께 적용했다.

| 입력과 쪽 | 경로 | 픽셀 일치율(%) | 내용 픽셀 일치율(%) | 실루엣(%) |
| --- | --- | ---: | ---: | ---: |
| control-insert-refresh 1쪽 | [native](../assets/layout9-20261228/closing/native/control-insert-refresh-001.png) · [겹침](../assets/layout9-20261228/closing/native/control-insert-refresh-001-overlay.png) | 99.28766 | 49.43426 | 99.99 |
| control-insert-refresh 1쪽 | [wasm](../assets/layout9-20261228/closing/wasm/control-insert-refresh-001.png) · [겹침](../assets/layout9-20261228/closing/wasm/control-insert-refresh-001-overlay.png) | 99.15622 | 41.68348 | 100.00 |
