# PR #10624 리뷰 — 원 PR 4건과 14차 이슈 11건 통합

## 최종 판정

**메인터너 보정 후 수용 가능 — 14차 조판·편집 개선 범위의 로컬 검증 및 코드 head CI 완료.** 기존 source head의 주장 범위 및 11개 이슈의 개선 사항을 검증했다. 현재 문서-only trailing head의 CI와 병합 상태 확인이 남았다.

## 접수 및 범위

- 통합 [#10624](https://github.com/edwardkim/rhwp/pull/10624), base `2e6d839302f6eb1502a0c7c8dacbc25c6276256e`, 코드 head `9f662842e91a7e5fc34e3fa2f14576734cf05b2d`, 실제 빌드 제품 SHA `4dc364405a38aa9b0a6451b8b617493c5e807e0e`.
- 원 PR [#10610](pr_10610_review.md), [#10611](pr_10611_review.md), [#10619](pr_10619_review.md)는 승인, [#10617](pr_10617_review.md)은 한컴 2024 공식 기준 PDF 보완 후 수용 가능. [체리픽 SHA 및 원 head 대조](../assets/issues-oldest-batch14-20261221/source-claim-comparison.json).
- 개선 이슈 #10130·#10147·#10148·#10153·#10154·#10161·#10192·#10243·#10380·#10383, 추가 요청 #10620. GitHub 한도에 따라 기존 10건은 Development에 직접 연결했고 추가 1건을 포함해 각 이슈를 본문에 Closes로 명시했다. `devel` 병합 후 실제 완료 댓글 및 종료를 확인한다.
- #10221은 정확한 재현 원본을 확보하지 못해 이번 범위에서 제외했다. #10192는 rhwp 이름별 캡션 필드 접근과 저장·재열기를 직접 검증했고 한컴 COM 리스트 번호 대조에서는 문서 열기 응답을 받지 못했다.

## 로컬 검증

[전체 분석 및 증적](../assets/issues-oldest-batch14-20261221/README.md) · [검증 기록](../assets/issues-oldest-batch14-20261221/validation.json).

- 원 PR 및 이슈 직접 Native·fresh WASM 각각 22개 비교 45쪽, 최저 98.08% / 98.10%, 98% 미만 0쪽. 동일 조건 원 head 대비 하락 0쪽, 재측정 PNG 19장 동일.
- 보호문서 각각 24종 2,632쪽, 총 5,264쪽 공식 하락·상승 0쪽. [전쪽 결과](../assets/issues-oldest-batch14-20261221/protected-validation.json).
- 최소 글꼴 환경 nextest 15,772건 실행 후 이전 수식 기대 표현 5건을 보강, 영향 suite 1,269건 전체 재실행 통과. Native Skia 라이브러리 4,037건, CI 대응 21모듈 220건, Studio 3,004건 통과.
- release build, release lib 3,980건, Clippy, doc test 8건, fmt, manifest, unit tier, TypeScript, 호스트 fresh WASM 통과. [실제 Studio 편집](../assets/issues-oldest-batch14-20261221/10620/final-browser-validation.json)과 [독립 표 이동](../assets/issues-oldest-batch14-20261221/10130/final-browser-validation.json)도 확인했다.

## 코드 head GitHub Actions

[CI](https://github.com/edwardkim/rhwp/actions/runs/50824097162) · [Canvas visual diff](https://github.com/edwardkim/rhwp/actions/runs/50824096977) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50824097004) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50829074082). 2026-12-22 00:03 KST 기준 성공 34개·조건부 생략 7개·실패 및 대기 0개, CLEAN/MERGEABLE. [전체 CI 결과](../assets/issues-oldest-batch14-20261221/code-ci.json).

## 후속처리

이번 PR의 개별 리뷰 및 각 계획에 기록한 대표 review/overlay PNG의 최종 병합 SHA를 확인한 뒤 원 PR 4건에 한국어 검토 댓글과 증적을 게시하고 종료한다. 해결 이슈 11건의 분석·직접 검증 증적 및 CI를 댓글로 남기고 종료 상태를 확인한다. `post_merge.md`에 따라 devel을 동기화하고 소유한 원격·로컬 브랜치 및 검토 산출물을 정리한다.
