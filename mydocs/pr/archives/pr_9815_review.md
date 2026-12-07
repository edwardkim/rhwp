# PR #9815 검토 — Native Skia 티베트어·미얀마어 결합 문자

## 최종 판정

**승인.** Native Skia 공개 경로에서 두 공개 글꼴의 결합 문자와 공백을 검증했다. 통합 PR은 공통 검증과 최신 head CI를 마친 뒤 병합한다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자 | [#9815](https://github.com/edwardkim/rhwp/pull/9815) · seo-rii |
| 원 head | `6932e153070cbd559b67c9263fc889a7b6b88a3b` |
| 기준 devel | `bf6a2bea11d27b4758e54f4da51176312b469fca` |
| 통합 후보 | `7dc6d1bf70be5c1fe1de8ad514a675d6bafeeae4` |
| 체리픽 | `dd6dc2f00ccb`, `6d1272b03ef7` |
| 접수 상태 | Open · reviewer `jangster77` |

## 변경과 검토 범위

문자 결합과 공백을 포함한 연속 표본의 글리프 선택 및 래스터 출력을 살핀다.

## 검증 입력과 증적

표본 글꼴과 글리프 배치의 독립 대조 근거를 연결한다.

## 공개 HWPX와 실제 Skia

`tests/fixtures/native_stacked_scripts/`의 Tibetan·Myanmar HWPX와 OFL 부분집합을 사용했다. Native Skia `native_skia_public_paint_contract` 12건이 통과했다. 단독 글자·겹자음·모음 결합, 공백을 사이에 둔 연속 표본을 실제 RGB 출력에서 검사했다. 원 PR은 독립 HarfBuzz/FreeType 잉크 마스크도 제시했다. 한컴 Print 일치율은 이 검사의 판정값으로 사용하지 않았다.

## 검증 자료 링크

[통합 검증 요약](../assets/seo_rii_9599_9832_20261204/README.md)

[공통 보호 문서 4,046쪽 결과](../assets/seo_rii_9599_9832_20261204/protection/protection-validation.json)

## Merge 후 contributor PR comment 계획

통합 후보 검증 결과, 대상 페이지의 증적, 최종 병합 SHA와 CI 링크를 원 PR에 기록한다.
