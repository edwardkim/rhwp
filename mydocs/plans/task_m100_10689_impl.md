# #10689 부분 조판의 잘못된 글꼴 프로그램 처리

- 기준 `0f0eeca90fdb6a8a8c227652cffaa60c79a7e958`, 브랜치 `task/10689-viewport-invalid-font`, [이슈 #10689](https://github.com/edwardkim/rhwp/issues/10689).
- macOS Chrome에서 로컬 글꼴 감지를 활성화했다. `samples/kps-ai.hwp`의 첫 쪽이 요구하는 HY헤드라인M에 대해 `H2hdrM` 프로그램이 반환되며 OTS가 `cmap: Range glyph reference too high (65535 > 16841)`로 거부한다. 같은 오류를 `H2HDRM-variant-2.TTF`의 직접 `FontFace.load()`로 확인했다. 정상 `H2HDRM.TTF`도 직접 로드했다. `대각선샘플4.hwp` 저장소·Downloads 원본은 모두 정상 대조군이다.
- Worker의 `publish()` → `ViewportDocumentFonts.prepare()` → `FontFace.load()` 실패가 `dispatch(open)`을 중단하고 클라이언트의 파일 열기 실패로 전달된다. 다른 정상 face는 계속 설치할 수 있음에도 요청 전체가 중단된다.
- 브라우저의 잘못된 글꼴 프로그램 로딩 오류만 설치 경계에서 기록하고 해당 face를 제외한다. 기존 시스템 글꼴/대체 경로 및 다른 face의 공급을 유지하며 취소·기타 Worker 오류는 전파한다.
- 공개 합성 글꼴의 cmap을 메모리 내에서 손상시켜 실제 Chrome Worker 회귀를 만들고 정상 공급 및 정상 문서 열기·전체 편집기 전환과 대조한다. 실제 설치 글꼴은 저장소에 추가하지 않는다.

## 결과 (2026-12-23)

실제 설치본의 `H2HDRM-variant-2.TTF` SHA-256은 `e50c7200521c3ea59840e5dd42e79708905a74a607f2300ed862fe2491caf831`이다. 브라우저 Local Font Access에서 같은 PostScript 이름으로 반환한 1,169,072바이트의 SHA-256은 `834785b8bd8138fed8e531b1c8489fc3320e7e25de2b1f586a78b32bf6b92b81`이며, 두 데이터 모두 동일한 OTS 오류를 발생시켰다. `office2024-ttf-v5.2/H2HDRM.TTF`는 정상 `FontFace.load()`를 확인했다. 이 설치본들은 수정하거나 커밋하지 않았다.

`installViewportFontFace()`에서 바이너리 글꼴의 `SyntaxError`·`NetworkError`를 해당 face에 한정해 기록하고 제외한다. 다른 오류와 AbortSignal의 취소는 전파하며 정상 face 등록, 기존 페이지별 요청 cache와 시스템 글꼴 대체 경로는 유지한다.

| 검사 | 실제 결과 |
| --- | --- |
| Chrome 실제 결함 글꼴 + `kps-ai.hwp` | 수정 전 `Invalid font data in ArrayBuffer.`로 첫 쪽 요청 실패, 수정 후 부분 조판으로 정상 첫 쪽 표시 및 전체 편집기 77쪽 전환 |
| Chrome 공개 합성 SFNT의 cmap 손상 | 수정 전 동일 오류로 실패, 수정 후 정상 face 공급 대조군과 첫 쪽 픽셀 SHA-256 일치, 실제 파일 열기·정상/손상 글꼴 요청·전체 편집기 전환 통과 |
| 기존 #10041 실제 편집·복구·저장 및 인쇄 E2E | 편람 383쪽 및 hwp3-sample14-hwp5 11쪽 HWP·HWPX 재열기, 복구·편집·인쇄 통과 |
| 집중 테스트 | 16 PASS / 0 FAIL |
| Studio 전체 테스트 | 3,051 PASS / 2 SKIP / 0 FAIL |
| CI unit 타입 검사·production bundle·E2E manifest | 모두 통과, manifest 243/243 |

Rust 소스의 변경이 없어 직전 #10688의 fresh dev WASM(`8eba2dc3d014c964d0dd63372f1882876a269234e6a30fe80709efa3d19d6a5c`)을 로컬 재검증에 사용했다. Native 조판·보호문서의 정본 기준 변경은 없다. 실제 검증 환경은 macOS Chrome이다.

- [실제 부분 조판 화면](../pr/assets/issue_10689/actual-viewport.png) · [전체 편집기 전환](../pr/assets/issue_10689/actual-full-editor.png)
- 로그 디렉터리 `output/viewport-invalid-font-20261223/`: `before-real-fonts.log`, `headline-before.log`, `headline-after.log`, `before-regression.log`, `after-regression-final.log`, `viewport-edit.log`, `focused.log`, `unit-final.log`, `tsc-final.log`, `build-final.log`.

### PR 제출 확인

제출 준비 head `414cda588461d847f814ff8e25b9d9476d8299e3`에서 `CARGO_TARGET_DIR=target/pr-review scripts/wasm-pack-locked.sh --target web --out-dir pkg --dev`로 fresh WASM 빌드를 완료했다(1분 52초). JS SHA-256 `2dc61b213bebf4916bbf896aa59010d8389d436e009b5af39ae123d3d9696eff`, WASM SHA-256 `8eba2dc3d014c964d0dd63372f1882876a269234e6a30fe80709efa3d19d6a5c`이다. 직전 전체 검증에서 사용한 package와 바이트가 동일하고 제품 소스 변경이 없으므로 전체 단위·빌드·기존 E2E 검사를 재사용했다. `pr-build.json`의 manifest를 지정해 `npm run e2e:issue-10689`를 다시 실행하여, 브라우저가 실제로 수신한 WASM 해시 일치 및 핵심 결함 회귀·정상 face 대조·실제 옵션 열기·전체 편집기 전환을 확인했다. 제출 로그는 같은 디렉터리의 `pr-wasm-build.log`, `pr-build.json`, `pr-regression.log`, `consumption/`이다. 최신 devel과 병합 시뮬레이션 충돌 없음, 본인 열린 PR 0건을 확인했다.
