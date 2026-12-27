# PR #10942 리뷰 — 그림 틀의 여백과 OLE 비트맵 채움을 한글 인쇄본에 맞춤 (문서 #873)

## 최종 판정

**메인터너 보정 후 수용 가능 — 그림 틀·캡션과 글머리표 전진 범위의 로컬 검증 완료.**

원 기여의 그림 처리를 보존했다. 추가 보정은 `1fc909bc87`이며 `29de188815`에서 적용 범위를 좁히고 `6b3a18fbfd`에서 내부 판정값을 JSON에서 제외했다. [통합 PR #10961](https://github.com/edwardkim/rhwp/pull/10961)의 코드 후보 `94db4e76b456`에서 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/52085050352/job/161059319106)와 [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/52088618474)가 통과했다. [통합 검토](pr_10961_review.md)에서 확인 범위와 남은 조건을 설명한다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR·기여자 | [#10942](https://github.com/edwardkim/rhwp/pull/10942) · planet6897 · 4커밋, 37파일 |
| 원 head | `ae28f65bafa530fa624fd02349aca27f7b7d93a2` · `task/873-picture-frame` |
| 접수 당시 devel | `5b180ce8d7772227a3bf285ff3c542149c748371` |
| 통합 기준·코드 후보 | `5b180ce8d7772227a3bf285ff3c542149c748371` → `6b3a18fbfdc27afd693715f12775093b2fa25c0e` |
| 연결 이슈 | Refs planet6897/rhwp-issue-docs#873 |
| 접수 상태 | Open, 일반 PR, MERGEABLE. 리뷰어 미지정 확인 후 jangster77 지정. [원 CI](https://github.com/edwardkim/rhwp/actions/runs/52057493966) 성공 33, 생략 7, 중립 0. |

## 변경과 검토 범위

OLE 비트맵의 틀 채움과 셀 안 그림의 위 여백, 그림 내부 폭에 맞춘 위·아래 캡션을 확인했다. 제출한 15쪽의 92.65%와 92.78%는 별도의 글머리표 문제였다. 한컴 2020 PDF에서 글머리표와 뒤 본문 사이 거리가 6.72px였고 기준판은 14.6px였다. 메인터너가 한컴바탕으로 대체되는 기호 폭과 잉크를 함께 적용해 6.7px로 맞췄다.

누적 적용 시 각 원본과 체리픽 커밋의 대응은 `65d34990e3` → `1e6e5c07fb` · `20c0f3fbec` → `776d2b9a7b` · `a736da75c2` → `fe41cae1b9` · `ae28f65baf` → `9040546abd`이다. 각 적용 결과를 사전 병합 시뮬레이션의 트리와 대조했다.

## 검증 입력과 결과

docs_873_picture_frame에서 그림 채움·위 여백·캡션과 글머리표 다음 본문 전진을 검사했다. #8856의 전각 유지 조건도 대조한다.

[통합 검증 기록](../assets/integration_10920_10946_20261227/README.md)에 실행 조건·결과·미검증 범위를 정리했다. 실행 중 로그 경로는 `output/pr-review/integration-10920-10946-20261227/logs/`다. 병합 후에는 위 검증 기록을 참조한다.

## 시각 증적과 남은 차이

[입력 문서](../../../samples/docs873/road-hierarchy.hwp)와 [한컴 2020 Hancom PDF 인쇄본](../../../pdf/docs873/road-hierarchy-2020.pdf)을 96 DPI에서 비교한다. 지표는 2px 이웃의 색상 경계 보정 전 raw 실루엣 일치율이다. 소수 둘째 자리로 표시한 쪽별 값으로 판정한다. 아래 단위는 %다.

| 경로 | 쪽 | devel | 제출 | 원 head 재측정 | 통합 |
| --- | ---: | ---: | ---: | ---: | ---: |
| native | 15 | 92.87 | 92.65 | 92.87 | 99.74 |
| native | 21 | 99.17 | 97.54 | 99.17 | 99.17 |
| native | 45 | 68.54 | 100.00 | 99.99 | 99.99 |
| native | 46 | 80.88 | 100.00 | 99.99 | 99.99 |
| native | 47 | 81.44 | 99.98 | 99.97 | 99.97 |
| native | 51 | 98.71 | 98.70 | 98.71 | 98.71 |
| native | 52 | 97.98 | 99.98 | 99.97 | 99.97 |
| wasm | 15 | 93.00 | 92.78 | 93.00 | 99.82 |
| wasm | 21 | 99.20 | 98.99 | 99.20 | 99.20 |
| wasm | 45 | 99.99 | 100.00 | 99.99 | 99.99 |
| wasm | 46 | 80.98 | 100.00 | 99.99 | 99.99 |
| wasm | 47 | 81.51 | 99.98 | 99.97 | 99.97 |
| wasm | 51 | 98.70 | 98.76 | 98.70 | 98.70 |
| wasm | 52 | 97.99 | 100.00 | 99.97 | 99.97 |

원 PR 제출표 [Native](https://github.com/planet6897/rhwp/blob/ae28f65bafa530fa624fd02349aca27f7b7d93a2/mydocs/pr/assets/issue_873_picture_frame/road-native-fixed.tsv) · [WASM](https://github.com/planet6897/rhwp/blob/ae28f65bafa530fa624fd02349aca27f7b7d93a2/mydocs/pr/assets/issue_873_picture_frame/road-wasm-fixed.tsv).

[Native 전쪽](../assets/integration_10920_10946_20261227/road-native.tsv) · [fresh WASM 전쪽](../assets/integration_10920_10946_20261227/road-wasm.tsv). 임시 위치는 `output/pr-review/integration-10920-10946-20261227/claims-road/`다. [제출표보다 낮았던 쪽 재검사](../assets/integration_10920_10946_20261227/rechecked.tsv)에서 원 head와 통합 후보의 같은 환경 출력이 일치했다. 입력·인쇄본·글꼴 공급·실행 조건은 [통합 검증 기록](../assets/integration_10920_10946_20261227/README.md)에서 확인할 수 있다.

제출본의 15쪽과 21쪽을 구분했다. 21쪽 Native는 동일 조건의 기준판에서도 99.17%였다. 15쪽은 원본을 같은 조건으로 출력해도 98%에 못 미쳐 [글머리표와 첫 글자의 거리](../assets/integration_10920_10946_20261227/analysis.md)를 분석하고 보정했다. 45·46쪽 Native는 제출 100.00%와 0.01%p 차이가 남지만 이 Mac에서 원 head도 99.99%였다. 소수점 차이를 그림 누락으로 간주하지 않고 그림 틀과 본문을 따로 확인했다.

native 15쪽 [나란히 보기](../assets/integration_10920_10946_20261227/road/native/review_015.png) · [겹쳐 보기](../assets/integration_10920_10946_20261227/road/native/overlay_015.png)

native 45쪽 [나란히 보기](../assets/integration_10920_10946_20261227/road/native/review_045.png) · [겹쳐 보기](../assets/integration_10920_10946_20261227/road/native/overlay_045.png)

native 46쪽 [나란히 보기](../assets/integration_10920_10946_20261227/road/native/review_046.png) · [겹쳐 보기](../assets/integration_10920_10946_20261227/road/native/overlay_046.png)

native 47쪽 [나란히 보기](../assets/integration_10920_10946_20261227/road/native/review_047.png) · [겹쳐 보기](../assets/integration_10920_10946_20261227/road/native/overlay_047.png)

native 52쪽 [나란히 보기](../assets/integration_10920_10946_20261227/road/native/review_052.png) · [겹쳐 보기](../assets/integration_10920_10946_20261227/road/native/overlay_052.png)

wasm 15쪽 [나란히 보기](../assets/integration_10920_10946_20261227/road/wasm/review_015.png) · [겹쳐 보기](../assets/integration_10920_10946_20261227/road/wasm/overlay_015.png)

wasm 45쪽 [나란히 보기](../assets/integration_10920_10946_20261227/road/wasm/review_045.png) · [겹쳐 보기](../assets/integration_10920_10946_20261227/road/wasm/overlay_045.png)

wasm 46쪽 [나란히 보기](../assets/integration_10920_10946_20261227/road/wasm/review_046.png) · [겹쳐 보기](../assets/integration_10920_10946_20261227/road/wasm/overlay_046.png)

wasm 47쪽 [나란히 보기](../assets/integration_10920_10946_20261227/road/wasm/review_047.png) · [겹쳐 보기](../assets/integration_10920_10946_20261227/road/wasm/overlay_047.png)

wasm 52쪽 [나란히 보기](../assets/integration_10920_10946_20261227/road/wasm/review_052.png) · [겹쳐 보기](../assets/integration_10920_10946_20261227/road/wasm/overlay_052.png)

## 조판 원칙 준수 검토

| 확인 항목 | 근거 |
| --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 원격 CI와 별개로 통합 코드에서 관련 검사와 전체 회귀를 수행했다. |
| 기존 이슈와 선행 구현 | 그림과 캡션의 기준 영역을 구별했다. OLE 비트맵은 원래 비율을 유지하느라 비었던 영역까지 채우고, 그림의 바깥 위 여백을 줄 안에 한 번만 반영한다. 캡션의 폭과 시작점은 그림 안 여백을 제외한 영역에서 구한다. |
| 구현 일반성과 측정·배치 | 한컴 인쇄본의 그림·캡션·글머리표 원점을 비교했다. |
| 선행 PR 보존 | 기준 브랜치의 변경과 원 커밋을 충돌 없이 누적했다. |
| 최종 출력과 분할·줄 소속 | 원본의 저장 버전과 글꼴 슬롯을 사용한다. U+2022의 전진과 도형이 같은 경로에서 결정되고 다른 기호 및 기존 구형 인쇄 조건은 유지된다. |
| 독립성·기준값·회귀 선행 조건 | 기존 보호 하한·골든 허용치는 그대로 유지했다. 데스크톱 인쇄본과 전쪽 비교표를 대조했다. |
| 확대 판독과 주장 범위 | 대표 그림과 전쪽 TSV를 위에 연결했다. |

## Merge 후 contributor PR comment 계획

planet6897님께 원 기여가 해결한 범위와 메인터너 보정 사유·전후 수치 및 그림을 설명한다. 통합 PR과 병합 SHA, CI, 이 검토 문서를 연결하고 반영 여부를 확인한 뒤 원 PR을 종료한다.
