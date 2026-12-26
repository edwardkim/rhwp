# PR #10901 검토 — 본문 선택과 표 편집·쪽 넘김, 그림·글자 인쇄

## 최종 판정

**메인터너 보정 후 수용 가능.** [통합 PR](https://github.com/edwardkim/rhwp/pull/10901)에는 번호 순으로 적용한 여섯 기여가 포함된다. #10838과 #10875는 원 변경을 수용했다. 네 건은 추가로 드러난 반례를 보정했다.

| PR | 작성자 | 검토 판정 | 검토 범위 |
| --- | --- | --- | --- |
| [#10838](pr_10838_review.md) | anthem82 | 승인 | 저장 줄보다 길게 그려지는 본문을 양방향으로 선택하면 그려진 줄 전체를 강조하고 복사 범위도 유지한다. |
| [#10870](pr_10870_review.md) | planet6897 | 메인터너 보정 후 수용 가능 | 인라인 표 다음의 줄과 양각 글자에 대한 기여를 반영했다. 전쪽 대조 중 발견한 기호 폭, 저장 줄, 전화망 그림과 차트의 차이를 추가로 보정했다. |
| [#10871](pr_10871_review.md) | jwgo | 메인터너 보정 후 수용 가능 | 다른 문단을 편집할 때 앞 표의 저장 위치를 보존한다. 표 앞에 줄을 넣고 HWPX로 저장할 때 빈 줄 간격을 두 번 더하던 경로도 고쳤다. |
| [#10873](pr_10873_review.md) | planet6897 | 메인터너 보정 후 수용 가능 | 이어진 병합 칸이 처음 여는 행의 높이를 보존했다. 추가로 23쪽의 좁은 칸에서 음수 여백이 최소 폭을 넓혀 다섯 줄이 세 줄로 합쳐지던 문제를 고쳤다. |
| [#10875](pr_10875_review.md) | planet6897 | 승인 | 글상자 안의 인라인 사진 8장과 표 뒤의 본문이 각각 칸 정렬과 실제 점유 높이를 따른다. 두 문서 모두 별도 코드 보정 없이 통과했다. |
| [#10876](pr_10876_review.md) | planet6897 | 메인터너 보정 후 수용 가능 | 제목을 다음 본문과 함께 넘기는 원 변경을 반영했다. 두 인쇄본의 목차, 각주 앞 간격, 제목 기호와 서명선의 잔여 차이를 함께 보정했다. |

## 검증 범위

- jangster77이 제출한 `38e05151af86b30c5653cd55fa6ba5a431e57688`를 검토했다. 제품 코드의 실측 커밋은 `ea5ea3ba27`이다. 그 이후 입력·증적·검토 기록, 검사 주석과 인쇄본 쪽수 자료를 추가했고 제품 코드가 동일함을 대조했다.
- [보정 근거](pr_10901_review_impl.md)와 [검증 결과](../assets/integration_10838_10875_20261226/README.md)에 입력과 방법을 기록했다. 원 PR별 적용 SHA와 충돌 여부는 위 검토 문서에 있다.
- 격리한 macOS에서 집중 회귀 120건, 전체 16,178건이 통과했다. 43건은 건너뛰었다. 첫 실행에서 번들 글꼴의 상위 경로 확인이 차단됐다. 사용자 글꼴 차단을 유지하고 해당 경로의 메타데이터 조회를 허용한 뒤 같은 실행 파일에서 원인을 확인하고 전체를 다시 검사했다.
- 신규 인쇄본의 쪽수 등록과 주석 보완 뒤 검사 목록을 다시 생성했다. 검사 파일의 집합은 같았다. 쪽수·보안·저장 등 영향 검사 136건이 통과했다. Skia, fmt, Clippy, 워크스페이스, 문서·릴리스 검사와 Studio 타입 검사 및 테스트도 통과했다. Studio 테스트는 3,079건 통과, 2건 제외였다.
- [전쪽 대조](../assets/integration_10838_10875_20261226/pages.tsv)에서 31개 조합을 경로별로 1,145쪽씩 검사했다. Native 최저 98.04%, fresh WASM 최저 98.06%다. 같은 조건의 원 PR보다 상승한 결과는 415건, 하락은 0건이다. [제출표와 차이 난 76건](../assets/integration_10838_10875_20261226/submission-differences.tsv)을 별도로 검토했다. [보호문서](../assets/integration_10838_10875_20261226/protected/summary.tsv) 24종 5,264행은 모두 정본과 같았다.

## GitHub Actions

코드 후보에서 34건 성공, 7건 생략을 확인했다. [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/51971103387/job/160695440186), [Native Skia](https://github.com/edwardkim/rhwp/actions/runs/51971103387/job/160686197418), [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/51971103245), [Adapter](https://github.com/edwardkim/rhwp/actions/runs/51971103282), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51971103258), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/51971103301), [인쇄본 등록](https://github.com/edwardkim/rhwp/actions/runs/51971103201)이 통과했다. 공개 저장소의 이벤트 정책으로 [관리용 실행](https://github.com/edwardkim/rhwp/actions/runs/51971102453)은 시작하지 못했다. 이후 [동일 코드 후보의 정책 검사](https://github.com/edwardkim/rhwp/actions/runs/51974200218)가 성공했다.

검토 시점의 devel은 `389e022cf7713cb69ebc330321b79e7ed01a0bfd`이며 병합 시뮬레이션에서 충돌·공백 오류가 없었다. 검토 문서와 오늘할일을 올린 뒤 최신 커밋의 CI와 병합 가능 여부를 다시 확인한다. 병합 뒤 #10824·#10869·#10874의 해결 근거와 상태를 확인하고 여섯 원 PR에 각각 검토 결과를 게시한다.
