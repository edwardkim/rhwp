# PR #9813 검토 — Direct PDF의 한컴 채우기 무늬 6종

## 최종 판정

**메인터너 보정 후 수용 가능 — Direct PDF 채우기 무늬 6종의 로컬 검증 완료.** HWP와 HWPX의 실제 Direct PDF 출력에서 여섯 무늬를 확인했다. PDF 이미지 스트림을 검사하는 테스트 보조 함수를 보정한 뒤 Native Skia 회귀 48건이 통과했다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자 | [#9813](https://github.com/edwardkim/rhwp/pull/9813) · seo-rii |
| 원 head | `6d39e8df2927f8b2ba091c79885ad1c2ba31ebbe` |
| 기준 devel | `bf6a2bea11d27b4758e54f4da51176312b469fca` |
| 통합 후보 | `7dc6d1bf70be5c1fe1de8ad514a675d6bafeeae4` |
| 체리픽 | `03ca453ae006`, `c8b2d4c7f9af`, `1084cabbe2c5` |
| 메인터너 보정 | `b0c3b1d5d1d7930da53a3a2fe16753c30ed2b55c` |
| 접수 상태 | Open · reviewer `jangster77` |

## 변경과 검토 범위

HWP와 HWPX의 여섯 가지 채우기 무늬를 Direct PDF로 출력해 타일 간격과 방향, 단색 대조군을 확인한다.

## 검증 입력과 증적

원 PR이 사용한 Microsoft Print to PDF와 구별해 데스크톱 한컴 2024 13.0.0.4225의 Hancom PDF Print를 공식 대조에 사용한다.

## 실제 Direct PDF 대조


기준 devel의 Direct PDF는 채우기 무늬를 `unsupportedPatternFill`로 보고했다. 후보는 HWP·HWPX 1쪽을 모두 출력하며 한컴 2024 Hancom PDF Print 대조 실루엣은 각각 98.14%였다. 수평·수직·두 사선·격자·교차 사선 방향과 단색 행을 직접 확인했다. 사선과 격자의 위상 차이가 겹침 이미지에 남는다.

Native 회귀 실행 중 공용 테스트 보조 함수가 PDF의 압축 데이터 뒤에서 다른 개체 사전과 짝을 맺는 오류를 확인했다. 생성 PDF의 사전과 스트림 길이로 payload를 읽도록 고쳤다. 타일 수, 패턴 종류, 각 색의 검사 기준은 기존과 같다. 보정 후 Native Skia 회귀 48건이 통과했다. 같은 Microsoft Print PDF 조건으로 재현한 두 입력은 원 PR의 TSV 표시값 98.26%와 일치했다. 공식 대조는 페이지마다 Hancom PDF Print를 적용했다.

## 검증 자료 링크

[통합 검증 요약](../assets/seo_rii_9599_9832_20261204/README.md) · [비교 기준과 결과](../assets/seo_rii_9599_9832_20261204/pr9813/reference-comparison.json) · [HWP TSV](../assets/seo_rii_9599_9832_20261204/pr9813/hatches-hwp/silhouette.tsv) · [HWP review](../assets/seo_rii_9599_9832_20261204/pr9813/hatches-hwp/review-001.png) · [overlay](../assets/seo_rii_9599_9832_20261204/pr9813/hatches-hwp/overlay-001.png) · [HWPX TSV](../assets/seo_rii_9599_9832_20261204/pr9813/hatches-hwpx/silhouette.tsv) · [HWPX review](../assets/seo_rii_9599_9832_20261204/pr9813/hatches-hwpx/review-001.png) · [overlay](../assets/seo_rii_9599_9832_20261204/pr9813/hatches-hwpx/overlay-001.png) · [Hancom PDF 인쇄 영수증·파일 해시](../assets/seo_rii_9599_9832_20261204/hancom-print-provenance.json)

- [검증 입력](../../../samples/issue8978/fill-patterns-0-6.hwp) · [한컴 Print PDF](../../../pdf/issue8978/hancom-print/fill-patterns-0-6-2024.pdf)
- [검증 입력](../../../samples/issue8978/fill-patterns-0-6.hancom2024.hwpx) · [한컴 Print PDF](../../../pdf/issue8978/hancom-print/fill-patterns-0-6.hancom2024-2024.pdf)

[공통 보호 문서 4,046쪽 결과](../assets/seo_rii_9599_9832_20261204/protection/protection-validation.json)

## Merge 후 contributor PR comment 계획

통합 후보 검증 결과, 대상 페이지의 증적, 최종 병합 SHA와 CI 링크를 원 PR에 기록한다.
