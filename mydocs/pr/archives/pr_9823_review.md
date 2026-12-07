# PR #9823 검토 — Native 글꼴 공급과 누락된 한글 음절

## 최종 판정

**승인.** Linux Fontconfig 격리에서 보고서 네 쪽의 한글 잉크를 확인했다. macOS에서는 최소 글꼴 환경에서 같은 회귀 모듈을 실행했다. 통합 PR은 공통 검증과 최신 head CI를 마친 뒤 병합한다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자 | [#9823](https://github.com/edwardkim/rhwp/pull/9823) · seo-rii |
| 원 head | `04a953cd33d68608e55f7575634204e062ce77da` |
| 기준 devel | `bf6a2bea11d27b4758e54f4da51176312b469fca` |
| 통합 후보 | `7dc6d1bf70be5c1fe1de8ad514a675d6bafeeae4` |
| 체리픽 | `50c47392f1fb`, `8067fc41e402` |
| 접수 상태 | Open · reviewer `jangster77` |

## 변경과 검토 범위

굴림체에 없는 음절을 문서에 공급된 글꼴에서 그리는지 확인한다. 원 PR이 지정한 네 쪽의 글자 및 잉크 영역을 대조한다.

## 검증 입력과 증적

195쪽 원본은 한컴 2020 Hancom PDF Print와 대조한다. 공개 글꼴만 공급하는 원 PR 조건도 따로 재현한다.

## Linux 및 macOS 실행


같은 통합 후보의 Linux 빌드로 Fontconfig를 격리하고 저장소 공개 글꼴을 공급했다. 보고서 195쪽의 171·174·193·195쪽 한글 본문 잉크를 확인하는 독립 테스트 1건이 통과했다. macOS의 최소 글꼴 환경에서도 동일 모듈의 해당 OS 대조를 통과했다. Linux 후보의 171–195쪽은 25쪽 모두 100.00%였다. 171·174·193·195쪽의 지정 한글 글자에 각각 115·184·214·159개 어두운 픽셀이 있었다.

## 검증 자료 링크

[통합 검증 요약](../assets/seo_rii_9599_9832_20261204/README.md) · [Linux 오프라인 Native 부록 25쪽 TSV](../assets/seo_rii_9599_9832_20261204/pr9823/appendix-offline-candidate.tsv) · [한글 잉크](../assets/seo_rii_9599_9832_20261204/pr9823/word-probes.json) · [195쪽 review](../assets/seo_rii_9599_9832_20261204/pr9823/appendix-195/review_195.png) · [overlay](../assets/seo_rii_9599_9832_20261204/pr9823/appendix-195/overlay_195.png)

[공통 보호 문서 4,046쪽 결과](../assets/seo_rii_9599_9832_20261204/protection/protection-validation.json)

## Merge 후 contributor PR comment 계획

통합 후보 검증 결과, 대상 페이지의 증적, 최종 병합 SHA와 CI 링크를 원 PR에 기록한다.
