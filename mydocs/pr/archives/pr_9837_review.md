# PR #9837 검토 — 티베트어·미얀마어 음절 조형

## 최종 판정

**메인터너 보정 후 수용 가능.** 최신 후보에서 한컴 2024 인쇄 대조군의 Native·fresh WASM 전쪽과
실제 브라우저 재생을 확인했다.

## 접수와 보정

| 항목 | 값 |
| --- | --- |
| 원 PR | [#9837](https://github.com/edwardkim/rhwp/pull/9837), seo-rii |
| 원 head | `09feca9b25d6d427c45a05c3e10daa306025d4f9` |
| 적용 순서 | 첫 번째, `2e3c793fad`, 충돌 없음 |
| 통합 기반 | `17f53cd2288ce56abdc6205ec50e9253919dea22` |
| 렌더링 실측 소스 | `c2f056ef47e591be6093e370bcb380df8c1bbd78` |
| 관련 사항 | Native 조형은 #9847에서 반영. #8701은 후속 조형 과제를 계속 추적 |

원 PR은 Studio CanvasKit에서 위치가 지정된 단일 음절을 조형한다. 음절의 첫 저장 원점,
겹자음, 선행 모음의 상대 위치를 소프트웨어 표면에서 재생했다.
[기여자 검토와 추가 대조](https://github.com/edwardkim/rhwp/pull/9837#pullrequestreview-6188789940)

메인터너가 구역 첫 줄의 저장 기준선을 복원했다. 글자 높이를 넘는 기준선도 줄 상자 안에
있으면 유지하며, 글자 높이와 기준선이 같았던 #5825의 보정은 유지한다. Canvas2D는 겹자음과
모음을 한 음절로 그린다. Native와 Canvas2D 인쇄는 단독 자음의 윤곽을 원래 저장 위치에 그린다.

## 시각 검증

두 인쇄 대조군은 한컴 2024에서 재저장한 HWPX다. 데스크톱 한컴 2024 `13.0.0.4225`의
`Hancom PDF` 한 쪽 인쇄를 기준으로 썼다. MCP 영수증은 `method 0`과 `input_preprocess: none`을
기록한다. 96 DPI에서 Print 프로필과 2px raw 실루엣을 사용했다. 미얀마어는 Myanmar Text,
티베트어는 기존 OFL 공개 fixture 글꼴을 공급했다.

| 대조군 전 1쪽 | Native 기준 → 후보 | fresh WASM 기준 → 후보 |
| --- | ---: | ---: |
| 티베트어 | 85.95% → 100.00% | 50.53% → 100.00% |
| 미얀마어 Myanmar Text | 83.84% → 100.00% | 34.78% → 100.00% |

한컴 2020 티베트어 원본 인쇄에는 저장 줄 간격과 별개로 모음이 GPOS 앵커에서
벗어나며, 기존 미얀마어 OFL 원본 인쇄에는 잘못된 CID 윤곽 참조가 있다. 이 두 원본 인쇄는
판독에 사용했다. 정상 인쇄를 확인한 위의 2024 대조군을 제출 검증에 사용했다.
[원 PR의 Print 분석](https://github.com/edwardkim/rhwp/pull/9837)

Chrome에서 새 WASM의 로드 해시를 확인하고 OFL 티베트어·미얀마어 및 Myanmar Text 원본 글꼴을
각각 공급했다. CanvasKit 소프트웨어 재생은 세 입력 모두 글꼴 미등록 대체와 재생 실패가 0건이었다.
Studio Canvas2D의 네 음절도 공급한 글꼴을 선택했다. 두 경로에서 겹자음과 모음이 같은 줄에 표시됐고,
CanvasKit은 원 PR이 정의한 단독 자음의 저장 폭 맞춤을 유지했다.
[실행 결과](../assets/integration_9837_9924_20261206/stacked/studio-canvas-audit.json)

- 티베트어 Native [검토](../assets/integration_9837_9924_20261206/stacked/tibetan/native/review-001.png) · [겹침](../assets/integration_9837_9924_20261206/stacked/tibetan/native/overlay-001.png) · [TSV](../assets/integration_9837_9924_20261206/stacked/tibetan/native/silhouette.tsv)
- 티베트어 WASM [검토](../assets/integration_9837_9924_20261206/stacked/tibetan/wasm/review-001.png) · [겹침](../assets/integration_9837_9924_20261206/stacked/tibetan/wasm/overlay-001.png) · [TSV](../assets/integration_9837_9924_20261206/stacked/tibetan/wasm/silhouette.tsv)
- 미얀마어 Native [검토](../assets/integration_9837_9924_20261206/stacked/myanmar/native/review-001.png) · [겹침](../assets/integration_9837_9924_20261206/stacked/myanmar/native/overlay-001.png) · [TSV](../assets/integration_9837_9924_20261206/stacked/myanmar/native/silhouette.tsv)
- 미얀마어 WASM [검토](../assets/integration_9837_9924_20261206/stacked/myanmar/wasm/review-001.png) · [겹침](../assets/integration_9837_9924_20261206/stacked/myanmar/wasm/overlay-001.png) · [TSV](../assets/integration_9837_9924_20261206/stacked/myanmar/wasm/silhouette.tsv)

## 공통 검사

저장 기준선·음절 조형을 포함한 Native Skia 집중 검사 13건과 Studio 테스트 2,854건이 통과했다.
최소 글꼴 환경에서 Rust 전체 회귀는 14,647건 통과, 45건 건너뜀이다. 최신 후보의 보호 문서
4,046쪽은 정본값과 일치했다.
[보호 문서 전쪽 비교](../assets/integration_9837_9924_20261206/protected/comparison.tsv)
