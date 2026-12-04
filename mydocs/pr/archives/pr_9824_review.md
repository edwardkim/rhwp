# PR #9824 검토 — Native SVG·PDF 명조 대체 글꼴

## 최종 판정

**승인.** Native SVG·PDF 실제 CLI와 설치·문서 대체의 우선순위 회귀가 통과했다. 통합 PR은 공통 검증과 최신 head CI를 마친 뒤 병합한다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자 | [#9824](https://github.com/edwardkim/rhwp/pull/9824) · seo-rii |
| 원 head | `5c05f7f31bac23d43c2733e0810457de53bc9a11` |
| 기준 devel | `bf6a2bea11d27b4758e54f4da51176312b469fca` |
| 통합 후보 | `7dc6d1bf70be5c1fe1de8ad514a675d6bafeeae4` |
| 체리픽 | `b56095987e5f` |
| 접수 상태 | Open · reviewer `jangster77` |

[이슈 #9397](https://github.com/edwardkim/rhwp/issues/9397)은 원래 이름의 설치 글꼴이나 개별 대체가 없는 명조가 Native 내보내기에서 고딕으로 출력되는 범위다. 통합 후 이 범위의 해결을 확인하고 종료한다.

## 변경과 검토 범위

자동 및 명시 대체에서 SVG의 줄 텍스트, PDF의 내장 글꼴명·프로그램, 같은 이름의 설치 글꼴 우선순위를 확인한다.

## 검증 입력과 증적

웹 명조 대체 규칙과 Native PDF의 PostScript 이름 매핑을 함께 확인한다.

## 실제 CLI 출력

최소 글꼴 환경에서 `issue_9397_native_serif_webfont`와 `issue_4966_font_rule_projection`이 통과했다. 공용 글꼴 규칙과 실제 PDF의 명조 글꼴 프로그램을 검사했다. PNG 비율은 이 PR의 요청 글꼴·내장 프로그램 검사의 판정값으로 사용하지 않았다.

## 검증 자료 링크

[통합 검증 요약](../assets/seo_rii_9599_9832_20261204/README.md)

[공통 보호 문서 4,046쪽 결과](../assets/seo_rii_9599_9832_20261204/protection/protection-validation.json)

## Merge 후 contributor PR comment 계획

통합 후보 검증 결과, 대상 페이지의 증적, 최종 병합 SHA와 CI 링크를 원 PR에 기록한다.
