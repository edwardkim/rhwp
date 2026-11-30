# PR #9621 검토 — 여러 문단 지우기 뒤 표 위 간격 보존

**최종 판정 · 메인터너 보정 후 수용 가능**

[원 PR #9621](https://github.com/edwardkim/rhwp/pull/9621)의 작성자는 `Rero0124`이며 원 PR 리뷰어는 `jangster77`입니다.
원격 `devel` `2a507e9b823c01585782ec2a3433ffa3ec189a38` 위에서 원본 커밋을 적용했습니다. 최종 메인터너 보정은 `8210959df9`에 있으며, 로컬 검증 head는 `06657984e1533076787c7e08cc0c08196f7a3d8b`입니다.

| 원본 커밋 | 리베이스 후 적용 커밋 |
| --- | --- |
| `9fa3b2ed8ecbd630dbfe8d50490c8e6a403c8c19` | `e650b6b057c0de57661e204c6af2930f9569d6ba` |
| `6a87ad726fba25412b04f43b42e4a1f7dc432cee` | `44f8f40c65cf3fc805509bef844fdb03346b18b9` |

원 PR의 검증 · [CodeQL preflight SUCCESS](https://github.com/edwardkim/rhwp/actions/runs/46301095267/job/141466043495) · [Build & Test SUCCESS](https://github.com/edwardkim/rhwp/actions/runs/46301095344/job/141473296358) · [CodeQL NEUTRAL](https://github.com/edwardkim/rhwp/runs/141473109662)

## 검토

시작과 끝 문단의 저장 흐름 좌표를 구별해 지운 줄의 높이가 뒤 표의 앞 공간으로 남지 않게 합니다. 메인터너 보정은 독립 출력으로 확인한 쪽·단의 리셋, 저장 띠, 분할 표의 후속 원점을 보존합니다.

[집중 회귀](../../../tests/cases/issue_9593_multi_paragraph_delete_table_gap.rs) · 관련 이슈 #9593·#9620

[원 PR 및 메인터너 보정의 전쪽 증적](../assets/issue_9593/maintainer/README.md)

[리베이스 뒤 검증한 head와 재실행 결과](../assets/issue_9593/maintainer/rebase-verification.json) · [정본 보호 페이지별 검증 증거](../assets/issue_9593/maintainer/protection/validation.json)

같은 한컴 2022 참고 PDF로 Native와 fresh WASM의 76쪽씩을 모두 비교했습니다. `pic-in-head-02` 3쪽은 원 PR의 정확한 head를 같은 글꼴로 재실행해 PNG가 양쪽 경로에서 각각 바이트 단위로 같음을 확인했습니다. 4쪽은 Native 59.92% → 99.92%, fresh WASM 59.46% → 99.91%였습니다. [원 PR 페이지별 비교와 해시](../assets/issue_9593/maintainer/source-comparison-9621/validation.json)

## Merge 후 contributor PR comment 계획

기여자가 해결한 같은 흐름의 여러 문단 지우기와 메인터너가 보정한 쪽 경계·표 이어받기를 나눠 설명합니다. [최종 후보의 범위별 수치](../assets/issue_9593/maintainer/contributor-visuals/metrics.json)에 대응하는 Native review·overlay PNG를 병합 SHA로 고정해 함께 게시합니다. 대응 쪽은 `hwp-multi-001` 1쪽, `issue157` 2쪽, `issue5701` 1·2쪽, `issue6101` 5쪽, `issue9038` 4·5쪽, `pic-in-head-02` 4쪽입니다. Native와 fresh WASM의 전쪽 TSV와 2022 참고본 대비 결과를 연결합니다.

[통합 PR #9680](https://github.com/edwardkim/rhwp/pull/9680) · [통합 검토와 제출 head의 CI](pr_9680_review.md)
