# PR #10104 검토 — GTK 편집·정부 HWPX·Studio Canvas·CI 개선 8건 통합

## 최종 판정

**메인터너 보정 후 승인 및 병합 완료.**

[통합 PR #10104](https://github.com/edwardkim/rhwp/pull/10104)는 devel `4b1fd7c080c90345c9d8de64bc00a434eb50f53c`을
기준으로 원 커밋 41개를 적용했다. 코드·검증 head는 `d75df9fd8e7039107bf2ca630fcb65993e17ff4c`다.
확정 병합 SHA는 `97f1a4136155afc7be59c2f900671ff66cd6f8e4`이며, 원 PR과 후속 기록은 CI 정의 변경에 적용되는 옵션 2 절차로 처리했다.

| 순서 | 원 PR | 범위 | 검토 |
| --- | --- | --- | --- |
| 1 | [#9580](https://github.com/edwardkim/rhwp/pull/9580) | GTK 편집기·파일 관리자 미리보기 | [메인터너 보정 후 승인](pr_9580_review.md) |
| 2 | [#10069](https://github.com/edwardkim/rhwp/pull/10069) | 정부 기관 공개 HWPX 7건, 99쪽 | [메인터너 보정 후 승인](pr_10069_review.md) |
| 3 | [#10089](https://github.com/edwardkim/rhwp/pull/10089) | Studio 첫 CanvasKit 표시·Canvas2D 전환 | [승인](pr_10089_review.md) |
| 4 | [#10096](https://github.com/edwardkim/rhwp/pull/10096) | Dependabot Rust 의존성 | 통합 잠금 파일·전체 회귀 확인 |
| 5 | [#10097](https://github.com/edwardkim/rhwp/pull/10097) | Dependabot Rust 의존성 | 통합 잠금 파일·전체 회귀 확인 |
| 6 | [#10098](https://github.com/edwardkim/rhwp/pull/10098) | Dependabot Chrome 타입 | Studio 타입·단위 검사 확인 |
| 7 | [#9921](https://github.com/edwardkim/rhwp/pull/9921) | Archive A 공유 캐시 저장 조건 | [승인](pr_9921_review.md) |
| 8 | [#9936](https://github.com/edwardkim/rhwp/pull/9936) | Archive A 검토 PNG 제외 checkout | [승인](pr_9936_review.md) |

## 검증 결과

- macOS 최소 글꼴 release-test 전체 14,817건 통과, 0건 실패, 45건 건너뜀.
  세 경로의 Clippy, 실제 Native Skia 집중 회귀, Studio 단위 2,868건과 Chromium 소비 경계를 확인했다.
- Ubuntu 26.04.1에서 GTK 테스트 20건, HWP·HWPX 반복 저장과 재열기, Sushi 17쪽 문서의 이동과 취소를 확인했다.
- 치유농업 시행계획 34쪽 Native 99.11% → 99.99%, fresh WASM 99.15% → 99.99%.
  다른 98쪽은 동일 Mac에서 비교한 원 PR 증적 코드·devel·후보의 PNG가 일치했다.
- 보호문서 24개 Native·fresh WASM 5,264쪽에서 하락·누락 0쪽.
  농업직업교육 보고서 WASM 211쪽에서 발견한 출력 범위별 차이와 64MiB 캐시 경계는
  [원인 기록](../assets/integration_20261208_gtk_canvas_ci/protected/agri-vocational-wasm/cause.md)에 적었다.
  2px 실루엣 불일치 픽셀은 양쪽 76개다. 내용 합집합은 단독 48,872px, 묶음 49,220px이므로
  `100 × (1 − 76 / 합집합 픽셀)`의 두 자리 반올림이 99.84%, 99.85%로 갈린다.
  같은 실행 범위에서 devel과 후보 출력이 일치해 정본값 99.84%를 유지했다.
- 최신 head의 [CI](https://github.com/edwardkim/rhwp/actions/runs/48114213722)와
  [코드 CI 판정 기록](../assets/integration_20261208_gtk_canvas_ci/code-ci.json)을 고정했다.

## 후속 처리

- 병합 범위에 포함된 원 PR의 개별 검토·증적과 종료를 확인한다.
- [#9912](https://github.com/edwardkim/rhwp/issues/9912)와 [#9934](https://github.com/edwardkim/rhwp/issues/9934)는 해당 변경으로 완료 범위를 확인한다.
- [#8701](https://github.com/edwardkim/rhwp/issues/8701)은 GTK 변경에서 참조했다.
