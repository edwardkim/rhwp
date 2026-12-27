# PR #10961 검토 — 중첩 표와 그림의 인쇄 위치, 한글 입력과 숨은 탭 대기

## 최종 판정

**메인터너 보정 후 수용 가능.** jangster77의 [통합 PR #10961](https://github.com/edwardkim/rhwp/pull/10961)에서 착수 시 미지정이던 일반 PR 6건을 검토했다. 다섯 건은 승인했다. 그림 틀을 고친 #10942에는 별도로 확인된 15쪽 본문 밀림을 보정했다.

| 원 PR 검토 | 기여자 | 반영 내용 | 판정 |
| --- | --- | --- | --- |
| [#10920](pr_10920_review.md) | planet6897 | 숨은 탭의 문서 열기 진행률 대기 해제 | 승인 |
| [#10941](pr_10941_review.md) | planet6897 | 한 칸 부모 표의 중첩 행 분할과 링크 첫 공백 | 승인 |
| [#10942](pr_10942_review.md) | planet6897 | OLE 비트맵 채움·그림 위 여백·캡션 위치 및 15쪽 글머리표 전진 보정 | 메인터너 보정 후 수용 가능 |
| [#10943](pr_10943_review.md) | seo-rii | 첫 IME 조합 취소 시 무관한 앞 구역 조판 재사용 | 승인 |
| [#10944](pr_10944_review.md) | seo-rii | 구역 첫 줄 연속 입력에서 미주 재배치 생략 | 승인 |
| [#10946](pr_10946_review.md) | seo-rii | 본문 커서에서 다음 한글 입력에 쓸 글자 서식 예약 | 승인 |

## 검증 범위와 결과

- 기준 `5b180ce8d7772227a3bf285ff3c542149c748371` 위에 [13개 커밋](../assets/integration_10920_10946_20261227/applied.tsv)을 순서대로 체리픽했다. 제출 전 각 원 head가 바뀌지 않았음을 확인했다. GitHub가 검사한 base는 `63b45df711f4c6dd42805ca0a313eba2854337f6`다.
- [검증 기록](../assets/integration_10920_10946_20261227/README.md)과 [구현 검토](pr_10961_review_impl.md)에 초기 반례와 교정 범위를 포함했다. 전체 Rust 16,281건, Skia 4,260건, 새 HWP 2개를 명시한 별도 보안 검사 6건이 통과했다. 최신 기준과 합친 Studio는 3,108건 통과, 2건 제외다.
- 독립 인쇄본 두 개의 Native·fresh WASM 총 212쪽 최저는 98.58%다. [작성자 제출표보다 낮았던 116건](../assets/integration_10920_10946_20261227/rechecked.tsv)은 동일한 환경에서 원 PR을 다시 출력했을 때 통합본과 PNG가 모두 일치했다. [보호문서 5,264건](../assets/integration_10920_10946_20261227/protected.tsv)은 한 건에 동일 환경의 리뷰 하한을 적용했다. 공식 정본은 유지했다.

## GitHub Actions

[코드 제출본](https://github.com/edwardkim/rhwp/commit/94db4e76b456e8760a5e3fe2636355f412917594) `94db4e76b456e8760a5e3fe2636355f412917594`에서 성공 34건, 조건부 생략 7건이었다. [CI preflight](https://github.com/edwardkim/rhwp/actions/runs/52085050352/job/161050561169), [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/52085050352/job/161059319106), [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/52088618474), [Canvas visual diff](https://github.com/edwardkim/rhwp/actions/runs/52085049963/job/161050609717), [Native Skia tests](https://github.com/edwardkim/rhwp/actions/runs/52085050352/job/161050657476), [Frontend package gates](https://github.com/edwardkim/rhwp/actions/runs/52085050352/job/161050657497), [Rust CodeQL](https://github.com/edwardkim/rhwp/actions/runs/52085050170/job/161050967105)을 확인했다.

문서만 추가한 뒤 최종 head의 검사와 원 PR의 최신 상태를 확인하고 병합한다. 병합 SHA에 고정한 증적을 #10834·#10914·#10915와 각 원 PR에 게시하고 리뷰 요청 및 종료 상태를 확인한다. Refs로 연결한 입력 관련 이슈에는 위 표의 범위만 반영했다.
