# PR #10268 검토 — 수식 노드의 SVG와 배치 상자 공유

## 최종 판정

**메인터너 보정 후 수용 가능 — #10177 해결 범위의 로컬 검증 완료.**

원 커밋을 그대로 병합하면 관계 화살표 검사가 컴파일되지 않는다. 공개 필드 변경을 수용한 뒤 [보완 계획](pr_10268_review_impl.md)에 따라 수정했다. [두 PR의 검증 결과](../assets/turbobit-10268-10278/README.md)를 함께 확인한다.

## 접수 정보

- [#10268](https://github.com/edwardkim/rhwp/pull/10268) · turbobit · Open · devel 대상 · 리뷰어 edwardkim 지정 확인
- [#10177](https://github.com/edwardkim/rhwp/issues/10177) 성능 개선의 후속이다. 이슈 전체를 종료하지 않는다.
- 원 커밋 `738c710f250fd1cc6ea48b894a534c084cba8d5a`의 [필수 검사](https://github.com/edwardkim/rhwp/actions/runs/49096431726/job/151035642636)가 성공했다. GitHub에서 병합 충돌은 없었다. 원 PR에는 자동 CI 요약이 게시돼 있었고 승인 리뷰는 없었다.
- 최초 기준 `4c254ee93fe4cd28c96742464eab5288fca3aaaa`에 이 PR만 합친 트리는 `386cb188792423469696e49d09d585518225d6d2`이다. 두 원 커밋을 순서대로 병합해 보존했다.
- 제품 검증 커밋은 `85112ea2ed33786438d1e248cacc5432ab93e9ba`, 검사와 실측 주석까지 포함한 커밋은 `5f358fd4f0e79ad2f0a15bbe9ebb889024c89ba2`다. 최신 기준 `ea761a992105d61f8c4f0fd513a65d6666f5dff2`를 합친 `6fdd8ce2a1fc4293b121f5ca2cc6f0ee6826dac4`에서 다시 확인했다. 원격 통합 PR은 이 검토와 별도로 새 커밋의 CI와 셀프 리뷰를 거친다.

## 변경과 보완 근거

[수식 캐시](../../../src/renderer/equation/mod.rs)의 `PaintParts`가 SVG 문자열과 배치 상자를 소유하고 [렌더 트리](../../../src/renderer/render_tree.rs)의 `EquationNode`가 같은 할당을 공유한다. 미주를 다시 배치할 때 보관한 렌더 노드들을 복제해도 수식 전체를 매번 복사하지 않는다. 문단 선택, 글줄 높이, 잉크 영역, 쪽 이월 조건은 바꾸지 않았다.

한컴 2024 [인쇄 흐름](../../../src/paint/equation_print_frame.rs)에서는 모든 수식에 `publish_original_hft_print_line`이 호출된다. 원 PR의 `Arc::make_mut`이 구형 HFT 한 줄인지 읽기 전에 상자를 분리했다. 먼저 공유 참조로 한 줄과 논리 프레임을 확인하도록 고쳤다. 조정이 필요한 수식만 상자를 분리하고 기존 기준선 계산과 SVG 재발행을 함께 수행한다. 출력 좌표 규칙을 유지했다.

## 호환성과 회귀 검사

| 대조 항목 | 기존 결과 | 보완 후 |
| --- | --- | --- |
| 외부 Rust 코드가 두 필드를 `(String, LayoutBox)`로 이동 | v0.9.2의 소유 타입을 그대로 요구하면 원 PR에서 E0308 두 건 | [이전 안내](../../../CHANGELOG.md)에 따른 생성·참조·수정·소유 값 추출 통과 |
| 두 필드를 `(&str, &LayoutBox)`로 읽기 | 기준과 원 PR 모두 통과 | 통과 |
| [#10260](https://github.com/edwardkim/rhwp/pull/10260)에서 추가한 확대 화살표 검사 | #10277이 들어간 기준에 원 PR을 합치면 두 필드에서 E0308 | [검사](../../../tests/cases/issue_10138_font_glyph_source_fallback.rs)의 두 생성 인수만 새 타입으로 바꿨다. 기존 단언을 유지했다. |
| [인쇄 단계의 공유 검사](../../../tests/cases/issue_10177_equation_paint_sharing.rs) | 같은 SVG를 유지한 제곱근 수식에서 배치 상자의 포인터가 달라졌다. 기존 두 검사는 통과했다. | 같은 수식과 전체 문서에서 공유·편집 분리·인쇄 공유 3건 모두 통과 |
| 10월 교육 HWPX 수식 1,535개 | 18쪽을 차례로 조판해 쪽별 수식 배열을 JSON으로 직렬화했다. | 기준과 크기 8,323,590바이트 및 [SHA-256](../assets/turbobit-10268-10278/binaries.tsv) 일치 |

외부 Rust 호출부는 재컴파일할 때 소유 타입 사용법을 바꿔야 한다. 메인테이너가 이 API 변경을 명시적으로 수용했다. 기존 조판 차이는 이 두 PR에 한해 수용했다.

## 수용 범위

목표 318행과 보호 5,264행에서 최신 devel의 같은 쪽과 측정값·출력 PNG가 모두 같았다. 목표 98% 미달 28행과 보호 하한 미달 457행, 농업직업교육 보고서 한 종의 진단용 대체 글꼴 조건은 이 통합에 한해 수용했다. 2022년 9월 교육 HWPX의 7개 쪽은 두 렌더러 모두 90% 미만이다. 20쪽의 23번·27번 위치 차이가 남는다. 기존 조판 문제를 해결한 것으로 처리하지 않으며 정본과 글꼴 허용 목록은 유지한다.

## Merge 후 contributor PR comment 계획

지정 리뷰어가 기여에 감사하고 원 head와 통합 PR, 실제 병합 SHA와 포함 여부, 해당 CI 결과, [공동 검증 기록](../assets/turbobit-10268-10278/README.md)을 연결한다. 수식의 SVG와 배치 상자 공유로 줄어든 비용, 공개 필드 변경 수용과 이전 방법, 최근 화살표 검사의 타입 적응과 인쇄 시 복제 시점 보완을 구분해 알린다. 보완 커밋 `85112ea2ed`와 공유 검사 `5f358fd4f0`을 연결한다. 미주 성능 관련 [상위 이슈](https://github.com/edwardkim/rhwp/issues/10177)는 계속 열어 둔다.

[Visual Sweep 판독 방법](../../manual/verification/visual_sweep_guide.md#github-merge-comment)과 함께 같은 입력의 [전체 측정값](../assets/turbobit-10268-10278/targets.tsv)과 [그림별 보조값](../assets/turbobit-10268-10278/panels.tsv)을 제공한다. 아래 쪽의 양쪽 출력을 병합 커밋의 그림으로 첨부한다. 수식과 첨자·화살표 형태 유지, 기존 인쇄 차이의 위치와 이번 수용 범위를 설명한다.

| 대상 | 쪽 | Native | 브라우저 | 90% 미만 쪽수 |
| --- | ---: | ---: | ---: | ---: |
| oct-2022-hwpx | 11 | [98.10%](../assets/turbobit-10268-10278/oct-2022-hwpx-11-native.png) | [97.87%](../assets/turbobit-10268-10278/oct-2022-hwpx-11-wasm.png) | 0/18 |
| nov-2022-hwp | 18 | [98.68%](../assets/turbobit-10268-10278/nov-2022-hwp-18-native.png) | [98.75%](../assets/turbobit-10268-10278/nov-2022-hwp-18-wasm.png) | 0/21 |
| sep-2022-hwpx | 20 | [50.96%](../assets/turbobit-10268-10278/sep-2022-hwpx-20-native.png) | [51.17%](../assets/turbobit-10268-10278/sep-2022-hwpx-20-wasm.png) | 7/23 |
| sep-2024-gap-hwp | 21 | [96.71%](../assets/turbobit-10268-10278/sep-2024-gap-hwp-21-native.png) | [95.44%](../assets/turbobit-10268-10278/sep-2024-gap-hwp-21-wasm.png) | 0/24 |
