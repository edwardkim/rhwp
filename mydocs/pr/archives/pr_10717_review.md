# PR #10717 리뷰 — 표 안 표의 저장 줄 되감김과 쪽 소속

## 최종 판정

**승인.** 원 PR의 추가 커밋까지 전부 적용하고 주장 경계의 두 쪽을 확인했다. 실제 독립 한컴 PDF의 사용 프로그램에 맞게 검증 글꼴 공급을 정합했다. 제품 코드 보정은 필요하지 않다. 통합 전체 로컬 검사 및 통합 PR #10733의 code head CI가 모두 통과했다.

## 접수 및 검토

- [원 PR #10717](https://github.com/edwardkim/rhwp/pull/10717), planet6897, 최종 원 head `23a31c169d9e6befac6ef41783641030f8534cfa`. 리뷰어 `jangster77` 지정. 원 커밋 `8724407e6f`, `260a90b163`, `32f2d685a0`, `23a31c169d` 네 건을 모두 적용했다.
- [#10663](https://github.com/edwardkim/rhwp/issues/10663)의 화재 안전 관련 규제영향분석서 17쪽. 4쪽 끝에서 되감긴 저장 줄부터 다음 표 조각의 높이가 뒤 문단의 저장 원점 4360 HU와 일치하는 근거로 5쪽 첫 줄 소속을 결정한다. 불일치 반례의 쪽 나눔을 강제하지 않는다. 관련 집중 회귀 2건 통과했다.

최신 devel `6ec1a81de9a0f0e4c1e7207be5cdf3101148165b` 위에 재정렬한 원 PR 체리픽은 `e58ec5604e`, `bbb61395d5`, `5d676fac9c`, `9b462ec999`이다. 리베이스 전 제품 및 테스트 소스와 동일하고 병합 시뮬레이션과 최종 tree가 일치했다. 전체 nextest 15,932건, Ubuntu Native Skia 279건 및 보호 전 5,264쪽 통과. [최종 사전검증](../assets/issues-oldest-batch26-20261224/local-validation.json).

## 독립 한컴 대조 및 원 PR 비교

원 HWP와 한컴 2020 조판 세대 Print PDF를 사용했다. Creator Hwp 2018 11.0.0.1623, Producer Hancom PDF 1.3.0.404, 17쪽, 96 DPI, raw 실루엣 2px 이웃이다. 검증 환경에서 인쇄본의 HCR Dotum, Palatino Linotype 및 실제 한양 계열 프로그램을 대응하여 공급했다.

| 경로 | 원 PR 4쪽 | 원 PR 5쪽 | 최종 4쪽 | 최종 5쪽 | 최종 최저 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Native | 100.00% | 100.00% | 100.00% | 100.00% | 99.08% |
| fresh WASM | 100.00% | 100.00% | 100.00% | 100.00% | 99.09% |

17쪽의 두 경로 모두 98% 이상이다. 원 PR보다 낮게 표시된 Native 9쪽과 WASM 6·7·9·10·17쪽은 같은 인쇄본·폰트 공급·호스트에서 체리픽 전 렌더러로 재출력했다. 각각 PNG SHA-256과 render tree SHA-256이 최종 후보와 동일했다. 차이는 원 PR 환경의 점수와 현재 Mac의 점수 사이에 존재하며 통합 변경에 의한 출력 회귀는 검출되지 않았다. [원 PR과 실제 전후 비교](../assets/issues-oldest-batch26-20261224/10717/original-page-comparison.json) · [Native 전쪽](../assets/issues-oldest-batch26-20261224/10717/native/silhouette.tsv) · [WASM 전쪽](../assets/issues-oldest-batch26-20261224/10717/wasm/silhouette.tsv).

원 PR의 GitHub CI [실제 표준 release WASM 산출물](https://github.com/edwardkim/rhwp/actions/runs/51382674118)도 재검증했다. 최신 `devel`과 원 PR 최종 head의 실제 병합 tree `53bbab4d4fc1789c162c12b584345086a1d6555e`에서 생성한 최적화 WASM SHA-256 `bd347ee6c3a1b38171763ac88d081cd12f2e2b52ac98ad6172bf0da23315e7e3`를 내려받고 빌드 영수증을 검증했다. 동일 Mac 글꼴·Print 조건에서 17쪽 모두 통합 후보와 표시값 및 PNG SHA-256이 일치한다. [원 PR CI WASM 전쪽 실측과 비교 영수증](../assets/issues-oldest-batch26-20261224/10717/original-ci-wasm-page-comparison.json).

같은 최신 `devel`과 원 PR 최종 head의 병합 tree를 별도로 Native Skia로 빌드해 17쪽 전부 재생했다. 원 PR의 Native 및 CI 최적화 WASM과 통합 후보의 Native 및 호스트 release no-opt WASM 각각 17/17쪽에서 표시값·PNG·render tree SHA-256이 모두 일치했다. [원 PR Native 전쪽 비교](../assets/issues-oldest-batch26-20261224/10717/original-merge-native-page-comparison.json) · [원 PR WASM 전쪽 비교](../assets/issues-oldest-batch26-20261224/10717/original-merge-wasm-page-comparison.json).

마지막 #7587 저장 프레임 보정 후 새로 생성한 최종 호스트 release no-opt WASM `194d24558ac32aebe223340257c922a8bc91c39f7199e96ec53dae91d5843241`로도 17쪽을 다시 출력했다. 원 PR의 CI standard WASM과 17/17쪽 raw 표시값 및 PNG SHA-256이 모두 같았다. [최종 패키지 전쪽 대조](../assets/issues-oldest-batch26-20261224/10717/v4-release-page-comparison.json).

![최종 Native 5쪽](../assets/issues-oldest-batch26-20261224/10717/native/review/review_005.png)

![최종 fresh WASM 5쪽](../assets/issues-oldest-batch26-20261224/10717/wasm/review/review_005.png)

## 통합 CI

[통합 PR #10733](https://github.com/edwardkim/rhwp/pull/10733)의 code head `d9e205f51894bda3e7cf3be678cd206d32665bfc` [CI](https://github.com/edwardkim/rhwp/actions/runs/51415409150), [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/51415408788), [최종 정책 판정](https://github.com/edwardkim/rhwp/actions/runs/51422526039)을 포함한 검사 34개가 성공했다. 7개는 정책상 skip이었다. trailing head 판정 후 병합 및 원 PR 종료를 수행한다.
