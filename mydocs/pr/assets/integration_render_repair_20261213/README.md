# 편집·조판 통합 검토 증적

개별 검토는 아래 원 PR의 실제 입력·인쇄본·최종 후보를 기준으로 했습니다.
검증 코드 `4459c8b62a5f4aae6cf3a7a91b1709bcb2c1bf55` · 고정 `upstream/devel` `4c254ee93fe4cd28c96742464eab5288fca3aaaa`.

| 원 PR | 작성자 | 마지막 적용 커밋 | 개별 검토 |
| --- | --- | --- | --- |
| [#10240](https://github.com/edwardkim/rhwp/pull/10240) | `planet6897` | `61e4ee971dc3cc14b5b963ac6135cfa16eace30c` | [검토](../../archives/pr_10240_review.md) |
| [#10246](https://github.com/edwardkim/rhwp/pull/10246) | `planet6897` | `99f3e0a299fa557523784fe6baa6eda3a69a4e24` | [검토](../../archives/pr_10246_review.md) |
| [#10248](https://github.com/edwardkim/rhwp/pull/10248) | `planet6897` | `b56c638cb3134f26b42c1cdebf8ba86ebe77e208` | [검토](../../archives/pr_10248_review.md) |
| [#10252](https://github.com/edwardkim/rhwp/pull/10252) | `seo-rii` | `4bb372621bf606f9c53e18c926d2060ed3e06a30` | [검토](../../archives/pr_10252_review.md) |
| [#10253](https://github.com/edwardkim/rhwp/pull/10253) | `seo-rii` | `af2b1d0707127068d423e75f5853f53106d61cfb` | [검토](../../archives/pr_10253_review.md) |
| [#10256](https://github.com/edwardkim/rhwp/pull/10256) | `seo-rii` | `bf5aa58caa04243acf95597f1264d956013848e5` | [검토](../../archives/pr_10256_review.md) |
| [#10258](https://github.com/edwardkim/rhwp/pull/10258) | `seo-rii` | `b962a7b281f40f7c72fcbd29c3be24a66bb52ab9` | [검토](../../archives/pr_10258_review.md) |
| [#10264](https://github.com/edwardkim/rhwp/pull/10264) | `seo-rii` | `8b7e48c84c4ed651088b2f58075767c1c7c0db1e` | [검토](../../archives/pr_10264_review.md) |
| [#10265](https://github.com/edwardkim/rhwp/pull/10265) | `planet6897` | `eb066e510fcaca4003c32868b89af53de20be651` | [검토](../../archives/pr_10265_review.md) |

원 PR 번호 순서로 적용하고 메인터너 보정을 뒤에 배치했습니다. 기존 원 PR head는 그대로 보존했습니다.

건축법 시행령의 앞 표 점유, 이어지는 RowBreak 조각의 시작점과 아래 괘선을 함께 보정했습니다. 같은 한컴 2020 인쇄본의 10·11·20쪽은 Native·fresh WASM 모두 100.00%입니다. 구형 HWP의 기호 슬롯 `‧`와 짧은 셀 글머리표 줄의 끝 공백은 독립 Print의 저장 전진을 보존하게 했습니다.

Native·fresh WASM 전체 주장 200쪽을 대조했습니다. 보호문서는 5,264쪽 중 하락·누락 0쪽, 상승 2쪽입니다. [보호문서 전쪽 기록](protected-validation.json) · [Rust 및 Skia 검사](validation.json).

출력 비교 자료는 데스크톱 한컴 2020 또는 2024에서 `Hancom PDF`로 인쇄했습니다. 기준과 후보는 같은 DPI 및 글꼴 공급으로 비교했습니다.

#10277의 수식 관계 화살표를 새 기준과 리베이스 후보에서 다시 검사했습니다. 수식 카탈로그·퍼센트 원본의 Native·fresh WASM 전쪽 및 대표 review·overlay를 [수식 보존 대조](incoming-10277/comparison.json)에 연결했습니다.
