# PR #9769 자체 검토

[PR #9769](https://github.com/edwardkim/rhwp/pull/9769)는 `devel`의 보호문서 정본과 글꼴 공급 기록을 갱신한다. 검토한 후보는 `62bb1bbcd953b3811eabb02f6fc660acd2204a23`이고 기준은 `08346a5fd3ce1d4bdf9867fbb9db7a3d1a8e4693`이다. 작성자 `jangster77`가 자체 검토했다.

제품 렌더러 소스와 문서 입력 및 독립 한컴 Print PDF는 동일하다. PR 전체를 `devel`과 비교하면 4,046행 중 상승 63행, 하락 59행, 동일 3,924행, 누락 0행이다. 앞선 macOS 공급 전환에서 사용자가 승인한 실측값을 반영했고, 낮아진 쪽의 원본·후보 PNG와 이전 실행 파일 및 글꼴 공급으로 다시 출력한 대조 결과를 보존했다. [정본 갱신 이력](../assets/visual-protected-baseline/README.md) · [하락 쪽 대조](../assets/visual-protected-baseline/updates/mac-hft-v4-20261202/decline-controls.tsv).

## 최종 공급 재검증

Windows와 일치시킨 바탕 TTC 5.02와 맑은 고딕 3종 6.68을 공급한 정본을 사용했다. Office TTF 사용자 설치 경로를 `office2024-ttf-v5.2`로 변경한 뒤, 해당 경로에서 읽은 56개 공급 위치의 SHA-256이 정본 매니페스트와 일치함을 다시 확인했다. Native Skia와 새 호스트 WASM Canvas2D에서 보호문서 23종을 각각 전쪽 출력했다.

| 검증 경로 | 측정 | 상승 | 하락 | 동일 | 누락 | 직전 실행과 PNG 일치 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Native Skia | 2,023 | 0 | 0 | 2,023 | 0 | 2,023 |
| fresh WASM Canvas2D | 2,023 | 0 | 0 | 2,023 | 0 | 2,023 |

글꼴 공급 해시와 편람 보호 검사 단위 테스트 27개를 통과했다. 새 실행에서 상승·하락을 함께 확인했고 정본 TSV와 글꼴 공급 매니페스트를 변경할 근거는 없었다. [정본 TSV](../assets/visual-protected-baseline/final.tsv) · [글꼴 공급 매니페스트](../../verification/protected-font-supply/manifest.json).

## 후보 커밋의 GitHub 검사

통과 27건과 조건에 따라 건너뛴 검사 9건을 확인했다. 대기·실패는 0건이었다. [CI](https://github.com/edwardkim/rhwp/actions/runs/46871268823) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/46871268987) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/46871268945) · [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/46871269000) · [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/46871268612) · [CI Impact Policy Controller](https://github.com/edwardkim/rhwp/actions/runs/46871264428).

자체 검토를 마쳤다. 병합 전 이 기록이 포함된 최신 head의 필수 검사와 병합 가능 상태를 확인한다.
