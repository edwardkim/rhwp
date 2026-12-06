# PR #9940 검토 — 티베트어·미얀마어 음절 조형과 변경 추적 저장 줄

## 최종 판정

**메인터너 보정 후 수용 가능.** 단일 음절의 Studio 재생과 HWP5 변경 추적 저장 줄을 확인했다.
병합 조건은 기록 커밋의 필수 검사 성공과 최신 head의 병합 가능 상태다.

## 접수와 적용

| 항목 | 값 |
| --- | --- |
| 통합 PR | [#9940](https://github.com/edwardkim/rhwp/pull/9940), `devel` |
| #9837 원 head | `09feca9b25d6d427c45a05c3e10daa306025d4f9`, 통합 `2e3c793fad` |
| #9924 원 head | `cd9b2c4629f693f0e12945b2d994c354c7a2722d`, 통합 `042f0aaca5`·`07ad724d82` |
| 제품·시각 소스 | `c2f056ef47e591be6093e370bcb380df8c1bbd78` |
| 검증한 코드 PR head | `e9fc1012e1e1de46e1b3934f0ec48b095e4bbf91` |
| 적용 기반 | `17f53cd2288ce56abdc6205ec50e9253919dea22` |
| 이슈 | #8701은 남은 음절 범위를 추적한다. #5169는 기존 종료 상태를 확인한다. |

#9932가 병합된 devel에 충돌 없이 리베이스했다. 들어온 변경은 v0.9.2 패키지 버전·배포 기록과
`pin-project-lite`, `sha2` 잠금 변경이었다. 해당 구간의 렌더러 소스에는 변경이 없었고, 새 기반에서
Rust workspace와 Native·WASM 산출물을 새로 빌드했다.

## 개별 PR 검토

- [#9837 개별 검토](pr_9837_review.md)에서 겹자음·선행 모음의 위치와 구역 첫 저장 기준선을 확인했다.
  원 PR의 OFL 대조군과 같은 CanvasKit 소프트웨어 경로에서 티베트어 옅은색 경계 포함
  31×74, 40×55, 40×79px, 미얀마어 31×36, 65×65, 105×65px로 표시됐다. 단독 자음의
  저장 폭은 원 PR 수치와 일치하며, 각 겹자음은 실물이 확인됐다.
- [#9924 개별 검토](pr_9924_review.md)에서 최신 HWP 원본의 표지 제목 세 줄, 본문 저장 줄·탭,
  HWP·HWPX 반복 저장을 확인했다. 데스크톱 한컴 2020 `Hancom PDF` 재출력에서 Native
  99.97% 이상, fresh WASM 99.99% 이상이다. 같은 인쇄본·글꼴 공급에서 Native 1쪽
  판정 미일치 픽셀은 813개에서 4개로 줄었다.

원 PR 보관 PDF의 Native 제출치와 이 Mac의 후보를 비교하면 1·2·5쪽이 각각 0.01·0.12·0.04%p 낮다.
같은 Mac과 같은 보관 PDF·공급 조건으로 원 PR head를 직접 빌드해 대조했으며, 여섯 쪽 모두
후보와 PNG 바이트가 같았다. fresh WASM은 원 PR 제출치 대비 여섯 쪽 모두 유지 또는 상승했다.
[원 PR 제출 TSV](../assets/issue_5169_saved_viewtext_rows/README.md) · [동일 Mac PNG 해시 비교](../assets/integration_9837_9924_20261206/viewtext/archived-reference/macos-identity.json) · [통합 후보 TSV와 이미지](../assets/integration_9837_9924_20261206/README.md)

## 검증과 CI

- macOS 최소 글꼴 환경에서 `cargo nextest` 14,647건 통과, 실패 0건, 45건 건너뜀.
- Native Skia 라이브러리 4,035건과 CI에 대응하는 Native 통합 검사 21개 묶음 통과.
- Rust fmt, Native·WASM32·workspace Clippy, workspace 빌드와 테스트 수집 검사 통과.
- Studio TypeScript와 렌더러 계약 통과, 단위 검사 2,854건 통과·2건 건너뜀.
- 보호 문서 23개·46조건·4,046쪽은 공식 표시값과 모두 같았다. [전쪽 비교](../assets/integration_9837_9924_20261206/protected/comparison.tsv)
- 해당 코드 head의 [Full CI](https://github.com/edwardkim/rhwp/actions/runs/47626489673). 통과. CodeQL, Render Diff, Adapter inter-diff, Proptest, 인쇄 영수증 검사도 성공했다.
