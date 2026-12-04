# PR #9832 검토 — Native 페이지 단위 대체 글꼴 CFF 윤곽 캐시

## 최종 판정

**승인.** 동명인 두 CFF face를 번갈아 소비해도 독립 출력과 동일하다는 Native 회귀가 통과했다. 통합 PR은 공통 검증과 최신 head CI를 마친 뒤 병합한다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자 | [#9832](https://github.com/edwardkim/rhwp/pull/9832) · seo-rii |
| 원 head | `bf815099f96470d69ec857682761f7752b465188` |
| 기준 devel | `bf6a2bea11d27b4758e54f4da51176312b469fca` |
| 통합 후보 | `7dc6d1bf70be5c1fe1de8ad514a675d6bafeeae4` |
| 체리픽 | `af3980f96add`, `7dc6d1bf70be` |
| 접수 상태 | Open · reviewer `jangster77` |

## 변경과 검토 범위

같은 글꼴 프로그램·글리프 윤곽의 재사용과 크기·자간 등의 배치 독립성을 확인한다.

## 검증 입력과 증적

글꼴 파일이나 테스트 픽스를 새로 공급하지 않고 정본 공급 계약으로 확인한다.

## 페이지 단위 윤곽 재사용

`legacy_font_outline_contract` 24건이 통과했다. 동명 CFF의 실제 face 순서와 글리프 차이를 래스터 출력에서 확인했다. 원 PR의 CPU 수치는 지정 CFF를 공급한 Linux 윤곽 그리기 구간의 측정값이다. Mac 통합 검토에서는 글리프 보존을 확인했다.

## 검증 자료 링크

[통합 검증 요약](../assets/seo_rii_9599_9832_20261204/README.md)

[공통 보호 문서 4,046쪽 결과](../assets/seo_rii_9599_9832_20261204/protection/protection-validation.json)

## Merge 후 contributor PR comment 계획

통합 후보 검증 결과, 대상 페이지의 증적, 최종 병합 SHA와 CI 링크를 원 PR에 기록한다.
