# WinUI Native 편집 통합 검증

검증한 코드 head는 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`이며 비교한 `devel`은 `6d2a458f8f4e74d69978fde4a9c4d29b1723af56`입니다. 원 PR 39건의 세부 주장은 각 PR의 검토 기록에서 확인할 수 있습니다.

- Rust 전체 회귀, Native Skia 통합 검사, 최적화 WASM 및 Chrome 검증 결과를 기록했습니다. [로컬 검증](local-verification.json)
- 최종 Windows 10 x64 패키지의 DLL과 실행 파일 SHA-256, Native ABI와 실제 WinUI 인수 검사, Microsoft Print to PDF 출력의 판독 결과를 기록했습니다. [Windows 검증](windows-verification.json)
- 문서 23건의 Native·fresh WASM 전쪽을 쪽별로 비교했습니다. 등록된 보호 기준과 같은 환경의 `devel` 값을 함께 기록했습니다. [시각 결과](visual/verification.json) · [보호 문서 전쪽 TSV](visual/protected-page-comparison.tsv)
- 공개 양식과 중첩 표를 독립 한컴 Print PDF에 직접 대조했습니다. [대표 문서 검증](visual/representative-verification.json)
- #9575가 반영된 기준과 후보에서 차트·배치 표본을 같은 조건으로 다시 렌더링했습니다. [쪽별 결과](visual/9575-rebased-comparison.tsv) · [PNG 비교](visual/9575-pixel-parity.json)
