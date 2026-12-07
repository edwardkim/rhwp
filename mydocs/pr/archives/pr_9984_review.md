# PR #9984 통합 검토 — ArcSolver·seo-rii 16건

## 최종 판정

**메인터너 보정 후 수용 가능** — 편집·출력·클라이언트 동작의 로컬 검증 완료. 원 PR 16건의 커밋 23개를 충돌 없이 적용했습니다. 병렬 실행 때 실패할 수 있었던 Direct PDF 관련 테스트의 임시 경로를 보정했습니다.

- 검토 대상 [#9984](https://github.com/edwardkim/rhwp/pull/9984), 적용 기준 `devel` `2132bb25ff9336b481d871bef63be54b1f0be797`
- 제품 검증 `a7e4efed824a0649f6bac0c2d3b7d5390bb2d2d1`, 테스트 보정 `f17f867750f12784723281399e2cea8ab5903ba8`
- 제출 head `166246e8dd92a18ff29345859add1963fbd5d254`에서 Full CI와 필수 검사가 성공했습니다. [Full CI](https://github.com/edwardkim/rhwp/actions/runs/47686787976) · [검사별 결과](../assets/arcsolver_seo_rii_20261207/code-ci.json)
- 검토 기록을 추가한 head의 CI와 병합 조건을 확인한 뒤 병합·후속 처리합니다.

## 검증 결과

- macOS 최소 글꼴 환경의 전체 회귀 14,667건 통과, 45건 건너뜀, 실패 0건. Native Skia 라이브러리 4,035건과 CI 21모듈 211건을 통과했습니다.
- Native와 fresh WASM 보호문서 4,046쪽에서 하락한 쪽은 0개입니다. 일반 기여자 보호 8조건 통과와 편람 HWPX Native 383쪽 통과를 확인했습니다.
- #9964의 Chrome CanvasKit Print 해치 1쪽은 98.92%에서 98.99%로 올랐고 원 PR의 실제 출력과 바이트가 같습니다. #9966은 같은 Mac에서 원 PR head·devel·후보의 Native와 fresh WASM 각 66쪽이 모두 일치했습니다.
- Studio TypeScript·빌드·단위·실제 Chrome, Flutter 529건, WinUI .NET 10 x64 및 픽셀·Delete·저장 이력을 확인했습니다. Flutter의 GPU 경로는 위젯과 프로토콜로 확인했습니다.
- PDF 페인트 회귀에서 두 테스트가 같은 임시 경로를 사용해 실패하는 상황을 재현했습니다. 메인터너 보정으로 실행마다 디렉터리를 구분했고, 해당 4건을 7차례 실행한 뒤 전체 회귀를 통과했습니다. [보정 근거](../assets/arcsolver_seo_rii_20261207/claims/pdf-paint-test-collision.json)

[통합 검증·증적](../assets/arcsolver_seo_rii_20261207/README.md)

## 원 PR 개별 판정

[[#9950]](pr_9950_review.md) · [[#9951]](pr_9951_review.md) · [[#9952]](pr_9952_review.md) · [[#9953]](pr_9953_review.md) · [[#9957]](pr_9957_review.md) · [[#9958]](pr_9958_review.md) · [[#9959]](pr_9959_review.md) · [[#9963]](pr_9963_review.md) · [[#9964]](pr_9964_review.md) · [[#9966]](pr_9966_review.md) · [[#9967]](pr_9967_review.md) · [[#9969]](pr_9969_review.md) · [[#9970]](pr_9970_review.md) · [[#9972]](pr_9972_review.md) · [[#9973]](pr_9973_review.md) · [[#9974]](pr_9974_review.md)

기존 플랫폼 앱 범위 논의 중인 [#9580](https://github.com/edwardkim/rhwp/pull/9580)·[#9598](https://github.com/edwardkim/rhwp/pull/9598)·[#9599](https://github.com/edwardkim/rhwp/pull/9599)는 보류 상태를 유지했습니다.

## 후속 처리 대상

병합 뒤 원 PR 16건에 검토 결과를 게시하고 리뷰 요청을 정리합니다. [#9944](https://github.com/edwardkim/rhwp/issues/9944)·[#9945](https://github.com/edwardkim/rhwp/issues/9945)·[#9948](https://github.com/edwardkim/rhwp/issues/9948)·[#9954](https://github.com/edwardkim/rhwp/issues/9954)·[#9955](https://github.com/edwardkim/rhwp/issues/9955)의 종료를 확인합니다. [#8701](https://github.com/edwardkim/rhwp/issues/8701)·[#3315](https://github.com/edwardkim/rhwp/issues/3315)는 참조합니다.
