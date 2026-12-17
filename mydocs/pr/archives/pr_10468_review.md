# PR #10468 검토 — 원 PR 3건 통합 및 WASM 빌드 도구 갱신

## 최종 판정

**메인터너 보정 후 승인**

- [#10459](pr_10459_review.md): 첫 기여자의 Studio 단축키·표 삭제 수정, 모달 저장 기본 동작 누수 메인터너 보정 후 승인.
- [#10463](pr_10463_review.md): Direct PDF 호환 세대 진단 승인.
- [#10467](pr_10467_review.md): 536·613 보고서 저장 표 및 GIF 조판 개선 승인.
- 제품 검증 코드 `a6dd19aed87c4322ce67fe5c2d5e850e107abde5`, 정확한 CI head `e7897a4bc6f6ca78eea7759451cfe1846ad2a2ef`. 병합 SHA `ed4073b2cd188abaa9ef87edeceb61fdfe2e246d`.
- [공통 검증·증적](../assets/integration_20261217_10459_10467/README.md). 최소 글꼴 전체 회귀 15,440건, Native Skia 4,257건 통과. 보호 5,264행에서 하락·누락 0, 원 #10467과 동일 조건 Native·WASM 전체 484쪽 PNG 픽셀 동일. Studio 2,981건 및 실제 E2E 2개 통과.
- [CI](https://github.com/edwardkim/rhwp/actions/runs/50037133584) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/50037133216) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50037133580) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/50037133370) · [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/50037133547) · [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/50037133205) 성공. 초기 CI Impact Policy Controller 기록은 startup_failure였으며 해당 head의 [최종 CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50041615992)는 SUCCESS다. [실행 기록](../assets/integration_20261217_10459_10467/ci-runs.json) · [필수 체크](../assets/integration_20261217_10459_10467/required-checks.json).
- wasm-pack 0.15.2 및 실제 wasm-opt 130 확인. 전 실행 계측 1173.829초 대비 704.263초. CPU·코드 차이가 존재하므로 관측된 40.0% 단축을 도구 버전만의 효과로 단정하지 않는다. [CI 실측 비교](../assets/integration_20261217_10459_10467/wasm-pack-ci-comparison.json).

CI 실행 정의를 갱신한 통합이므로 옵션 2에 따라 이 검토·종료 계획과 오늘할일을 별도 기록 PR로 반영합니다. 원 PR 종료 리뷰는 각각 해당 검토 문서의 증적 계획을 사용합니다. #10457·#10458·#10461의 해결 범위를 확인하고 #8483에는 두 보고서의 scoped 검증 결과를 연결합니다.

## Duration 게시 확인

[#10468의 갱신 실행](https://github.com/edwardkim/rhwp/actions/runs/50041885678)은 #10469 병합으로 최신 devel이 전진해 게시를 생략했습니다. 최신 devel `9385ce95d7c846e8fe751e0957dfdab6d1cda93d`의 [갱신 실행](https://github.com/edwardkim/rhwp/actions/runs/50042630496)에서 44 target 자료가 성공적으로 게시된 것을 확인했습니다(`2b711eed4abe56622f5a092a013fe63f30a089d6`, published=true). 후속 기록 commit은 해당 devel을 기준으로 충돌 없이 다시 정렬했습니다.
