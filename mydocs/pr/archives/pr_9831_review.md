# PR #9831 검토 — Native 연속 텍스트 런 글꼴 후보 재사용

## 최종 판정

**승인.** 실제 Native Skia의 같은 글꼴 재사용과 다른 스타일·family 전환의 RGBA 출력을 확인했다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자 | [#9831](https://github.com/edwardkim/rhwp/pull/9831) · seo-rii |
| 원 head | `f06b37ba504cb61277efe508284c0e9bea2d2622` |
| 기준 devel | `bf6a2bea11d27b4758e54f4da51176312b469fca` |
| 통합 후보 | `7dc6d1bf70be5c1fe1de8ad514a675d6bafeeae4` |
| 체리픽 | `0876b57fa9e1`, `548e9d5085a6`, `4996088b73a7` |
| 접수 상태 | Open · reviewer `jangster77` |

## 변경과 검토 범위

동일 런의 안전한 재사용과 family·스타일·후보 변경 시 무효화를 검사하고 공개 래스터 경로를 비교한다.

## 검증 입력과 증적

최소 글꼴 환경에서 `issue_536_native_fonts` 8건을 통과했다. 같은 페이지에서 regular·italic·다른 family·regular 순서의 런은 각 face를 독립 렌더한 RGBA와 같다. 원 PR의 Linux 수치는 세 문서의 후보 조회 스레드 시간이며, Mac 통합 검토에서는 실제 출력 보존을 확인했다.

## 검증 자료 링크

[통합 검증 요약](../assets/seo_rii_9599_9832_20261204/README.md)

[공통 보호 문서 4,046쪽 결과](../assets/seo_rii_9599_9832_20261204/protection/protection-validation.json)

## Merge 후 contributor PR comment 계획

통합 후보 검증 결과, 대상 페이지의 증적, 최종 병합 SHA와 CI 링크를 원 PR에 기록한다.
