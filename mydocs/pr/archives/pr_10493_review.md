# #7227 · #7444 · #7483 검토 — 글자처럼 취급 개체의 편집 경계와 선 생성

## 최종 판정

**승인 (로컬 및 코드 head GitHub CI 검증 완료)**

## 검토 범위와 판정 근거

기준 `4929585ada7e2fb2c9dcc9ae2aaba55cd1f52b6a`, 제품 head `48ef906fc7`.

| 이슈 | 실제 검증 결과 |
| --- | --- |
| [#7227](https://github.com/edwardkim/rhwp/issues/7227) | 편람 물리 68쪽의 8개 여러 줄 셀 문단에서 3개 첫 글줄의 선택 폭 정상 복원, 나머지 5개 및 각 나머지 글줄 동일. 실제 fresh WASM과 Native 관계형 회귀. [원인](../assets/issue7227-cell-selection/cause.md) · [검증](../assets/issue7227-cell-selection/validation.md) |
| [#7444](https://github.com/edwardkim/rhwp/issues/7444) | 제보 원본과 동일 SHA의 HWPX 본문·셀에서 인라인 표·그림 뒤 문자 입력·서식·범위 삭제·복사 및 Undo/Redo 복원. 실제 Chrome Studio에서 입력과 개체 삭제 후 복원. [원인](../assets/issue7444-cell-caret/cause.md) · [검증](../assets/issue7444-cell-caret/validation.md) · [본문](../assets/issue7444-cell-caret/browser-body-selection.png) · [셀](../assets/issue7444-cell-caret/browser-cell-selection.png) |
| [#7483](https://github.com/edwardkim/rhwp/issues/7483) | 생성 CLI의 수평·수직·대각선, 화살표 속성 및 HWP/HWPX 재개방 후 실제 끝점 유지. 실제 새 CLI 생성 세로선의 한컴 2020 Hancom PDF 진단 인쇄와 Native/fresh WASM 각 100.00%. [원인](../assets/issue7483-axis-line/cause.md) · [검증](../assets/issue7483-axis-line/validation.md) · [Native review](../assets/issue7483-axis-line/native/review-001.png) · [Native overlay](../assets/issue7483-axis-line/native/overlay-001.png) · [WASM review](../assets/issue7483-axis-line/wasm/review-001.png) · [WASM overlay](../assets/issue7483-axis-line/wasm/overlay-001.png) |

## 조판 원칙 준수 검토

선택 질의는 기존 렌더 트리의 물리 글줄과 문자·개체 소유를 기준으로 한다. 편집 명령은 논리 위치와 기존 문자 기반 API 계약을 구분하며, 새 선 생성은 저장 프레임의 0축만 양수로 보정하고 요청 끝점과 방향을 보존한다. 기존 저장 문서를 열어 수행하는 조판·렌더러·글꼴 공급에 변경이 없어 보호문서 전쪽 재산출은 해당하지 않는다. #7483은 새 생성본 자체를 실제 독립 한컴 인쇄와 비교했다. 인쇄 영수증 전처리 `scripts_disabled` 때문에 진단용 PDF로 사용했다.

## 로컬 검증

- 최소 글꼴 전체 nextest 15,460 PASS / 0 FAIL / 46 skip (385.876초).
- Native 집중 회귀 12/12 PASS 및 WASM 실제 브리지와 Chrome 편집 검증 통과.
- 로컬 fresh WASM 빌드 `scripts/wasm-pack-locked.sh --target web --out-dir pkg --no-opt` 통과. Studio 전체 2,985 PASS / 0 FAIL / 2 skip, TypeScript 통과.
- Native Skia CLI 빌드 완료 및 #7483 직접 비교 100.00%.

- CI 지정 Native Skia 모듈 포함 4,257 PASS / 0 FAIL / 12 ignored.
- Rust 사전 게이트 31개 통과, Studio production build 및 Markdown 링크 확인 통과. 새 #7483 회귀의 서식만 rustfmt로 정리하고 파생 harness를 다시 준비해 최종 manifest 검사를 통과했다.
- [전체 검증 수치 및 증적 해시](../assets/issue7444-cell-caret/validation.json).

기존 검증 head와 이후 테스트 서식·문서 정리의 차이를 기록했다. GitHub CI는 최종 제출 head에서 확인한다.

## GitHub 코드 head 검증

- 검증 head `886c812e783fd8515d98aab9d40171161556777f`의 필수 검사 모두 완료 및 성공.
- [CI](https://github.com/edwardkim/rhwp/actions/runs/50203860250) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/50203859766) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50203859848) · [Adapter](https://github.com/edwardkim/rhwp/actions/runs/50203860282) · [Proptest](https://github.com/edwardkim/rhwp/actions/runs/50203859911) · [Print 영수증](https://github.com/edwardkim/rhwp/actions/runs/50203860253) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50207113071) 성공. 최초 정책 실행의 startup failure는 후속 정책 상태 SUCCESS로 해소됐다.
