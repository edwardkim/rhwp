# ArcSolver·seo-rii 통합 검증

- 기준 devel 2132bb25ff9336b481d871bef63be54b1f0be797
- 제품 빌드와 시각 검증 a7e4efed824a0649f6bac0c2d3b7d5390bb2d2d1
- 최종 회귀 검증 f17f867750f12784723281399e2cea8ab5903ba8

원 PR 16건의 커밋 23개를 충돌 없이 적용했습니다. 메인터너 커밋은 PDF 페인트 회귀 테스트의 병렬 임시 경로를 보정했습니다. 같은 시각을 읽은 테스트가 입력과 출력을 공유한 두 사례를 재현했습니다. 실행마다 고유한 디렉터리를 만들도록 수정한 뒤 4건을 일곱 차례 실행해 모두 통과했습니다. [원인 기록](claims/pdf-paint-test-collision.json)

| 검증 | 결과 |
| --- | --- |
| 최소 글꼴 전체 회귀 | 14,667건 통과 · 45건 건너뜀 |
| Native Skia 라이브러리와 CI 모듈 | 4,035건 통과 · 12건 ignored · 21모듈 211건 통과 |
| Studio | TypeScript·빌드 통과 · 단위 2,854건 통과 · 2건 건너뜀 · Chrome CanvasKit/Canvas2D 검증 통과 |
| Flutter | 529건 통과 · 28건 건너뜀 |
| WinUI | .NET 10 x64 빌드 · 픽셀 180조건 · Delete 16조건 · 저장 이력 통과 |
| 보호문서 | Native와 fresh WASM 각 23조건·2,023쪽, 전체 4,046쪽 하락 0 |

[전체 회귀](rust-regression.json) · [Native Skia](native-skia.json) · [Studio·Flutter·WinUI](candidate-and-benchmarks.json) · [보호문서 판정](protected/validation.json) · [Native 전쪽](protected/native-comparison.tsv) · [WASM 전쪽](protected/wasm-comparison.tsv)

#9964의 CanvasKit Print 원본 증적과 후보 PNG는 바이트 단위로 일치합니다. #9966은 실제 Chrome Canvas2D 14쪽 화면과 66쪽의 그림·좌표·클립을 확인했습니다. 원 PR과 devel을 같은 Mac에서 산출해 비교한 전쪽 기록이 포함돼 있습니다. [시각 검증 요약](claims/case-summary.json)

제품 파일이 같은 테스트 보정 전·후 커밋의 diff를 확인해 보호문서와 시각 산출물을 재사용했습니다.
