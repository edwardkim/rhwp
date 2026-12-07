# PR #10013 리뷰 — 본문·표 셀·개체 문맥 메뉴의 영어 번역

## 최종 판정

**승인.** 로컬 통합 후보 `b5285f2331bd`에서 원 PR의 변경을 검증했습니다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#10013](https://github.com/edwardkim/rhwp/pull/10013) · `leonardcl` · devel |
| 원 head | `b977dc9ca013d6cbafd996b874faa0a8611aa74d` |
| 기준 devel | `13aec302fce22bc112653673261fb83279268e7d` |
| 통합 코드 후보 | `f799fe906a1030ab9f3129514aeae0cc92e4d707` |
| 관련 이슈 | [#5852](https://github.com/edwardkim/rhwp/issues/5852) |

## 변경과 검토 범위

- 본문·표·개체에서 선택한 언어에 맞춰 번역 문자열을 표시한다. 기존 명령 ID와 메뉴 활성 조건을 유지한다.
- 실제 Studio 브라우저에서 빈 문서 본문과 표 셀의 영어·한국어 메뉴를 대조한다.
- 첫 기여다. #5852의 번역 개선 중 문맥 메뉴 범위이며 이슈는 계속 추적한다.

## 체리픽과 보정

| 원 커밋 | 통합 커밋 |
| --- | --- |
| `b977dc9ca013d6cbafd996b874faa0a8611aa74d` | `712de83774abe176a094c1d9797d4ce07dcc9dcf` |

## 최신 devel 재현

영어 본문 메뉴 10개 중 3개, 표 셀 메뉴 22개 중 7개가 한국어였다. 같은 경로에서 한국어 표시와 명령 순서를 대조한다.

## 검증 입력과 결과

최종 증적과 검증 결과를 이 절에 갱신한다.


## 현재 코드 실측

- 새 WASM 파일의 실제 로딩 해시를 확인한 Chrome에서 영어 본문 10개, 표 셀 22개 메뉴에 한국어가 0개였다. 한국어 메뉴는 텍스트, 명령 ID, 순서, 활성 상태가 devel과 일치했다. 영어 명령 ID와 순서도 일치했다.
- 그림·묶음·차트 등 다른 메뉴 경로의 영어 문자열은 공통 카탈로그 검사로 확인했다. 첫 기여에 감사드리며, 문맥 메뉴 외에 남은 번역은 #5852에서 추적한다.

## 재현 증적

- [메뉴 명령·언어 대조](../assets/planet_arc_10013_20261207/studio/context-menu.json)
- [영어 본문](../assets/planet_arc_10013_20261207/studio/body-en.png)
- [영어 표 셀](../assets/planet_arc_10013_20261207/studio/cell-en.png)
- [한국어 본문](../assets/planet_arc_10013_20261207/studio/body-ko.png)
- [한국어 표 셀](../assets/planet_arc_10013_20261207/studio/cell-ko.png)

## 통합 후보의 로컬 검사

최소 글꼴 환경의 Rust 회귀와 Native Skia 검사 결과입니다. [검증 기록](../assets/planet_arc_10013_20261207/rust-validation.json)

## Merge 후 contributor PR comment 계획

- 원 head와 **승인** 판정을 본문의 체리픽·검증 기록과 함께 확인합니다. 통합 PR 링크, 실제 병합 SHA, 통과한 검사, 원 기여에 대한 감사를 남깁니다.
- 기능 검증 결과와 위의 실제 재현 증적을 연결합니다.
