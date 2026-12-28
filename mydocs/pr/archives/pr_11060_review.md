# PR #11060 self-review — ts-loader 10과 TypeScript 7.1 단일화

## 최종 판정

**승인** — 메인터너 보정 후보의 로컬 의존성·빌드·패키징 검증과 정확한 code head의 GitHub Actions 검증이 성공했다. 원 Dependabot head는 별도로 `메인터너 보정 후 수용 가능` 판정이며 보정 없는 원 PR을 승인하지 않는다. 이 기록을 추가한 최종 head의 required check와 mergeability를 재확인한 뒤 병합한다.

## 접수 정보와 변경 범위

- [PR #11060](https://github.com/edwardkim/rhwp/pull/11060), edwardkim, `devel` 대상. 사용자 조건부 self-review 병합 승인: 2026-12-28 16:27 KST.
- 원 [#11035](https://github.com/edwardkim/rhwp/pull/11035) head `1d700887346b8ed1fd1a8e8f8370d05c2fbaa638`; 원 커밋을 이력에 그대로 보존했다.
- 검증 code head `e23622a6e3926c7c25ab698db5c6372cb7fe846f`, base `525de9e056b19b908b915cf89cf1b2ec0d1d15e9`. 원격 보정 코드 tree `80ef2d1b12c08ed98a52cc4acd852dc1327c1f76`는 로컬 검증 tree와 일치한다. 16:38 KST 조회에서 Open, 일반 PR, mergeable=true, clean, reviewer 없음.
- `rhwp-vscode/package.json`, `package-lock.json`에서 ts-loader 9.6.2 → 10.0.0과 TS 6/7.0.2 이중 alias → TypeScript 7.1.2로 단일화했다. VS Code 1.82 및 Node 18.15 지원 계약·ES2022 유지. 제품 소스, Rust, 테스트, 문서 fixture, baseline 및 workflow 변경 없음.

## 검증 근거

[원 PR 상세 검토](../pr_11035_review.md)에 설치·실 WASM 빌드·Host/Webview 타입 및 번들 검사, 관련 계약 테스트, VSIX 패키징 및 VS Code 1.82.3 CLI 설치, Node 18.15의 설치된 번들 HWP/HWPX 실 WASM smoke 결과를 기록했다. Mock VS Code API 사용, 실제 GUI 표시·SVG 내보내기와 출시용 최적화 WASM은 미검증 범위로 분리한다. 조판·렌더러 자체의 변경은 없어 Native Skia 전쪽 비교나 시각 기준값 변경은 비해당이다.

| 정확한 code head의 실행 | 확인 결과 |
| --- | --- |
| [CI 52245772395](https://github.com/edwardkim/rhwp/actions/runs/52245772395) | 완료 success. CI preflight, Frontend package gates 및 Build & Test aggregate 성공. Fresh WASM, npm 설치, WASM/editor 계약, 빌드 의존성, Studio unit/응답성, 브라우저 확장 빌드, VS Code extension compile/outline 검사 실제 성공. Rust archive·Native Skia·Canvas 변경 범위 비해당으로 skip. |
| [CodeQL 52245772370](https://github.com/edwardkim/rhwp/actions/runs/52245772370) | 완료 success. [JavaScript/TypeScript Analyze](https://github.com/edwardkim/rhwp/actions/runs/52245772370/job/161565900806) 실제 분석 성공. GHAS CodeQL check neutral, 타 언어는 비해당 skip. |
| [Proptest 52245772374](https://github.com/edwardkim/rhwp/actions/runs/52245772374) | workflow success, preflight 성공, worker skip. |
| [Adapter inter-diff 52245772660](https://github.com/edwardkim/rhwp/actions/runs/52245772660) | workflow success, preflight 성공, worker skip. |
| [Print receipt index 52245772405](https://github.com/edwardkim/rhwp/actions/runs/52245772405) | 등록된 Print receipt 검사 성공. |

최초 로컬 병렬 editor embed 검사 timeout 1건은 같은 후보 단독 재실행 2/2 통과했고 Hosted Frontend package gates에서도 성공했다. CI에서 빌드된 확장 배포 계약을 확인했으나 실제 GUI 동작 통과로 과장하지 않는다. 원 PR의 설치 실패는 보정 후보에서 해소되었다.

## 병합 전 남은 조건

이 self-review와 오늘할일만 추가한 문서-only trailing head의 required check 및 Build & Test 검사를 완료하고, 최신 head·base와 충돌 여부를 재확인한다. 검사 성공 후 승인된 정상 merge 방식으로 원 기여 이력을 보존한다. 원 PR이 자동 병합 처리되었는지도 확인한다.
