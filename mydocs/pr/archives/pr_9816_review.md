# PR #9816 검토 — 원뿔형 Print 색 표본 실측

## 최종 판정

**승인.** 공식 한컴 Print PDF에서 다시 측정한 72개 표본의 쪽·좌표·색이 제출한 TSV와 모두 일치한다. 통합 PR은 공통 검증과 원격 CI를 마친 뒤 병합한다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자 | [#9816](https://github.com/edwardkim/rhwp/pull/9816) · seo-rii |
| 원 head | `4f04f8e9e1fa497ae84751b2e50fe0b040c9766a` |
| 기준 devel | `bf6a2bea11d27b4758e54f4da51176312b469fca` |
| 통합 후보 | `7dc6d1bf70be5c1fe1de8ad514a675d6bafeeae4` |
| 체리픽 | `8c122aa54c5f`, `043aeef5a268` |
| 접수 상태 | Open · reviewer `jangster77` |

## 변경과 검토 범위

한컴 Print 여섯 쪽에서 중심과 각도별 색을 재측정해 기록의 재현성을 확인한다.

## 검증 입력과 증적

이 PR은 실측 근거와 스크립트의 변경이다. 제품 출력의 보정은 #9822에서 확인한다.

## 실행 결과

- `scripts/test_measure_conical_print.py` 1건 통과.
- `scripts/measure_conical_print.py pdf/issue536/conical-center-contract-2020.pdf`로 측정한 6쪽 72개 Print 색 표본의 차이 0건.
- 대조 PDF SHA-256은 `9c2894462a93cb1c88960dfcd9b1e84e90022757540a9e34cab7537c76be9c0f`다.

## 검증 자료 링크

[통합 검증 요약](../assets/seo_rii_9599_9832_20261204/README.md) · [한컴 Print 표본 72개 확인](../assets/seo_rii_9599_9832_20261204/pr9816/hancom-print-colors.json)

[공통 보호 문서 4,046쪽 결과](../assets/seo_rii_9599_9832_20261204/protection/protection-validation.json)

## Merge 후 contributor PR comment 계획

통합 후보 검증 결과, 대상 페이지의 증적, 최종 병합 SHA와 CI 링크를 원 PR에 기록한다.
