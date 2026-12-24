# PR #10747 검토 — 이어진 누름틀 순서와 HWPX metaTag 보존

## 판정

**메인터너 보정 후 승인.** 정확한 후보 코드의 로컬 검증을 완료했다. [통합 PR #10758](pr_10758_review.md)의 [코드 CI](../assets/issues-oldest-batch31-20261224/code-ci.json)가 통과했다. [전체 로컬 검증](../assets/issues-oldest-batch31-20261224/local-validation.json).

## 원 PR과 보정

- [#10747](https://github.com/edwardkim/rhwp/pull/10747), planet6897, 원 head `e9927b82c5d93ee6c2c394cc59ff5afec6ab5c8e`, 최신 devel `951ee60c8b7d9568075feb1ae3c006147c0e1f11`. 원 커밋 3개 적용 `ead7a1303123e5ab7ec01bd8ca159a02ea129616`.
- 실제 회피신청서에서 devel HWPX 저장 후 누름틀 17개 → 16개, 작성일자 `0000.00.00.`이 빈 값이 됐다. 기존 `--verify`는 이를 통과시켰다. 원 PR은 이어진 앞 필드의 끝을 값이 있는 뒤 필드의 시작 전에 쓰고 동일 지점에서 즉시 닫히는 빈 필드의 순서를 유지한다. `--verify`의 범위·이월 끝 표지 및 `metaTag` 비교도 확인한다.
- 보정 `7ae3c455739180f87bc5311d6e82efd8abe3c25d`에서 OWPML의 빈 `<hp:metaTag/>`를 손실 없이 보존했다. 기존 회귀에 실제 제출 해시와 동일한 행정안전부 두 번째 문서를 추가했다. 보정 전 빈 요소 1개 실패, 보정 후 집중 회귀 5개 통과. [보정 근거](../../tech/investigations/pr10747/empty-metatag-and-original.md).
- 원 PR의 `guide_residue`는 Clippy 열거형 크기 한도를 위해 공개 모델 필드 타입이 `Option<GuideResidue>`에서 `Option<Box<GuideResidue>>`로 바뀐다. 외부 Rust에서 구조체 필드를 직접 구성할 경우 `Box::new`가 필요하다. 저장 값, 원문 필드 이름과 안내문 동작은 검증했다.

## 검증 범위

HWP와 한컴 2024 HWPX 표지 순서, 편집·HWP/HWPX 두 차례 저장·재열기, 두 HWPX의 실제 메타 태그, 빈 요소·엔티티, `--verify` 결과. Native CLI에서 후보 누름틀 17개와 작성일자 보존. fresh WASM 편집 및 두 번 저장·재열기 16건 통과. 원본 Print 기준 후보 저장본 1쪽 Native·fresh WASM 모두 raw 100.00%로 원 PR 수치 유지.

공통 조판 원칙은 비해당이다. 누름틀 순서·메타데이터의 저장 보존 경로를 바꾼다. 표 셀 삭제 뒤 조판과 보호문서 비교는 #10750에서 검증한다.

| 실제 출력 | 전쪽 raw | 검토 |
| --- | --- | --- |
| Native Skia Print | [100.00%](../assets/issues-oldest-batch31-20261224/10747/native/17745693/silhouette.tsv) | [Overlay](../assets/issues-oldest-batch31-20261224/10747/native/17745693/overlay.png) · [Review](../assets/issues-oldest-batch31-20261224/10747/native/17745693/review.png) |
| fresh WASM Canvas2D | [100.00%](../assets/issues-oldest-batch31-20261224/10747/wasm/17745693/silhouette.tsv) | [Overlay](../assets/issues-oldest-batch31-20261224/10747/wasm/17745693/overlay.png) · [Review](../assets/issues-oldest-batch31-20261224/10747/wasm/17745693/review.png) |

검증 입력 커밋 확인 **충족**. [원본·기준 PDF·실제 실행 입력](../assets/issues-oldest-batch31-20261224/input-commit-manifest.json)과 [Native 저장 영수증](../assets/issues-oldest-batch31-20261224/10747/native-preservation.json)을 남겼다.
