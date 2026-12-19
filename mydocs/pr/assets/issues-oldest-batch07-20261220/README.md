# 오래된 열린 이슈 제7차 통합 검토

기준 devel `25f767ea957fdde6e2382047da45d35b8a596ccb`. 사용자 신고의 현재 재현 여부를 확인한 뒤 결함 10건을 한 브랜치에서 보정했다. 개별 검토 문서와 원본·독립 한컴 Print 증적은 아래에서 확인할 수 있다.

| 이슈 | 실제 검증 |
| --- | --- |
| [#8137 셀 블록 복사](issues/8137.md) | F5 범위·텍스트·HTML·표 서식 보존 |
| [#8139 보호 칸 및 모달 Undo](issues/8139.md) | 칸별 보호·모달 Undo 전달 및 두 저장 형식 반복 재열기 |
| [#8140 언어별 글꼴 슬롯](issues/8140.md) | 실제 언어별 ID와 다른 글자 모양 보존 |
| [#8143 확장 알파벳](issues/8143.md) | Native·fresh WASM 100.00%, 실제 Studio 두 renderer와 SVG 100.00% |
| [#8146 빈 문단 IME](issues/8146.md) | 실제 CDP IME 및 대기 서식, 두 저장 형식 반복 재열기 |
| [#8162 메트릭 수집 비용](issues/8162.md) | 실측 요청 동일, wall 중앙값 115.49→73.05ms |
| [#8320 표 뒤 간격](issues/8320.md) | Native·fresh WASM 100.00%, 표 뒤 약 3,175 HU |
| [#8322 중첩 자리차지 표](issues/8322.md) | Native·fresh WASM 및 실제 Studio 두 renderer와 SVG 100.00% |
| [#8323 글상자 범위](issues/8323.md) | Native·fresh WASM 및 실제 Studio 두 renderer와 SVG 100.00% |
| [#8342 쪽 발췌](issues/8342.md) | 실제 CLI 1구역·1쪽 HWPX, BinData 4→2, 재열기 |

## 독립 시각 검증

원본을 데스크톱 한컴 2024 Hancom PDF Print로 출력한 같은 기준 PDF를 사용한다. #8143은 실제 ArialMT에 대응하는 시스템 Arial TTF, #8320은 나눔스퀘어 원본과 독립 출력의 한컴바탕을 확인하여 같은 공급 조건을 기준·후보에 적용했다. [프로그램 해시](claim-program-sha256.txt), [전쪽 수치와 해시](claim-results.json), [실제 Studio 화면 및 SVG](actual-backends/comparison.json).

| 이슈 | Native 기준 → 후보 | fresh WASM 기준 → 후보 | 후보 Canvas2D / CanvasKit / SVG |
| --- | ---: | ---: | ---: |
| #8143 | 80.79→100.00% | 80.99→100.00% | 100.00 / 100.00 / 100.00% |
| #8320 | 0.00→100.00% | 0.00→100.00% | 99.55 / 98.75 / 98.67% |
| #8322 | 94.19→100.00% | 94.19→100.00% | 100.00 / 100.00 / 100.00% |
| #8323 | 25.29→100.00% | 24.76→100.00% | 100.00 / 100.00 / 100.00% |

[원인·보정·검증 기록](analysis.md) · [기준판에서 해결을 확인한 별도 이슈](resolved/results.json) · [반복 저장 실측](actual-edit-roundtrip.json).

## 최종 게이트

- 최종 Native·fresh WASM 정본 보호 48조건 5,264쪽(각 2,632쪽), 공식 표시값 하락 0쪽·상승 0쪽·누락 0쪽. [전쪽 TSV 및 공급 조건](protected-validation.json).
- 기여자 공통 공개 글꼴 보호 8조건 통과. [검증 기록](contributor-gate.json).
- 최소 글꼴 집중 회귀 28건 및 전체 nextest 15,612건 통과, 실패 0건·43 skipped. 최초 전체 실행의 세션 상태 분류 누락 1건은 수정 후 재실행하여 모두 통과했다. 신규 문서 코퍼스·보안·쪽수 23건도 통과했다.
- Studio TypeScript, 전체 Node 테스트 3,000 통과·2 skipped, 실제 Chrome 및 HWP/HWPX 반복 저장 통과.
- Native Skia 라이브러리와 CI 통합 모듈 21개 합계 4,257건 통과. Rust fmt·Native/WASM Clippy·workspace build·all-targets Clippy·suite manifest 통과. [최종 로컬 검증 결과](local-validation.json). GitHub CI는 PR 생성 후 해당 head에서 확인한다.
