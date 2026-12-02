# PR #9761 자체 검토 — Direct PDF 실패가 발생한 원본 쪽

## 최종 판정

**승인.** 코드 head `e443a543939f9f16d15c02f832dd5a04e7abe739`에서 CLI와 Native worker의 정상 출력, 원본 쪽 진단, 백엔드 안내 및 회귀 결과를 확인했다. 이 기록이 들어간 최종 head의 필수 검사와 병합 가능 상태를 병합 전에 확인한다.

## 접수 정보

| 항목 | 확인값 |
| --- | --- |
| 작성자와 검토 경로 | `postmelee`의 collaborator self-review |
| PR과 base | [PR #9761](https://github.com/edwardkim/rhwp/pull/9761), `devel` |
| 코드 head와 제출 base | `e443a543939f9f16d15c02f832dd5a04e7abe739`, `a890b55fb2ef55934bb45acce3671717b206dc3c` |
| 해결 범위 | [이슈 #9720](https://github.com/edwardkim/rhwp/issues/9720), 상위 [이슈 #9712](https://github.com/edwardkim/rhwp/issues/9712) |
| 코드 검토 시점 | Open, 병합 가능, 지정된 reviewer 없음 |

## 구현과 검증

PDF 사전검사, 그리기 재생, 산출 파일 오류를 구분한다. CLI의 `--json`과 Native worker의 `pdfDiagnostic`에는 원본 쪽, 선택 인덱스, 백엔드, 단계, 유형화된 사유가 들어간다. 원본 쪽 번호와 선택 인덱스는 모두 0부터 시작한다. 호환 SVG가 도움이 되는 사유에는 `suggestedBackend`를 제공한다. 실패한 작업의 일부 PDF를 성공으로 전달하지 않으며, 정상 PDF의 바이트와 Native worker의 버퍼 회수 계약도 확인했다. 이번 변경에서 줄 구성과 그리기 동작은 기존 경로를 사용한다.

| 실제 재현과 대조 | 확인 결과 |
| --- | --- |
| 편람 CLI에서 원본 130쪽만 요청하고 전체 요청과 비교 | 양쪽 `sourcePage: 129`, 각각 `selectionIndex: 0`과 `129`. `preflight`, `unsupportedImageFormat`, SVG 안내 |
| 편람 Native worker에서 원본 130쪽 단독 요청과 129–131쪽 요청 비교 | 양쪽 `sourcePage: 129`, 각각 `selectionIndex: 0`과 `1`. 실패 응답에 PDF 버퍼 없음 |
| 편람 원본 274쪽의 기존 선 스타일 제한 | CLI와 Native worker에서 `sourcePage: 273`, `unsupportedLineStyle`, SVG 안내 |
| 사전검사를 통과하고 실제 재생에서 실패하는 합성 대조군 | 실패 단계 `replay`와 원본 쪽을 반환. 사전검사의 사유와 구분 |

검증한 [편람 HWPX](<../../../samples/2025 행정업무운영 편람(최종).hwpx>)의 SHA-256은 `c6dd7e847a99f219681afc5a29c80a9665c04df9cda4d820a3350d739664fdf6`이다. Rust fmt, Native·WASM Clippy, workspace 빌드와 all-targets Clippy, 테스트 suite manifest, 실제 Native FFI worker의 정상·실패 계약을 통과했다. 최소 글꼴 macOS의 전체 `release-test` 14,391건이 통과하고 45건이 건너뛰어졌다. Native Skia 라이브러리 4,035건과 통합 모듈 21개 196건이 통과했다.

## 코드 head 원격 검사

[CI](https://github.com/edwardkim/rhwp/actions/runs/46824627128), [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/46824627033), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/46824627169), [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/46824627070), [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/46824627016), [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46824626728)가 같은 코드 head에서 통과했다.
