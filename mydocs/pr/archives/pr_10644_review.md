# PR #10644 검토 — [HWPX] 원문 조각의 네임스페이스 접두어를 저장본의 선언에 맞추기

## 최종 판정

**메인터너 보정 후 수용 가능**. 원 head의 실제 익명화 문서 저장 호환 오류를 `318ed24cc2fbb8836d1c43ab67ca82a4e083bc75`로 보정했다. 통합 후보에서 28개 비표준 HWPX 재저장 및 전체 228개·653쪽 비교가 충족된다. 통합 PR 최신 head의 CI와 mergeability를 확인한 뒤 사용자 승인에 따라 병합한다.

## 접수 정보

| 항목 | 값 |
|---|---|
| 원 PR·작성자 | [#10644](https://github.com/edwardkim/rhwp/pull/10644) / ArcSolver |
| 원 head | `9fe98ee4ddb1b3f829c31d181e312c8ea3d02e32` |
| 기준 devel | `c89c19eca75fbce342af8e1dc09292ddfe863c9c` |
| 검토 브랜치 | `review/integration-20261222-batch18` |
| 지정 리뷰어 | jangster77 |

| 원 커밋 | 체리픽 커밋 |
|---|---|
| `e9e889ad6c608fad75aaf1851f2180d03a3edee9` | `57471be3d0cce90b5ef8d563cbb760609ec26afe` |
| `b7706756de7d5d18cedef69c34c573cdd82f00f2` | `fcf7e399099d4f8209f000395db003fe3fcbcf29` |
| `9fe98ee4ddb1b3f829c31d181e312c8ea3d02e32` | `c5cf4e95ad5056de5f5b0e98a1e19bb2c57a6875` |

## 변경 및 개별 검증

원 PR의 HWPX 네임스페이스 접두어 정규화 변경을 독립적으로 검토했다. 비표준 접두어가 실제로 포함된 공개 HWPX 28개에서 기준판의 CLI 편집 저장 결과 XML 해석 오류를 재현했다. 원 PR 체리픽 후보는 동일한 28개에서 편집·저장·재열기·재저장 후 전체 XML이 유효하다. 추가 표준형 200개를 결정적으로 뽑아 대조한 결과 원문 총 653쪽 Print SVG가 기준과 같고, 비표준형 28개 30쪽의 저장·재열기 출력도 같다. 표준형 중 기존 저장본에서 발생하던 3개 출력 차이는 기준판에서도 동일했다.

### 메인터너 보정 사유

`samples/issue9660/square-tac.hwpx`의 익명화된 루트 (`https://example.com/`)도 기존 parser가 인식한다. 체리픽 직후 후보는 기존 저장 결과의 `hp:stringParam`을 다른 URI에 묶인 `x1:stringParam`으로 바꾸었다. 알려진 OWPML root가 아닌 경우 기존 해석을 유지해 실제 원본의 저장 호환을 복원했다. `318ed24cc2fbb8836d1c43ab67ca82a4e083bc75` 및 새 회귀. 보정된 Native CLI에서도 28개 56회 재저장이 유효하며 익명화된 입력의 모든 ZIP entry는 base와 정확히 일치한다.

[기준 오류](../assets/issues-oldest-batch18-20261222/10644/base-roundtrip.json) · [원 체리픽 저장](../assets/issues-oldest-batch18-20261222/10644/cherry-roundtrip.json) · [원 체리픽 SVG 대조](../assets/issues-oldest-batch18-20261222/10644/cherry-svg.json) · [메인터너 보정 저장](../assets/issues-oldest-batch18-20261222/10644/maintainer-roundtrip.json).

## 최종 공통 검증

공통 Native·WASM 보호문서 각 24개·2,632쪽은 기존 공식값과 정확히 일치한다. 최신 Studio 단위 3,009건 통과·2건 생략, fresh WASM Studio build와 본문 재구조화 E2E 15건 통과. 최종 전체 Rust 회귀 15,843건 통과·43건 생략, 실패 0건. [통합 검토](../assets/issues-oldest-batch18-20261222/README.md).

최종 Native 대조 영수증은 [228개 SVG/ZIP 비교](../assets/issues-oldest-batch18-20261222/10644/final-svg.json)에 기록했다. 653쪽 원문 SVG가 모두 일치하고 표준 입력 200개의 ZIP entry가 기준과 같다. 보정 뒤의 표준·비표준 저장 결과 및 실제 원문 비교 근거다.

## Merge 후 contributor PR comment 계획

기여에 감사드리고 통합 PR 및 merge SHA를 링크한다. 비표준 접두어 28개 편집 저장·재저장 56회와 표준 200개 포함 총 228개/653쪽 대조를 명시한다. `square-tac.hwpx` 익명화된 XML namespace에서도 기존 저장 호환을 보존하도록 메인터너가 최소 보정한 근거와 실제 fixture 회귀를 설명한다. 위 JSON 자료 및 최종 CI/개별 문서 permalink를 게시하고 원 PR reviewer 요청 정리와 종료 상태를 확인한다. 원 PR의 요구는 XML 유효성과 기존 문서 호환이며 시각 변경을 주장하지 않으므로 실제 SVG 동등 대조를 근거로 제시한다.
