# 이슈 #7535 검토 — HWPX 편집 시 오래된 자동 쪽 경계

## 신고 및 재현

[원 이슈 #7535](https://github.com/edwardkim/rhwp/issues/7535)

g3_05의 표 제목과 표가 서로 다른 쪽으로 분리되고, g3_0927의 실제 삭제 편집 후에도 과거 자동 페이지 리셋이 남았다.

## 보정

저장 좌표의 실제 수용 가능 여부를 확인해서 온전한 표에 한해 오래된 자동 경계를 재평가한다. 명시 쪽 나눔과 정상적인 경계는 보존한다.

## 회귀 검사

`issue_7535_stale_hwpx_table_reset`

## 최종 검증

**신고 재현 및 수정 검증 통과**. 통합 병합 후 종료 대상이다.

실제 삭제 편집 직후와 두 차례 HWPX 재열기 모두 5쪽으로, 제목과 표가 3쪽에 있다. 독립 한컴 2024 인쇄한 편집본 5쪽 모두 양쪽 출력 100.00%.

| 원본 | 쪽수 | Native 최저 | fresh WASM 최저 | 증적 |
| --- | ---: | ---: | ---: | --- |
| 7535a | 6 | 100.00% | 100.00% | [native TSV](../cases/7535a/native/silhouette.tsv) · [review](../cases/7535a/native/review-001.png) · [overlay](../cases/7535a/native/overlay-001.png) / [wasm TSV](../cases/7535a/wasm/silhouette.tsv) · [review](../cases/7535a/wasm/review-001.png) · [overlay](../cases/7535a/wasm/overlay-001.png) |
| 7535b | 6 | 100.00% | 100.00% | [native TSV](../cases/7535b/native/silhouette.tsv) · [review](../cases/7535b/native/review-001.png) · [overlay](../cases/7535b/native/overlay-001.png) / [wasm TSV](../cases/7535b/wasm/silhouette.tsv) · [review](../cases/7535b/wasm/review-001.png) · [overlay](../cases/7535b/wasm/overlay-001.png) |
| 7535-edited | 5 | 100.00% | 100.00% | [native TSV](../cases/7535-edited/native/silhouette.tsv) · [review](../cases/7535-edited/native/review-003.png) · [overlay](../cases/7535-edited/native/overlay-003.png) / [wasm TSV](../cases/7535-edited/wasm/silhouette.tsv) · [review](../cases/7535-edited/wasm/review-003.png) · [overlay](../cases/7535-edited/wasm/overlay-003.png) |

96dpi, 독립 데스크톱 한컴 2020 또는 2024 Hancom PDF 인쇄, raw 실루엣(2px 이웃) 두 자리 표시값. 인쇄본과 실제 원본의 SHA-256 및 공급 환경을 [Native](../claims-native.json)와 [WASM](../claims-wasm.json) 기록에서 확인할 수 있다.

공통 회귀: 최소 글꼴 release-test 15,605/15,605 통과, 실패 0, 43 skipped. [공통 공개 웹폰트 검증](../contributor-gate.json).
