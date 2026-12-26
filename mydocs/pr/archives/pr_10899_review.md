# PR #10899 검토 — PWA 시작 주소·범위·파일 연결 주소의 빌드 경로 반영

## 최종 판정

**메인터너 보정 후 수용 가능**. 하위 경로 배포 시 PWA 주소가 빌드 경로를 따른다. 설정 객체를 다시 쓸 때 파일 열기 주소가 첫 경로에 남는 문제도 고쳤다.

보정 커밋은 `3d6da7db1e`이다.

원 head `fce2bb6415c64f4a49ffc4d6da1829a673769c9b`를 고정했다. 기준 `ca070aaf74`에서 통합했고 제품 코드는 `6096e6082f93aadc783a1d126e02be64b4176329`로 검증했다. [통합 검증과 재사용 범위](../assets/integration_10879_10902_20261227/README.md)에서 1차 후보 `522adfc95f`의 측정과 구분했다. 원격 통합 CI와 병합은 이 문서 작성 이후에 확인한다.

## 접수 정보

| 항목 | 확인 내용 |
| --- | --- |
| 원 PR | [#10899](https://github.com/edwardkim/rhwp/pull/10899) · planet6897 · `task/10821-pwa-manifest-follows-base` → `devel` |
| 접수 상태 | OPEN · MERGEABLE · 리뷰어 jangster77 · 작성 2026-12-27 03:29 KST |
| 규모 | 1커밋, 4파일, +90/−8 |
| 원 기준 → 원 head | `389e022cf7713cb69ebc330321b79e7ed01a0bfd` → `fce2bb6415c64f4a49ffc4d6da1829a673769c9b` |
| 통합 기준 → 검토 후보 | `ca070aaf74a2d591e860f52517308f9d2e35627d` → `522adfc95ff05c14b349e5016c218e225236168a` |
| 접수 [원 CI](https://github.com/edwardkim/rhwp/actions/runs/51961893402) | NEUTRAL 1 · SKIPPED 20 · SUCCESS 19. 통합 후보 CI는 별도 확인한다. |
| 관련 이슈 | [Closes #10821](https://github.com/edwardkim/rhwp/issues/10821) |

## 변경과 검토 범위

`rhwp-studio/vite.config.ts`의 `/rhwp/` 고정값을 제거해 `start_url`·`scope`를 vite-plugin-pwa의 기본 처리로 넘기고, `build/isolated-pwa.ts`의 선행 `configResolved`에서 `file_handlers[].action`만 채운다. 파일 종류와 명시 action은 유지한다. 이슈는 무옵션도 기존 `/rhwp/`를 유지하는 방안을 제안했으나, 무옵션에 `/`를 쓰면 기본 진입 페이지와 실제 manifest 링크도 같은 위치를 가리킨다. 기존 배포 `.github/workflows/deploy-pages.yml`은 `--base=/rhwp/`를 지정하고 일반 Vite 빌드는 루트 `/`를 쓴다. `zero_install_onboarding.md`도 변경됐다.

선행 #10852 `ddd6de918e`의 Workbox 격리와 임시 경로 회수는 유지한다. 이후 기준판에 들어온 #10901은 선택·표 편집 및 인쇄 변경으로 PWA 플러그인 변경이 없다. #10884의 네이티브 PDF 및 #10896의 HML 저장 차단과 직접 간섭하지 않는다.

## 검증 입력과 결과

문서 원본 및 비교 PDF가 필요 없는 빌드 설정 검사다. 독립 HTML, Studio의 실제 `package.json`·`vite.config.ts`·`build/isolated-pwa.ts`·`build/pwa-worker.mjs`를 사용한다. 원 PR 회귀는 `rhwp-studio/tests/pwa-manifest-base.test.ts`에 있다.

Node v24.15.0, Vite 8.4.4, vite-plugin-pwa 2.0.0, Workbox 7.4.1. `522adfc95ff05c14b349e5016c218e225236168a`(통합 후보)에서 Git으로 읽은 Studio 설정과 실제 PWA worker를 바탕으로 각 경로의 독립 HTML을 빌드했다. `node --test tests/pwa-manifest-base.test.ts` 및 `node node_modules/vite/bin/vite.js build <fixture> --config <studio>/vite.config.ts [--base=<경로>]`를 사용했다.

| 지정 base | 기존 start_url · scope · action | 수정 후 세 값 | manifest 링크 |
|---|---|---|---|
| 기본값 | 모두 `/rhwp/` | 모두 `/` | `/manifest.webmanifest` |
| `/hwp/` | 모두 `/rhwp/` | 모두 `/hwp/` | `/hwp/manifest.webmanifest` |
| `/docs/editor/` | 모두 `/rhwp/` | 모두 `/docs/editor/` | `/docs/editor/manifest.webmanifest` |
| `/rhwp/` | 모두 `/rhwp/` | 모두 `/rhwp/` | `/rhwp/manifest.webmanifest` |

기준 4회·후보 4회의 실제 fixture 빌드, 기여자 테스트 3건과 메인터너 반복 설정 검사 1건이 통과했다. HWP·HWPX·HML 연결의 네 MIME 유형과 확장자 매핑을 유지했다. Pages 경로의 `index.html`·`manifest.webmanifest`·`registerSW.js`·`sw.js`·Workbox JS는 다섯 파일 모두 바이트가 일치했다. 빈 진입 페이지로 빌드한 배포 설정 대조이므로 전체 앱 번들, 브라우저 설치 및 OS 파일 연결의 실행 증거로 확대하지 않는다.

[경로·환경 및 파일 SHA-256](../assets/integration_10879_10902_20261227/mixed/10899/summary.json)

원 head의 같은 플러그인 객체를 두 번 구성할 때 첫 실행의 자동 action이 명시 설정으로 읽혀 두 번째 실행에도 남았다. 메인터너 보정 `3d6da7db1e`에서 원본 파일 연결 목록을 따로 기억하고 매번 현재 base로 자동 action을 채웠다. 자동 action은 `/a/`에서 `/b/`로 바뀌고 명시한 `/override/`는 유지됐다.

별도 격리한 Studio 전체 앱에서 `tsc`와 `vite build`가 성공했다. Studio 코드 `522adfc95ff05c14b349e5016c218e225236168a`, WASM 코드 `522adfc95ff05c14b349e5016c218e225236168a`. `npm test`가 선택하는 Studio, npm editor, 공통 PDF 파일을 Node 동시 실행 3개로 검사했다. 3,085건 중 3,083건 통과, 0건 실패, 2건 건너뜀. Node 전용 `pkg-node`가 없어 #6788 혼합 모양 적용·실행 취소·다시 실행과 굵게·색·캐럿 대기 서식의 두 실제 WASM 왕복이 실행되지 않았다. [Studio 빌드·Node 결과](../assets/integration_10879_10902_20261227/mixed/10899/studio.json)

### 3차 후보 확인

위 표의 통합 후보는 1차 `522adfc95ff05c14b349e5016c218e225236168a`이다. [3차 확인](../assets/integration_10879_10902_20261227/mixed/10899/r3.json)에 사용한 코드는 `6096e6082f93aadc783a1d126e02be64b4176329`이다. Studio·PWA 소스와 시험 파일이 바뀌지 않아 1차 URL 테스트 및 전체 빌드 결과를 사용했다. 3차 WASM을 포함한 전체 Studio 빌드를 다시 실행한 결과로 집계하지 않았다.

### 공통 검토 13항목

| 항목 | 판정 | 근거와 남은 확인 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 충족 | 원 PR 접수 상태·CI와 해당 변경의 통합 후보 실측을 구분했다. 통합판 전체 검사는 공통 기록을 따른다. |
| 기존 이슈·해결 PR의 선행 분석 | 충족 | #10852 작업자 격리와 Pages 경로를 확인했다. |
| 구현 근거와 일반성 | 충족 | 원 PR은 지정 경로와 명시 action을 구분한다. 동일 객체의 반복 설정은 위의 별도 진단 대상이다. |
| 측정·배치 일관성 | 비해당 | 생성되는 manifest만 다룬다. |
| 리베이스 반영 PR의 기능 보존 | 충족 | 선행 Workbox worker를 통한 Pages 빌드 5파일을 대조한다. |
| 최종 출력 소비 계약 | 충족 | 생성된 manifest, HTML, 서비스 워커 출력을 확인한다. |
| 분할·이어받기 계약 | 비해당 | 문서 분할과 무관하다. |
| 줄 소속과 점유 높이 | 비해당 | 글줄·메트릭과 무관하다. |
| 사례와 증거의 독립성 | 충족 | 4개 입력 경로를 정답으로 삼고 이전 설정을 음성 대조했다. |
| 기준값 변경 | 비해당 | 정본·허용치 변경이 없다. |
| 회귀 추가·변경의 선행 조건 | 비해당 | 쪽 위치 고정이 없는 비시각 빌드 검사다. |
| 90% 통과 후 확대 판독 | 비해당 | 문서 시각 비교 경로가 아니다. |
| 주장과 검증 범위 | 충족 | 배포 URL, Vite 산출물과 동작 검사를 확인한다. OS 파일 연결 실행은 제외했다. |

## 시각 증적과 남은 차이

시각 측정 비해당. 주소, 파일 연결, HTML 링크와 서비스 워커 결과물로 판정한다. 무옵션 기본값 `/`와 Pages `/rhwp/`를 구분한다.

공식 정본은 `mydocs/pr/assets/visual-protected-baseline/final.tsv`(SHA-256 `ee6024fe67c8054d9e68d0156bb074f9e9d55ee2fa2c15cef32c2af77432172a`)의 24문서·48경로·5,264행이다. PWA manifest 생성은 문서 글꼴·조판·렌더링을 호출하지 않는다. 정본 재검증은 통합 조판 변경에 대해 별도로 진행한다.

## Merge 후 contributor PR comment 계획

> planet6897님, PWA가 배포 경로에 맞춰 시작하고 파일을 열도록 세 주소를 함께 고치고 Pages 경로도 확인해 주셔서 감사합니다. 병합된 코드와 통합 CI 결과, 개별 검토 기록을 함께 안내드립니다.

병합 후 실제 병합 SHA에 고정한 개별 검토 문서와 증적 링크, CI URL, 메인터너 보정이 있었다면 그 사유와 보정 SHA를 반영한다. 원 head가 검토 시점과 같은지 다시 확인하고 `--body-file`로 게시한 뒤 API 응답에서 본문과 링크를 재확인한다. 확인한 범위의 원 PR만 통합 반영을 안내한 뒤 닫는다. #10821는 통합 PR 본문에 `Closes #10821`가 반영돼 있는지 확인한다. 자동 종료가 누락되면 병합본의 해결 증거를 남기고 이슈를 닫는다.

planet6897님께 원 기여의 효과와 최종 검증 결과를 설명하고, 병합 SHA·통합 PR·실제 CI 결과와 이 검토 문서를 연결한다.
