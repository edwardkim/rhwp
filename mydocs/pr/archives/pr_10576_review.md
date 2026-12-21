# PR #10576 리뷰 — 꼬리말·위 캡션·자리차지 그림 배치

## 최종 판정

**승인** — 원 PR 141쪽의 조판 주장과 기존 RGB Print 전달 계약을 확인하고 동일 환경 원 head 대조를 완료했다.

## 접수 정보

| 항목 | 내용 |
|---|---|
| 원 PR / 관련 이슈 | [#10576](https://github.com/edwardkim/rhwp/pull/10576) / [#10573](https://github.com/edwardkim/rhwp/issues/10573) |
| 작성자 | planet6897 (기존 기여자) |
| 원 head / 원 base | `3c89bf8b027493021149c6229b0fc9fbd4a23442` / `69604b1408d2ba01fb7b45e74d67055624ed8fc6` |
| 통합 | 12차 열린 이슈 10건, PR #10575 위에 원 PR 커밋 4개를 순차 체리픽했다. 충돌 없음. |
| 검토자 | jangster77 |

## 변경과 검토 범위

- 아래 정렬 꼬리말에서 그릴 글리프가 없는 저장 줄도 점유하는 높이를 포함한다.
- 위 캡션 RowBreak 표의 첫 조각 배치에서 위 캡션이 두 번 계상되는 문제를 보정한다.
- 같은 저장 줄 여유에 앵커된 두 자리차지 그림이 공유하는 문단 원점을 복원한다. 후속 글줄의 저장 흐름을 유지한다.
- 디스크에 들어 있는 BMP를 PDF 이미지로 대체하지 않는다. 독립 PDF에 실제로 기록된 8개 JPEG 양자화표와 원본 RGB BMP로 기존 Print 전달 품질 규칙을 대조했다. [원인 분석](../assets/issues-oldest-batch12-20261221/pr10576/initial-analysis.md).

## 검증 입력과 결과

원본 `samples/issue10573/interim_report.hwp`는 한글 2018 저장본이다. 기준 PDF는 `pdf/issue10573/interim_report-2020.pdf`, 한컴 2020 `11.0.0.9172` 데스크톱 Hancom PDF Print(`1.3.0.550`), 총 141쪽. PDF의 8개 JPEG 품질과 원본 RGB Print 계약이 일치하므로 동일 141쪽의 Native 및 fresh WASM에 `--print-bmp-full-color`를 적용했다. 픽셀 판정은 공식 raw 실루엣 2px 이웃, 96 DPI를 유지했다.

| 대상 | 원 PR Native | 통합 Native | 원 PR WASM | 통합 WASM |
|---|---:|---:|---:|---:|
| 전쪽 최저 | 96.40 | 99.31 | 96.39 | 99.30 |
| 27쪽 | 100.00 | 100.00 | 100.00 | 100.00 |
| 62쪽 | 98.77 | 99.38 | 98.77 | 99.39 |
| 63쪽 | 96.40 | 99.67 | 96.39 | 99.67 |
| 66쪽 | 99.96 | 99.99 | 99.96 | 99.99 |
| 98% 미만 | 1 | 0 | 1 | 0 |

[Native 전쪽 TSV](../assets/issues-oldest-batch12-20261221/pr10576/final/native/silhouette.tsv) · [WASM 전쪽 TSV](../assets/issues-oldest-batch12-20261221/pr10576/final/wasm/silhouette.tsv).

![Native 27쪽 review](../assets/issues-oldest-batch12-20261221/pr10576/final/native/review-027.png)
![Native 27쪽 overlay](../assets/issues-oldest-batch12-20261221/pr10576/final/native/overlay-027.png)

![WASM 63쪽 review](../assets/issues-oldest-batch12-20261221/pr10576/final/wasm/review-063.png)
![WASM 63쪽 overlay](../assets/issues-oldest-batch12-20261221/pr10576/final/wasm/overlay-063.png)

![WASM 66쪽 review](../assets/issues-oldest-batch12-20261221/pr10576/final/wasm/review-066.png)
![WASM 66쪽 overlay](../assets/issues-oldest-batch12-20261221/pr10576/final/wasm/overlay-066.png)

원 PR에 기록된 일부 소수 둘째 자리 차이는 제출 head 자체를 동일 Mac 글꼴·인쇄 전달·채점 조건에서 별도 빌드하여 비교했다. fresh WASM 141개 원 head와 최종 통합 후보의 PNG SHA-256과 공식 표시값은 모두 일치했다. [동일 조건 WASM 대조](../assets/issues-oldest-batch12-20261221/pr10576/source-same-condition/wasm-comparison.json).

정본 보호문서 Native·fresh WASM 5,264쪽 모두 공식 표시값 유지, 중간 R18 최소 글꼴 전체 회귀 15,724건 통과(43건 정상 생략). Native도 원 head `3c89bf8b027493021149c6229b0fc9fbd4a23442`를 Mac에서 별도 빌드했다. 같은 RGB BMP Print 조건·공급 파일·독립 PDF로 141쪽 전쪽의 PNG SHA-256 및 표시값이 R18 후보와 동일하다. [동일 조건 Native 대조](../assets/issues-oldest-batch12-20261221/pr10576/source-same-condition/native-comparison.json). #10581을 추가한 최종 후보 `2d5c0a40f4c089d01ba5b5df393399c813b5b37c`의 양쪽 141쪽 PNG도 R18과 전부 같았다. [최종 직접 비교](../assets/issues-oldest-batch12-20261221/direct-validation.json).

## Merge 후 contributor PR comment 계획

기존 Print 전달 옵션을 적용한 이유와 원 head 동일 환경 Native·WASM 대조를 존댓말로 설명한다. 통합 PR의 최종 CI, 병합 SHA, 전쪽 TSV와 27·63·66쪽 review/overlay, Visual Sweep 지침을 연결하여 게시하고 API로 확인한다. 원 PR과 관련 이슈 #10573은 실제 병합 후 종료한다.

## 최종 통합 검증

최종 제품 `2d5c0a40f4c089d01ba5b5df393399c813b5b37c`의 파생 suite를 갱신한 최소 글꼴 전체 회귀 15,727건이 모두 통과했다(정상 생략 43건). Native Skia 4,037건 및 CI 개별 검사 220건, fmt, 일반·WASM·workspace Clippy, workspace 빌드, 문서 테스트, 신규 HWP 6종 보안 검사 6건, Studio 3,002건 및 실제 편집·저장·표지 경로를 확인했다. 정본 보호문서 Native·WASM 5,264쪽 공식값과 일치하고 직접 검증 20종 양쪽 1,202쪽에서 98% 미만이 없다. [최종 로컬 검증](../assets/issues-oldest-batch12-20261221/local-validation.json) · [직접 비교](../assets/issues-oldest-batch12-20261221/direct-validation.json) · [보호 비교](../assets/issues-oldest-batch12-20261221/protected-validation.json).
