# #10712 Render Diff와 Frontend Canvas 게이트의 빌드 비용 개선

## 원인과 범위

[#10711 Render Diff](https://github.com/edwardkim/rhwp/actions/runs/51347072508/job/158632962688)는
23분 10초 중 WASM 13분 46초, Native CLI 2분 38초를 사용했다. [Frontend package gates](https://github.com/edwardkim/rhwp/actions/runs/51347072898/job/158633140754)에서도
동일 merge ref `f4a63b5ac1e8b3b83485e658a3427e67dd5aa714`를 release/standard 설정으로 12분 55초 동안 빌드했다.
두 build receipt의 JS SHA-256 `c933b48a4d48d422388873e349fea34c64889f9d3671495afe5ebf0792526184` 및
WASM SHA-256 `8b855ff812a5e5beeed87853ff43a3e3df176761724c73057de8fb5e00215c21`가 같다.
기존 Cargo cache는 의존성 캐시로 유지하며, 12월 6일 fallback cache 복원은 최적화 WASM을 다시 생성했다.

## 구현과 신뢰 경계

- 표준 release WASM과 Native CLI 제품의 키는 컴파일 입력 Git blob·mode·경로, 도구 및 runner 환경과 빌드 설정을 포함한다.
  Studio와 작업·리뷰 기록 경로만 제외하고 나머지 tree를 포함한다. 최종 Cargo dep-info가 제외 경로를 참조하면 등록하지 않는다. 내장 매뉴얼과 글꼴 등 실제 빌드 자료는 키에 포함한다.
- `devel`/`main` 수동 실행의 성공 산출물만 정확한 키로 branch cache에 저장하고 PR은 복원만 한다. 캐시의 receipt·생성 경로·파일 크기·SHA-256이 모두 통과해야 소비한다. manual 비용 비교는 기본 새 빌드이며 `reuse-builds=true`로 따뜻한 캐시를 측정할 수 있다.
- cold PR에서 Frontend job은 표준 release WASM의 유효한 bundle을 즉시 upload한다. Render Diff는 Native CLI를 먼저 준비하고 같은 PR head·repository·branch 및 실제 merge SHA·PR 번호·CI run·attempt의 artifact upload step을 확인한다. archive digest와 제한된 파일 목록, build receipt 및 바이너리를 대조한다. 기다림은 최대 12분이고 기존 job 시간 상한 내에서 fallback 빌드와 비교 시간을 확보한다.
- reuse 실패 시 기존 standard release WASM 또는 Native CLI를 별도로 빌드한다. 실제 Canvas·direct PDF·readiness·frontend E2E와 required check 이름 및 성공 조건은 기존대로 유지한다. 배포 검증에는 이 캐시를 적용하지 않는다.
- 재사용 receipt는 생산 SHA와 소비 SHA를 모두 보존한다. 기존 build receipt의 시간과 생산 SHA는 덮어쓰지 않는다.

## 검증 및 복구

- `actionlint`와 Python/Node CI 계약, key·dep-info·파일 변조·PR/run/attempt·ZIP digest·bounded wait 단위 검사.
- 실제 PR CI가 새 WASM 생산 및 같은 PR 재사용을 통과하는지 로그·artifact·브라우저 소비 증적을 비교한다. 신뢰 branch seed 이후 별도 warm-cache 비용 측정에서 같은 JS/WASM/Native 제품과 기존 gate 결과를 확인한다.
- 캐시 서비스 또는 source 조건이 맞지 않을 때 원래 빌드 경로가 실행되어야 한다. 문제가 발견되면 #10712의 workflow 및 helper 변경을 되돌리면 기존 단독 빌드가 복원되며 기존 Cargo cache 및 release 정책은 유지된다.
