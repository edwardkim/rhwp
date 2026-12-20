# PR #10561 검토 — 오래된 이슈 제9차 및 원 기여 2건 통합

[통합 PR #10561](https://github.com/edwardkim/rhwp/pull/10561). 기준 devel `98bac0608836f49db8719ac246f0b80b17f98f6c`, 검증한 product source `915dd7e6b91fe859ee3bf37c3851a15056c190a2`, 코드 PR head `67e346a04eb229832877c1a253abd5f9d01301d7`.

## 개별 판정

- #9151, #9169, #9192, #9226, #9247, #9248, #9309, #9360, #9361, #9404의 원인 재현과 코드 보정을 완료했다. [개별 분석](../assets/issues-oldest-batch09-20261220/analysis.md).
- 원 PR [#10553](pr_10553_review.md) 및 [#10554](pr_10554_review.md) 승인. 원 PR을 검토한 head와 source 적용 범위가 동일하다. 두 원 기여에 별도 메인터너 보정은 필요하지 않았다.
- #8381, #9249, #9429의 기존 해결 사실은 기준판 직접 확인과 증거 댓글로 종료했다. 제9차 개선 10건에 포함하지 않는다. #8234는 데스크톱 한컴에서도 동일한 현상으로 재현되어 개선 근거 부족으로 제외했다.

## 최종 로컬 검증

- 최소 글꼴 전체 회귀 15,649건 통과, 43건 skip, 실패 0. Native Skia 4,262건 실제 통과. 10개 문서 보안 검사 6건, Studio 단위 3,000건, 메모 실제 브라우저 E2E 2종, TypeScript, fmt/native/wasm/workspace Clippy, workspace 빌드, manifest·unit-tier 통과. [최종 로컬 검증](../assets/issues-oldest-batch09-20261220/local-validation.json).
- 정본 보호 Native 및 fresh WASM 각 24종 2,632쪽, 합계 5,264쪽. 상승·하락·누락·실행 실패 0. R16의 최종 변경 범위와 보호군의 차트 inventory를 대조해 앞선 유효 측정을 재사용했다. [Native TSV](../assets/issues-oldest-batch09-20261220/protected/native-pages.tsv) · [WASM TSV](../assets/issues-oldest-batch09-20261220/protected/wasm-pages.tsv) · [공개 글꼴 검사](../assets/issues-oldest-batch09-20261220/protected/contributor-gate.json).
- MASC 차트 직접 재현 4종 Native/fresh WASM 모두 99% 이상. #9169 두 쪽 99.88/100%, #9192 두 쪽 및 #9226 세 쪽 양쪽 backend 모두 100%, 원 PR #10553의 양쪽 backend 전쪽 52쪽 공식값 동일. 별도 ZIP/OLE 저장 계약용 합성 차트의 96dpi Print 격자선 소실에 의한 raw 95.69/95.70%는 [독립 PDF 래스터 증거](../assets/issues-oldest-batch09-20261220/9151/analysis.md)에 명시했다.
- 최초 R15 전체 회귀의 HSL 색상 회귀 1건은 원인과 범위를 보정하고 R16에서 같은 회귀의 통과·직접 재현 이미지 동일성을 확인했다. [분석](../assets/issues-oldest-batch09-20261220/9151/palette-regression-cause.md).

## 최종 CI 판정

코드 head의 검사 40개 중 성공 34개(정책 포함), 생략 6개, 실패 0개. `CLEAN/MERGEABLE` 확인. [CI](https://github.com/edwardkim/rhwp/actions/runs/50589280834) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/50589280815) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50589280827) · [Adapter](https://github.com/edwardkim/rhwp/actions/runs/50589280843) · [Proptest](https://github.com/edwardkim/rhwp/actions/runs/50589280822) · [정책](https://github.com/edwardkim/rhwp/actions/runs/50591491785). [정확 head 검증 결과](../assets/issues-oldest-batch09-20261220/code-ci.json). 초기 정책 advisory startup event는 worker가 배정되지 않았고 재실행 불가였으나, 이후 완료 이벤트의 독립 정책 판정이 성공했다.

**최종 판정: 승인.** 두 원 PR도 각각 승인했다.

## 병합 및 후속 처리

CI 확인 후 문서-only trailing commit으로 이 기록과 최신 오늘할일을 반영하고 후행 head CI·mergeability를 확인한다. 원 PR 두 건은 지정 리뷰어의 실제 Comment 리뷰 및 남은 요청 정리 후 종료한다. 10건과 두 원 PR의 연결 이슈에는 병합 SHA에 고정한 증적 및 해결 근거를 게시한다.
