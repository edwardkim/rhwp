# PR #10238 리뷰 — 글자처럼 취급한 그림의 밑줄

## 최종 판정

**승인.** 입찰 공고문 1쪽에서 QR 그림의 너비만큼 밑줄을 그리고 그림이 없는 줄의 밑줄 위치를 유지한다.

## 접수와 체리픽

- [원 PR #10238](https://github.com/edwardkim/rhwp/pull/10238) · 작성자 `planet6897` · 검토 head `48bc2514a0489f2d8b2b465715cbbbe857b82387`.
- 통합 순서 1번. 선행 [#10200](https://github.com/edwardkim/rhwp/pull/10200)은 devel에 반영되어 있었다. 나머지 5개 커밋은 충돌 없이 적용했고 마지막 적용 SHA는 `b6ade7a40f3f21fad2a5c4920bb55cc01904ee12`이다.
- [#10202](https://github.com/edwardkim/rhwp/issues/10202)의 그림 아래 밑줄 문제를 해결한다.

## 편집기와 인쇄 출력

`samples/issue10202/gne_bid_notice_qr_underline.hwp` 전 7쪽을 `pdf/issue10202/gne_bid_notice_qr_underline-2024.pdf`와 대조했다. 기준은 데스크톱 한글 2024 13.0.0.564의 Hancom PDF 1.3.0.404 Print다. 96dpi 출력에서 그림 아래 너비 454px의 파란 선이 나타났다. Native와 fresh WASM 모두 선은 y=827px이며 Print의 y=826px과 1px 차이다. 회귀테스트는 같은 줄의 그림과 밑줄이 소유하는 위치와 너비를 검사한다.

| 경로 | 전쪽 최저 · 기준판 → 후보 | 변경이 있는 쪽 | 후보 98% 미만 |
| --- | --- | --- | --- |
| Native | 97.28% → 98.04% | 1쪽 | 0 |
| fresh WASM | 97.38% → 98.08% | 1쪽 | 0 |

원 PR의 제출값 중 Native 1쪽 98.06%와 이 Mac 측정값 사이에 0.02%p 차이가 있었다. 원 head를 별도로 빌드하고 원본·PDF·글꼴을 맞춰 재측정했을 때 원 head와 후보는 모두 98.04%였고 7쪽 PNG의 해시가 모두 같았다. fresh WASM 1쪽은 원 PR의 98.05%에서 98.08%로 올랐다. [제출 전쪽 TSV 대조](../assets/integration_10238_10366_20261215/submitted-page-comparison.tsv) · [동일 글꼴의 원 PR Native](../assets/integration_10238_10366_20261215/10238/gne/native/same-font-original-10238.tsv) · [동일 글꼴의 후보 Native](../assets/integration_10238_10366_20261215/10238/gne/native/same-font-candidate.tsv)

선행 입력인 분할 그림의 2쪽은 양쪽 출력 경로에서 99.99%를 유지했다. 글 뒤 로고의 1쪽은 같은 Mac의 기준판과 후보가 Native 97.72%, WASM 97.80%로 같았다. 같은 Native 조건에서 원 PR head도 97.72%였고 세 출력의 PNG 해시가 같았다. 선행 PR에 기록된 글머리 기호의 글꼴 차이도 해당 영역에 남아 있다. [분할 그림 Native](../assets/integration_10238_10366_20261215/10238/split/native/candidate.tsv) · [로고 Native](../assets/integration_10238_10366_20261215/10238/logo/native/candidate.tsv) · [로고 WASM](../assets/integration_10238_10366_20261215/10238/logo/wasm/candidate.tsv)

Studio의 Canvas2D 실제 화면에서 1쪽의 변경 픽셀 456개가 QR 밑줄에 모였다. 로컬 글꼴에 대한 브라우저 권한을 차단한 세션에서는 기준판과 후보가 모두 Canvas2D로 전환했다. 글꼴 준비가 완료되지 않은 패밀리는 한양견고딕, 한양신명조, 휴먼고딕, 휴먼모음T였다. 별도 세션에서 권한을 허용하고 Studio 글꼴 감지를 실행하니 양쪽 모두 7쪽 문서를 명시적으로 CanvasKit으로 열었다. 1쪽 캔버스를 직접 캡처한 결과 변경 픽셀 456개 모두 같은 QR 밑줄 영역에 있었다. [Studio 화면 대조](../assets/integration_10238_10366_20261215/studio-comparison.json) · [CanvasKit 권한 및 1쪽 대조](../assets/integration_10238_10366_20261215/canvaskit-comparison.json) · [최종 WASM의 CanvasKit 재확인](../assets/integration_10238_10366_20261215/final-canvaskit-preservation.json) · [검토 지침](../../manual/verification/renderer_backend_verification.md#canvaskit-글꼴-준비와-실제-화면-확인)

## 1쪽 증적

- Native [raw](../assets/integration_10238_10366_20261215/10238/gne/native/raw-001.png) · [Print](../assets/integration_10238_10366_20261215/10238/gne/native/print-001.png) · [review](../assets/integration_10238_10366_20261215/10238/gne/native/review-001.png) · [overlay](../assets/integration_10238_10366_20261215/10238/gne/native/overlay-001.png)
- fresh WASM [raw](../assets/integration_10238_10366_20261215/10238/gne/wasm/raw-001.png) · [Print](../assets/integration_10238_10366_20261215/10238/gne/wasm/print-001.png) · [review](../assets/integration_10238_10366_20261215/10238/gne/wasm/review-001.png) · [overlay](../assets/integration_10238_10366_20261215/10238/gne/wasm/overlay-001.png)

공통 검증의 기준판은 `781ba14247e8e0a54d9961d6d716b13ff412e651`이다. [입력과 빌드 출처](../assets/integration_10238_10366_20261215/provenance.json) · [보호 문서 전쪽 대조](../assets/integration_10238_10366_20261215/protected-pages.tsv)

## 통합 후보 검증

검증한 코드 커밋은 `b74f97bcbb43ffd2effc203aa1aa0fb465187114`이다. 최소 글꼴 환경에서 release-test 15,236건과 Native Skia 4,278건이 통과했다. Studio는 2,934건 통과, 2건 건너뜀이다.
최종 코드의 Native와 fresh WASM을 다시 빌드해 원 PR 주장 문서와 대조군 총 50개 쪽·경로 조합의 PNG 및 TSV가 앞선 후보에서 그대로 유지됨을 확인했다. 보호 문서 5,264개 쪽·경로의 판정은 주석 가져오기 코드가 실행되지 않는 원본 열기·출력 경로의 기존 결과를 사용했다.
[검증 결과와 빌드 출처](../assets/integration_10238_10366_20261215/validation.json) · [최종 후보 출력 보존](../assets/integration_10238_10366_20261215/final-claims-preservation.json)
