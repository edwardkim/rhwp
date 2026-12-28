# PR #11043 검토 — libc 0.2.191 → 0.2.192

## 최종 판정

**메인터너 보정 후 수용 가능** — 원 PR에서 발생한 네 표본의 글꼴 준비 실패를 재현했다. 함초롬바탕 요청을 원본 커밋으로 고정하고 실제 요청을 기록하는 통합 후보에서 브라우저와 Native 검증이 통과했다. 두 기여를 포함한 [통합 후보](pr_11040_review_impl.md)의 로컬 검증을 마쳤다. 원 PR의 실패 기록은 유지한다. 원격 제출 승인 후 통합 PR의 필수 검사와 정책 감사 성공을 확인하고 셀프 리뷰와 일반 병합을 진행한다.

## 접수 정보

- [#11043](https://github.com/edwardkim/rhwp/pull/11043)은 Dependabot이 `devel`에 제출한 일반 PR이다. 리뷰어는 `edwardkim`이고 라벨은 `dependencies`, `rust`이다. 닫을 연결 이슈는 없다.
- 원 커밋 `d0527acfce6b18a7fa1928d53b1f51b4c1a9650e`, 분기점 `9e96b23e110c27bf0a0144466a42d674bc3a4d63`. #11072 병합 후 충돌이 없다. 원본 변경은 Cargo.lock의 libc 버전과 체크섬뿐이다. Native와 wasm32의 `cargo tree --locked -p rhwp --edges normal`에서 새 libc를 확인했다.
- [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/52213079656)는 성공했고 Render Diff에서 실패했다. [통합 검증](pr_11040_review_impl.md)은 원 커밋과 메인테이너 보완을 구분한다.
- [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/52275348127/job/161662112372)도 `workflow-not-success:Render Diff:failure`로 실패했다. GitHub의 원 PR은 충돌 없이 병합 가능한 상태이지만 해당 커밋의 필수 검사를 통과하지 못했다.

## 같은 검사 다섯 번의 비교

각 작업 로그에서 Ubuntu 24.04 이미지 `20261129.29.1`과 Chromium `1660786`을 확인했다. 브라우저 산출물의 Chrome은 모두 `152.0.7946.0`이다. 마지막 열은 Canvas2D와 CanvasKit 화면 16장의 RGBA 픽셀을 #11040과 대조한 결과다.

| 실행 | 러너 | CanvasKit 준비 | 같은 화면 |
| --- | --- | ---: | ---: |
| [#11040](https://github.com/edwardkim/rhwp/actions/runs/52213039177) | Azure eastus3 | 8/8 | 16/16 |
| [#11043 첫 실행](https://github.com/edwardkim/rhwp/actions/runs/52213079475/attempts/1) | AWS us-east-1 | 4/8 | 8/16 |
| [#11071](https://github.com/edwardkim/rhwp/actions/runs/52264156031) | Azure southcentralus | 8/8 | 16/16 |
| [#11043 재실행](https://github.com/edwardkim/rhwp/actions/runs/52213079475/attempts/2) | Azure westus | 4/8 | 8/16 |
| [후속 대조](https://github.com/edwardkim/rhwp/actions/runs/52276841520) | Azure eastus2 | 8/8 | 16/16 |

두 번 모두 `pua-special-glyphs`, `font-batang-hancom`, `table-core`, `image-crop`에서 `HANBatang.woff` 요청이 실패해 Canvas2D로 돌아갔다. 공개 보호 문서 검사는 첫 실행에 8개 모두 통과했고 두 번째 실행에는 8개 모두 HTTP 403으로 중단됐다. 이 403의 URL은 당시 결과에서 식별할 수 없다. 러너 리전별 차단 여부와 CDN 캐시가 실패를 유발했는지는 확인되지 않았다. libc의 영향으로 볼 직접 증거도 없다.

## 공급 경로와 메인테이너 보완

GitHub의 `1.0` 참조는 404이지만 [실제 태그 v1.0](https://github.com/projectnoonnu/noonfonts_2104/tree/v1.0)은 `512436cbf5ffdd5806e355c58586947096016dd5`를 가리킨다. [jsDelivr의 버전 목록](https://data.jsdelivr.com/v1/package/gh/projectnoonnu/noonfonts_2104)에는 `1.0`이 있다. 기존 CDN 주소의 응답은 `x-jsd-version-type=version`, 새 주소는 `commit`이었다. GitHub 원본, 기존 주소와 커밋 고정 주소에서 [같은 파일](../../../assets/font-rules/evidence/pr-11043-hanbatang.json)을 확인했다.

- 원본은 11,613,312바이트이며 SHA-256은 `b3192018e3bd4da76b29b0530f71c79fb6f465a2b7cd41308bc38f9a4ae09a6c`이다. Python의 Native 변환본도 두 주소에서 `HCRBatang`으로 같고 SHA-256은 `2d9a6fc7545efc7eef039c1134ebead1c981bec47b5caafe3239e28b50de09ee`이다.
- `canvas2d-webfont`와 `canvaskit-sfnt`에 각각 네 규칙을 교체했다. 함초롬바탕·함초롱바탕·한컴바탕·새바탕의 순서와 별칭, 오프라인 경로를 유지했다. 규칙 856개 중 848개가 동일하며 8개는 다운로드 URL만 변경됐다. 두 변경 집합을 이전 원장에 순서대로 적용해 현재 원장을 재현했다. 과거 원장은 보존한다.
- Studio에서 생성한 공급 계획을 CSS 로더와 CanvasKit이 소비한다. Native와 검증용 Python의 기호 대체 조건, VS Code, 기존 테스트의 요청 주소도 맞췄다. Native는 다운로드와 캐시 재사용 시 원본 해시를 확인한다. 글꼴 파일은 추가하지 않았다.
- CI가 이미 실행하는 브라우저 검사에서 요청 당시 표본·백엔드, URL 경로, HTTP 상태·캐시·버전과 전송 오류를 콘솔과 `browser-baseline-report.json`의 `webfontRequests`에 남긴다. Python은 실제 요청의 주소·상태·수신 바이트·해시 또는 오류 종류를 표준 오류에 남긴다. 사전 요청, 재시도, 검사 하한 변경은 없다.

## 검증 입력과 결과

고정 Chromium에서 브라우저 캐시를 끄고 두 URL을 각각 읽었다. 두 응답 모두 HTTP 200이고 파일의 SHA-256은 같았으며 `FontFace.status`는 `loaded`였다. 별도 오류 대조군에서는 HTTP 403과 응답이 없는 `net::ERR_FAILED`를 구분했다. Python의 HTTP 403과 시간 초과 대조에서 예외가 전달되고 실패한 캐시가 남지 않았다. 공개 검증 표본과 최종 실행 결과는 [공통 기록](pr_11040_review_impl.md)에 남겼다.

## 통합 검토 결과

두 원 커밋을 보존한 [수용 PR #11095](https://github.com/edwardkim/rhwp/pull/11095)의 `84017c08a0`에서 [전체 CI](https://github.com/edwardkim/rhwp/actions/runs/52321514810)와 [정책 감사](https://github.com/edwardkim/rhwp/actions/runs/52326636303)가 성공했다. 원 PR의 검사 결과와 구분해 [통합 셀프 리뷰](pr_11095_review.md)에 보완 범위와 병합 조건을 기록했다.

## Merge 후 contributor PR comment 계획

원 커밋이 병합 이력에 포함됐는지와 Dependabot의 자동 완료 여부를 확인한다. 수동 종료가 필요하면 통합 PR과 병합 SHA를 연결하고, libc 0.2.192 수용과 `3f0c8ad0fd`의 웹폰트 고정, `cd6b10c61a`의 교체 이력 검사, 통합 CI의 실제 응답과 CanvasKit 8건의 결과를 기록한다. 이 의존성 PR에서 제출한 조판 표본은 없다.
