# PR #9939 검토 — CanvasKit 인쇄용 비트맵 재사용

## 최종 판정

**승인.** 원 PR의 변경 범위를 최종 통합 후보에서 확인했다.

## 접수 정보

- 원 PR [#9939](https://github.com/edwardkim/rhwp/pull/9939), seo-rii, `devel`, 원 head `6fae34e9bae9b373e096e8724d1d518751cfc948`
- 검토 후보 `a30f253552a672f3636ba2175fa358de1ae96658`, 적용 기준 `dba57115b5b7254568ffc24204db9a90e586e28d`, 지정 리뷰어 `jangster77`
- [#8701](https://github.com/edwardkim/rhwp/issues/8701) 참조

## 변경과 검토 범위

Print·HighQuality에서 축소 이미지를 준비할 때 원본 수명, 배치, 변환, 출력 프로필 및 종이 격자가 같으면 이미 준비한 비트맵을 재사용한다. 불투명도 적용 시점, LRU의 최대 32개·32MiB 보존 한도, 원본 축출과 문서 초기화 뒤 리소스 해제를 확인했다.

## 검증 입력과 결과

같은 Chrome·같은 WASM으로 CanvasKit 재생 코드를 분리해 비교했다. 10회 그릴 때 디코딩이 **11→2회**로 줄고 캐시 적중은 9회였다. 위치·격자·배율·프로필·원본·불투명도 변경을 포함한 7개 조건의 RGBA가 같았다. 최종 fresh WASM에서도 실제 Chrome 재생을 확인했다. Studio 단위 검사 2,854건이 통과했다. [브라우저 계측](../assets/integration_9930_editing_render_20261206/9939-bitmap-cache/canvas-observation.json) · [실제 CanvasKit PNG](../assets/integration_9930_editing_render_20261206/9939-bitmap-cache/raw-001.png)

[통합 검증·보호문서 집계](../assets/integration_9930_editing_render_20261206/README.md)

## Merge 후 contributor PR comment 계획

동일 WASM을 사용한 비교와 최종 WASM으로 실행한 CanvasKit 회귀를 설명한다. 원 PR의 축소 이미지 시험에서 직접 생성한 PNG, 해당 계측과 통합 PR을 연결한다.
