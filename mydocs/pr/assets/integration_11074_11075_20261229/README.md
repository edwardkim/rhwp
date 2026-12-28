# 학습 자료의 조판 및 보도자료·신청서 통합 검증

기준 커밋은 `3f675c34bf01da88d15f070181b97d0e550f45ad`이고 렌더러는 `d2be2a02119446e09b19bd8ef92ce1c80de86937`이다. 이후 추가한 회귀 검사, 독립 합성 표본과 문서 정리는 렌더러 소스에 영향을 주지 않는다. [분석과 적용 조건](../../../tech/investigations/learning-layout-20261229/analysis.md) · [원 커밋과 적용 순서](picked.tsv)

## 공개 문서 전쪽 비교

한컴 2020 인쇄본과 96 dpi로 비교했다. 표의 수치는 Visual Sweep의 2px 이웃 raw 실루엣을 소수 둘째 자리로 표시한 값이다. 기준판과 통합판에 같은 입력, PDF와 글꼴을 공급했다.

| 검토 | 문서 | 쪽 | Native 최저 | fresh WASM 최저 | 판정 |
|---|---:|---:|---:|---:|---|
| [#11074](../../archives/pr_11074_review.md) 연락처 표 다음 글상자 | 4 | 9 | 99.98% | 99.99% | 메인터너 보정 후 승인 |
| [#11075](../../archives/pr_11075_review.md) 줄 격자 | 3 | 6 | 100.00% | 100.00% | 메인터너 보정 후 승인 |

두 경로 30건 중 28건이 100.00%다. 원 PR 값과 같은 조건의 기준판 값보다 낮아진 쪽은 없다. 원 PR에서 사용한 인쇄본과 최종 인쇄본을 분리했다. 2018로 기록된 보도자료 인쇄본 4개는 2020으로 다시 인쇄했다.

- [원 PR·기준판·통합판 TSV](claims/all.tsv) · [두 인쇄본 대조](claims/print-audit.tsv) · [전체 비교 그림](claims/README.md) · [입력 및 글꼴 해시](claims/provenance.json)
- [브라우저의 요청·실제 백엔드와 PNG 해시](studio.json) — 로컬 글꼴 사용을 허용한 Chrome에서 15쪽씩 Canvas2D, CanvasKit 기본 및 호환 모드를 열었다. 로컬 글꼴을 차단하면 일부 문서는 Canvas2D로 전환된다. 브라우저 기록은 위 인쇄 점수와 별도다.
- WASM은 macOS에서 `scripts/wasm-pack-locked.sh --target web --out-dir pkg --no-opt`로 빌드했다.

## 독립 합성 문서로 확인한 2단 경계

수정 도중 보호 문단이 한 줄로 배치돼도 이전 추정치 두 줄을 예약해 단을 일찍 바꾸는 경우를 분리했다. [입력](../../../../samples/issue8521/) · [한컴 인쇄본](../../../../pdf/issue8521/) · [입력·PDF 해시와 수치](columns/all.tsv). 이 표의 수정 전은 해당 경계 보정 직전 단계인 `49350c6297`이다.

| 문서 | 경로 | 수정 전 | 수정 후 |
|---|---|---|---|
| columns-free-hwp | native | [100.00%](columns/before/native/columns-free-hwp/overlay_001.png) · [비교](columns/before/native/columns-free-hwp/review_001.png) | [100.00%](columns/after/native/columns-free-hwp/overlay_001.png) · [비교](columns/after/native/columns-free-hwp/review_001.png) |
| columns-free-hwp | wasm | [100.00%](columns/before/wasm/columns-free-hwp/overlay_001.png) · [비교](columns/before/wasm/columns-free-hwp/review_001.png) | [100.00%](columns/after/wasm/columns-free-hwp/overlay_001.png) · [비교](columns/after/wasm/columns-free-hwp/review_001.png) |
| columns-keep-hwp | native | [96.89%](columns/before/native/columns-keep-hwp/overlay_001.png) · [비교](columns/before/native/columns-keep-hwp/review_001.png) | [100.00%](columns/after/native/columns-keep-hwp/overlay_001.png) · [비교](columns/after/native/columns-keep-hwp/review_001.png) |
| columns-keep-hwp | wasm | [96.85%](columns/before/wasm/columns-keep-hwp/overlay_001.png) · [비교](columns/before/wasm/columns-keep-hwp/review_001.png) | [100.00%](columns/after/wasm/columns-keep-hwp/overlay_001.png) · [비교](columns/after/wasm/columns-keep-hwp/review_001.png) |
| columns-free-hwpx | native | [100.00%](columns/before/native/columns-free-hwpx/overlay_001.png) · [비교](columns/before/native/columns-free-hwpx/review_001.png) | [100.00%](columns/after/native/columns-free-hwpx/overlay_001.png) · [비교](columns/after/native/columns-free-hwpx/review_001.png) |
| columns-free-hwpx | wasm | [100.00%](columns/before/wasm/columns-free-hwpx/overlay_001.png) · [비교](columns/before/wasm/columns-free-hwpx/review_001.png) | [100.00%](columns/after/wasm/columns-free-hwpx/overlay_001.png) · [비교](columns/after/wasm/columns-free-hwpx/review_001.png) |
| columns-keep-hwpx | native | [100.00%](columns/before/native/columns-keep-hwpx/overlay_001.png) · [비교](columns/before/native/columns-keep-hwpx/review_001.png) | [100.00%](columns/after/native/columns-keep-hwpx/overlay_001.png) · [비교](columns/after/native/columns-keep-hwpx/review_001.png) |
| columns-keep-hwpx | wasm | [100.00%](columns/before/wasm/columns-keep-hwpx/overlay_001.png) · [비교](columns/before/wasm/columns-keep-hwpx/review_001.png) | [100.00%](columns/after/wasm/columns-keep-hwpx/overlay_001.png) · [비교](columns/after/wasm/columns-keep-hwpx/review_001.png) |

## 비공개 재현 자료 검증 범위

제보 원본과 파생 이미지는 배포하지 않는다. [최소 예제의 쪽별 수치](minimal.tsv)에서 번호는 제보 순서다. 14종 17쪽을 각 경로에서 확인하고 9번은 글꼴을 추가해 한 번 더 확인했다. `substituted`는 2020 인쇄 서버가 원 글꼴을 대체한 조건이다. 4·5번에서 이 조건을 원 글꼴 검증으로 해석할 수 없다.

별도로 요청 글꼴을 지정해 2024 호환 CLI에서 PNG와 자체 PDF를 144 dpi로 비교했다. 손글씨와 나눔스퀘어라운드 Bold 예제는 각각 한 쪽을 유지하고 두 출력 간 실루엣이 100.00%다. 옛한글 예제는 PDF 추출 결과가 68줄에서 8줄로 바뀌었고 첫가끝 자모 180개가 전용 글꼴을 사용했다. PNG와 자체 PDF 사이에는 일치율이 92.64%로 차이가 남는다. 이 값은 두 제품 경로 간 일치율로 한컴 인쇄본 기준값과 구분한다.

실물 자료는 본문 음절 배분을 따로 확인했다. 글꼴을 지정한 고전 자료 3종은 38쪽 모두 같은 쪽에 같은 수의 한글 음절이 있었다. 수학 발췌본은 기준 인쇄본이 3쪽씩이며 그 뒤의 미주는 비교할 수 없다. 인쇄본의 일부 글자는 텍스트로 추출되지 않는다. 겹침과 영역 이탈 경고도 남아 있으므로 실물 전쪽의 시각 일치를 주장하지 않는다.
