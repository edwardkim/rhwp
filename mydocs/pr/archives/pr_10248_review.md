# PR #10248 리뷰

## 최종 판정

**메인터너 보정 후 수용 가능 — #10239 해결 범위의 로컬 검증 완료.**

[통합 PR #10285](https://github.com/edwardkim/rhwp/pull/10285)의 코드 후보 `9890971b6b2e45b6560fa5b9b81daf4d7066464b`에서 [CI](https://github.com/edwardkim/rhwp/actions/runs/49132380335)와 필요한 원격 검사를 통과했습니다. 문서 기록을 포함한 최신 head의 검사를 확인한 뒤 일반 병합합니다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자 | [#10248](https://github.com/edwardkim/rhwp/pull/10248) · `planet6897` |
| 원 head | `4dac1e63d16b98eabb9a4e61871a0e33f859d51d` |
| 고정 `upstream/devel` | `4c254ee93fe4cd28c96742464eab5288fca3aaaa` |
| 마지막 체리픽 | `b56c638cb3134f26b42c1cdebf8ba86ebe77e208` |
| 최종 검증 코드 | `4459c8b62a5f4aae6cf3a7a91b1709bcb2c1bf55` |
| 관련 이슈 | [#10239](https://github.com/edwardkim/rhwp/issues/10239) 종료 대상 |
| 원 PR 리뷰어 | `jangster77` |
| 원 head 상태 | 병합 가능 · 게시 검사 39개 조회 |

PR 번호 순서로 누적 체리픽했습니다. [적용 순서 및 최종 검증](../assets/integration_render_repair_20261213/README.md).

## 변경과 검토 범위

보도자료의 그림 표는 다음 쪽으로 이동하며 앞쪽 본문을 덮지 않습니다. 시행령에서는 닫힌 앞 표의 점유 끝에 뒤 표를 배치하고 저장된 줄 경계로 쪽을 나눕니다.

## 검증 입력

- `samples/issue10239/press_release_rewound_float_table.hwpx`의 3·4쪽을 확대 판독 대상으로 지정했습니다. 기준 PDF는 `pdf/issue10239/press_release_rewound_float_table-2024.pdf`이며 SHA-256은 `ee4b5ffda5885097b5261a1e0e858ac28a1c3a769206922bc0dc368295249cf7`입니다.
- `34890_규제영향분석서(건축법 시행령).hwp`의 2·10·11·20쪽을 직접 판독했습니다. 같은 원본을 한컴 2020 `Hancom PDF`로 다시 인쇄한 23쪽을 기준으로 사용했습니다. 새 기준 PDF SHA-256은 `e70a056299c821202e62a361d4a4b9f6d542b42d44e008e3ac59b3d034208287`입니다.

기준은 데스크톱 한컴 2020·2024의 `Hancom PDF` Print 인쇄본입니다. Native Skia와 새로 빌드한 WASM Canvas2D에서 96dpi raw 실루엣을 측정했습니다.

| 문서 | 출력 | 총 쪽 | 후보 최저 | 원 PR 동등 조건 하락 |
| --- | --- | ---: | ---: | ---: |
| [rewound-press](../assets/integration_render_repair_20261213/claims/pr-10248/rewound-press/native/silhouette.tsv) | native | 4 | 98.80% (1쪽) | 0쪽 |
| [rewound-press](../assets/integration_render_repair_20261213/claims/pr-10248/rewound-press/wasm/silhouette.tsv) | wasm | 4 | 98.79% (1쪽) | 0쪽 |
| [regulation-34890](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/native/silhouette.tsv) | native | 23 | 99.55% (22쪽) | 0쪽 |
| [regulation-34890](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/wasm/silhouette.tsv) | wasm | 23 | 99.55% (22쪽) | 0쪽 |

[원 PR 제출값·기준판·최종 후보 전쪽 대조](../assets/integration_render_repair_20261213/claims/pr-10248/page-comparison.json).

제출값과 후보 사이에 차이가 관측된 출력은 원 PR head를 같은 Mac에서 다시 빌드했습니다. 같은 원본·Print PDF·글꼴 공급·96dpi로 비교했습니다. [원 head 전쪽 재측정](../assets/integration_render_repair_20261213/claims/pr-10248/source-head-comparison.json).

## 메인터너 보정

시행령 2·10·11·20쪽에서 첫 RowBreak 조각의 물리적 시작점과 잘린 행 소유가 어긋났습니다. `34f94a3ba0`는 앞 표 점유 뒤에서 첫 조각을 시작합니다. `7dd7670fea`와 `89a68d7054`는 원본의 선언 높이와 아래 괘선의 실제 여백을 같이 보존합니다.

| 건축법 시행령 | 기준 Native | 최종 Native | 기준 WASM | 최종 WASM |
| ---: | ---: | ---: | ---: | ---: |
| 2쪽 | 74.69% | 99.98% | 74.37% | 99.95% |
| 10쪽 | 54.15% | 100.00% | 53.29% | 100.00% |
| 11쪽 | 18.17% | 100.00% | 18.21% | 100.00% |
| 20쪽 | 87.42% | 100.00% | 87.36% | 100.00% |

## 직접 비교 이미지

- rewound-press native 3쪽 · [raw](../assets/integration_render_repair_20261213/claims/pr-10248/rewound-press/native/p003/raw-003.png) · [한컴 PDF](../assets/integration_render_repair_20261213/claims/pr-10248/rewound-press/native/p003/pdf-003.png) · [review](../assets/integration_render_repair_20261213/claims/pr-10248/rewound-press/native/p003/review-003.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10248/rewound-press/native/p003/overlay-003.png)
- rewound-press native 4쪽 · [raw](../assets/integration_render_repair_20261213/claims/pr-10248/rewound-press/native/p004/raw-004.png) · [한컴 PDF](../assets/integration_render_repair_20261213/claims/pr-10248/rewound-press/native/p004/pdf-004.png) · [review](../assets/integration_render_repair_20261213/claims/pr-10248/rewound-press/native/p004/review-004.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10248/rewound-press/native/p004/overlay-004.png)
- rewound-press wasm 3쪽 · [raw](../assets/integration_render_repair_20261213/claims/pr-10248/rewound-press/wasm/p003/raw-003.png) · [한컴 PDF](../assets/integration_render_repair_20261213/claims/pr-10248/rewound-press/wasm/p003/pdf-003.png) · [review](../assets/integration_render_repair_20261213/claims/pr-10248/rewound-press/wasm/p003/review-003.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10248/rewound-press/wasm/p003/overlay-003.png)
- rewound-press wasm 4쪽 · [raw](../assets/integration_render_repair_20261213/claims/pr-10248/rewound-press/wasm/p004/raw-004.png) · [한컴 PDF](../assets/integration_render_repair_20261213/claims/pr-10248/rewound-press/wasm/p004/pdf-004.png) · [review](../assets/integration_render_repair_20261213/claims/pr-10248/rewound-press/wasm/p004/review-004.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10248/rewound-press/wasm/p004/overlay-004.png)
- regulation-34890 native 2쪽 · [raw](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/native/p002/raw-002.png) · [한컴 PDF](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/native/p002/pdf-002.png) · [review](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/native/p002/review-002.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/native/p002/overlay-002.png)
- regulation-34890 native 10쪽 · [raw](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/native/p010/raw-010.png) · [한컴 PDF](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/native/p010/pdf-010.png) · [review](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/native/p010/review-010.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/native/p010/overlay-010.png)
- regulation-34890 native 11쪽 · [raw](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/native/p011/raw-011.png) · [한컴 PDF](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/native/p011/pdf-011.png) · [review](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/native/p011/review-011.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/native/p011/overlay-011.png)
- regulation-34890 native 20쪽 · [raw](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/native/p020/raw-020.png) · [한컴 PDF](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/native/p020/pdf-020.png) · [review](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/native/p020/review-020.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/native/p020/overlay-020.png)
- regulation-34890 wasm 2쪽 · [raw](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/wasm/p002/raw-002.png) · [한컴 PDF](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/wasm/p002/pdf-002.png) · [review](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/wasm/p002/review-002.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/wasm/p002/overlay-002.png)
- regulation-34890 wasm 10쪽 · [raw](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/wasm/p010/raw-010.png) · [한컴 PDF](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/wasm/p010/pdf-010.png) · [review](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/wasm/p010/review-010.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/wasm/p010/overlay-010.png)
- regulation-34890 wasm 11쪽 · [raw](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/wasm/p011/raw-011.png) · [한컴 PDF](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/wasm/p011/pdf-011.png) · [review](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/wasm/p011/review-011.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/wasm/p011/overlay-011.png)
- regulation-34890 wasm 20쪽 · [raw](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/wasm/p020/raw-020.png) · [한컴 PDF](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/wasm/p020/pdf-020.png) · [review](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/wasm/p020/review-020.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/wasm/p020/overlay-020.png)

## 보호 문서 확인

최종 후보의 Native·fresh WASM 보호 문서 5,264쪽에서 공식 두 자리 표시값 미달과 누락은 각각 0쪽입니다. [전쪽 검증 기록](../assets/integration_render_repair_20261213/protected-validation.json).

## Merge 후 contributor PR comment 계획

병합 SHA를 고정해 아래 review·overlay를 함께 표시합니다. 확인한 원 head, 수용 범위, 실제 CI, 메인터너 보정 이유와 개별 전쪽 검토를 연결한 뒤 원 PR에서 Comment 리뷰로 게시합니다.

- regulation-34890 native 2쪽 · [review](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/native/p002/review-002.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/native/p002/overlay-002.png)
- regulation-34890 native 10쪽 · [review](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/native/p010/review-010.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/native/p010/overlay-010.png)
- regulation-34890 native 11쪽 · [review](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/native/p011/review-011.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/native/p011/overlay-011.png)
- regulation-34890 native 20쪽 · [review](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/native/p020/review-020.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10248/regulation-34890/native/p020/overlay-020.png)
- rewound-press native 3쪽 · [review](../assets/integration_render_repair_20261213/claims/pr-10248/rewound-press/native/p003/review-003.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10248/rewound-press/native/p003/overlay-003.png)
- rewound-press native 4쪽 · [review](../assets/integration_render_repair_20261213/claims/pr-10248/rewound-press/native/p004/review-004.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10248/rewound-press/native/p004/overlay-004.png)
