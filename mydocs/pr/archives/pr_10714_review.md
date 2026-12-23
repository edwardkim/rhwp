# PR #10714 셀프 리뷰 — 표준 WASM·Native CLI 빌드 산출물 공유와 재사용

- 작성자 jangster77. **승인**. [PR #10714](https://github.com/edwardkim/rhwp/pull/10714), [이슈 #10712](https://github.com/edwardkim/rhwp/issues/10712).
- code head `89c68af935289b2fcd1087a08a2b7cf744d93c28`, 실제 CI merge checkout `c1ffd7ac60c865e15c5e7dba4efafb69248bd479`, 병합 SHA `0d63fd44d16d7977f59ab03b18a85774f50af4d9`.
- CI 실행·제품 재사용 정책 변경에 따른 옵션 2 후속 기록이다.

## 변경과 검증

#10711에서 Render Diff의 standard release WASM과 Frontend의 동일 입력 WASM을 따로 컴파일했다. #10714는 신뢰 branch의 동일 컴파일 입력·runner·도구 제품을 복원하고, cold PR에서 같은 합성 checkout의 성공한 Frontend artifact를 공유한다. Native CLI를 먼저 준비하고, 공유 실패 시 자체 빌드를 실행한다. release 프로필과 배포 과정은 유지했다.

- 로컬 Python workflow 계약 302개, 제품 재사용 10개, 배포 WASM 9개, Node CI·Frontend 계약 137개 및 actionlint 성공.
- [코드 CI](https://github.com/edwardkim/rhwp/actions/runs/51356978428) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/51356978167) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51356978323) · [Adapter](https://github.com/edwardkim/rhwp/actions/runs/51356978174) · [Proptest](https://github.com/edwardkim/rhwp/actions/runs/51356977899) · [정책](https://github.com/edwardkim/rhwp/actions/runs/51362845467) 성공. [전체 check receipt](../assets/pr10714_render_build_reuse_20261224/code-ci.json).
- 실제 Frontend가 생성한 표준 WASM [공유 receipt](../assets/pr10714_render_build_reuse_20261224/cold-shared-receipt.json)와 [Render 소비 receipt](../assets/pr10714_render_build_reuse_20261224/cold-render-build.json)에서 생산·소비 checkout SHA 일치와 `same-pr-ci-artifact` 확인. 두 제품의 JS `c933b48a4d48d422388873e349fea34c64889f9d3671495afe5ebf0792526184`, WASM `8b855ff812a5e5beeed87853ff43a3e3df176761724c73057de8fb5e00215c21`는 #10711의 제품과 동일하다.
- [Render Diff 검증 증적](../assets/pr10714_render_build_reuse_20261224/cold-render-evidence.json)은 Canvas 3/3쪽, 직접 PDF 3/3쪽, 브라우저↔호환 PDF 참고 경고 0/4쪽, CanvasKit 8/8개, 브라우저 응답 22건 일치를 기록한다. Frontend package gates도 성공했다. 동일한 자동 검사 성공 조건을 유지했다.

## Cold 실행 실측

| 항목 | #10711 | #10714 |
| --- | ---: | ---: |
| Render Diff 전체 job | 23분 10초 | 21분 42초 |
| Render Diff WASM 단계 | 별도 빌드 13분 46초 | 공유 artifact 대기·검증 11분 54초 |
| Native CLI 빌드 | 2분 38초 | 2분 25초 |
| Frontend 표준 WASM 빌드 | 12분 55초 | 13분 46초 |

[기존 Render Diff](../assets/pr10714_render_build_reuse_20261224/original-render-timing.json) · [기존 Frontend](../assets/pr10714_render_build_reuse_20261224/original-frontend-timing.json) · [개선 Render Diff](../assets/pr10714_render_build_reuse_20261224/cold-render-timing.json) · [개선 Frontend](../assets/pr10714_render_build_reuse_20261224/cold-frontend-timing.json).

중복 최적화 WASM 컴파일을 제거했고 실제 Render Diff 전체 시간은 이번 실행에서 1분 28초 단축됐다. 대기 시간도 runner wall time에 속하므로 별도 빌드 전체 시간을 runner 사용 시간 절감으로 계산하지 않는다. VM·캐시 조건이 다른 두 실행의 관측값이다.

## 원 PR head 갱신 확인

병합 직후 #10713과 #10708의 Update branch 요청을 실행했다. 두 head에 `0d63fd44d16d7977f59ab03b18a85774f50af4d9`가 부모로 포함되며 두 workflow와 제품 재사용 helper는 devel과 동일하다.

| PR | 갱신 전 | 갱신 후 | Build & Test |
| --- | --- | --- | --- |
| #10713 | `420fc1e084` | `38d0bdba65` | [성공](https://github.com/edwardkim/rhwp/actions/runs/51363134593) |
| #10708 | `5610369c86` | `d5ffce2fab` | [성공](https://github.com/edwardkim/rhwp/actions/runs/51363142306) |

두 CI는 `MERGE_TREE_VERIFIED: true`, `current-base-merge-tree-match`, `FAST_PASS: true`로 이전 녹색 검증을 재사용했다. 이 두 PR에서 추가 WASM 빌드나 새 조판 검증이 실행된 것으로 판정하지 않는다. 원 PR은 열린 상태로 유지했다.

[#10714 duration 데이터 게시](https://github.com/edwardkim/rhwp/actions/runs/51362998625) 성공 및 실제 게시 `published:true`를 확인했다.

## 신뢰 branch 제품 cache 실측

#10714 병합 SHA `0d63fd44d16d7977f59ab03b18a85774f50af4d9`에서 [fresh seed](https://github.com/edwardkim/rhwp/actions/runs/51363256857)와 [warm-cache 검증](https://github.com/edwardkim/rhwp/actions/runs/51368256556)을 순서대로 실행했다. 두 신뢰 제품 key가 `refs/heads/devel`에 저장됐고 warm 실행에서 각각 정확히 복원됐다.

| 항목 | Fresh seed | Warm cache |
| --- | ---: | ---: |
| Render Diff 전체 job | 22분 18초 | **9분 16초** |
| WASM 제품 준비 | 새 standard release 빌드 | 3초 다운로드, 1초 미만 검증·복원 |
| Native CLI 제품 준비 | 새 CLI 빌드 | 4초 다운로드, 3초 검증·복원 |

동일 source의 전체 job 기준 13분 2초(58.4%) 단축이다. Checkout·기존 Cargo 의존성 cache·실제 비교 등은 유지했다. 생산·소비의 JS/WASM/Native 실행 파일 SHA-256이 모두 같으며 Canvas 3/3, 직접 PDF 3/3, 브라우저↔호환 PDF 참고 경고 0/4, CanvasKit readiness 8/8, 브라우저 WASM 응답 해시 18건 일치가 두 실행에서 동일하다.

- [fresh receipt](../assets/pr10714_render_build_reuse_20261224/seed-render-build.json) · [fresh 검증](../assets/pr10714_render_build_reuse_20261224/seed-render-evidence.json) · [fresh timing](../assets/pr10714_render_build_reuse_20261224/seed-render-timing.json)
- [신뢰 캐시 저장 기록](../assets/pr10714_render_build_reuse_20261224/trusted-cache-seed.json) · [warm WASM receipt](../assets/pr10714_render_build_reuse_20261224/warm-render-build.json) · [warm Native receipt](../assets/pr10714_render_build_reuse_20261224/warm-native-reuse.json) · [warm 검증](../assets/pr10714_render_build_reuse_20261224/warm-render-evidence.json) · [warm timing](../assets/pr10714_render_build_reuse_20261224/warm-render-timing.json)

## 갱신 PR 상태

- #10708의 [업데이트된 CI](../assets/pr10714_render_build_reuse_20261224/pr-10708-updated-ci.json)는 모든 검사 및 정책 성공, CLEAN이다. 원래 실패했던 head 이후 작성자가 새 커밋을 제출했고 그 녹색 CI를 최신 base의 Fast Pass로 확인했다.
- #10713의 [업데이트된 CI](../assets/pr10714_render_build_reuse_20261224/pr-10713-updated-ci.json)는 Build & Test 성공 및 새 head의 Python·JS/TS·Actions CodeQL 성공을 기록했다. 기록 시점 Rust CodeQL 분석과 최종 정책이 진행 중이다. 원 PR의 최종 승인 또는 병합은 이번 변경 범위에 포함하지 않았다.
