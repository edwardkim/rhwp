# PR #9811 검토 — seo-rii 공용 Native·WASM 렌더와 검증 통합

## 최종 판정

**승인.** 통합 후보의 로컬 검증과 제출 head의 GitHub Actions를 마쳤다. GitHub Actions에서는 성공 34건, 조건부 생략 5건이었다. 검토 기록을 추가한 후행 head의 필수 검사와 병합 가능 상태를 확인한 뒤 병합한다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 통합 PR | [#9811](https://github.com/edwardkim/rhwp/pull/9811) · `review/integration-20261204-seo-rii` → `devel` |
| 검증 기준 devel | `efa9c6fceb376de4a98d290fb27e308db02f24f7` |
| 전쪽 출력·전체 회귀를 검증한 제품 head | `bcfd6ee2ecdb6d1c190712cf248a6c9a0c2ff323` |
| 공개 Native paint 보정·재검증 head | `da24ca417952db58f41ea27424a1d5abc84309a7` |
| 검토 기록을 포함한 CI 대상 head | `c3fb69828782eed515e6b3131189459be7eb6598` |

## 원 PR 18건의 판정

승인 16건, 메인터너 보정 후 수용 가능 2건이다. 원 head와 체리픽 SHA, 주장별 검증, 시각 증적을 각 문서에 기록했다. #9781의 README 충돌은 장문서 타일 예제와 한글 입력 예제를 함께 보존해 해결했다. [개별 검토 목록](../assets/seo-rii-20261204/README.md) · [커밋 대응](../assets/seo-rii-20261204/source-map.json)

- [#9793](pr_9793_review.md)은 소스 배포에서 누락된 문단 끝 기호 글꼴과 재생성 자료를 보완했다. 보정 커밋 `d99922c19e9f868164de4500fc6c99f806cbc60b`에서 실제 아카이브 항목과 재생성 해시를 검증했다. 아카이브의 기존 10 MB 상한은 기준과 후보 모두 초과했다.
- [#9796](pr_9796_review.md)은 라오어 성조를 결합한 음절의 자음 몸통을 기준으로 Mac 회귀를 보정했다. 기준 출력의 성조 이탈과 후보의 붙임을 실제 Native 픽셀로 대조했다. Mac 최소 글꼴 Native paint 11건이 통과했다.
- #9580·#9598·#9599의 플랫폼 앱은 원 PR에서 범위를 논의한다. Draft #9795를 제외했다. [#9598의 논의와 코드 범위](../assets/seo-rii-20261204/platform/README.md)

## 검증 결과

- Mac 최소 글꼴 환경에서 전체 회귀 14,454건과 Native Skia 라이브러리 검사 4,035건이 통과했다. CI와 같은 Native 통합 모듈은 21개·203건이 통과했다. 보정 이후 Native·WASM·workspace Clippy와 suite·unit-tier 정책 검사도 통과했다. [회귀와 lint](../assets/seo-rii-20261204/rust-validation.json)
- Native·fresh WASM 보호 문서 23조건·2,023쪽씩 총 4,046쪽의 정본 두 자리 표시값은 하락·상승 0쪽이다. [Native TSV](../assets/seo-rii-20261204/protection/native-pages.tsv) · [fresh WASM TSV](../assets/seo-rii-20261204/protection/wasm-pages.tsv)
- 기울인 도형은 같은 Mac에서 #9782 원 head와 후보의 Native 13조건 전체를 비교했다. 두 결과는 99.94%로 같았고 비교 픽셀 차이는 0개였다. [원 head 대조](../assets/seo-rii-20261204/claims/9782/shape-original-head-native.tsv)
- Ubuntu Native 공개 ABI에서 중첩 표 HWP와 휴가 신청 HWPX의 한글 입력을 기준·후보에서 각각 16회 대조했다. 음절별 캐럿 RGBA가 같았다. 중첩 표의 IME 경과 시간 중앙값은 112.46→73.96ms였다. [입력 시간과 픽셀 해시](../assets/seo-rii-20261204/claims/9781-9785-linux-cell-typing.json)

## GitHub Actions

제출 head `c3fb69828782eed515e6b3131189459be7eb6598`의 워크플로를 확인했다. GitHub Actions에서는 성공 34건, 조건부 생략 5건이었다.

[CI](https://github.com/edwardkim/rhwp/actions/runs/47154522054) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/47154521822) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/47154521993) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/47154521916) · [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/47154521934) · [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/47154521978)

## 병합 후 처리

원 기여 PR의 최종 head와 병합 SHA를 확인하고 한국어 댓글로 검증 결과를 알린다. 시각 증거는 병합 SHA에 고정한 raw PNG를 사용한다. 이 통합에 반영한 원 PR 18건의 병합 이관을 확인해 정리한다. 공용 Native와 렌더러를 추적하는 #8701·#536은 계속 열린 상태로 관리한다.
