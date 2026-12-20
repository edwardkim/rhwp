# PR #9965 셀프 리뷰 — 로컬 WASM 빌드와 Studio 공개 산출물 동기화 분리

## 최종 판정

**승인.** [#9965](https://github.com/edwardkim/rhwp/pull/9965)의 필수 검사가 성공했고 셀프 리뷰 후 `devel`에 병합했다.

| 구분 | 확인한 값 |
| --- | --- |
| 검토 기준 `devel` | `48e6cbe0c012e68e61c04e016a8379a5910915d3` |
| 제출 커밋 | `2fa9f03fd7871513577afbe23dbb34c3d3be1cf5` |
| 로컬 병합 모의·GitHub 병합 모의·실제 병합 tree | `9aaefb149b5e8892d66e6c171294c4287be5d81d` |
| 병합 커밋 | [`392394233cd6`](https://github.com/edwardkim/rhwp/commit/392394233cd6f5fa30d154f0ae0ae6be05e9102a) |

## 확인한 변경

- 일반 로컬 WASM 빌드는 개발 서버가 읽는 `pkg/`에 출력한다. 배포 action은 출처를 확인한 뒤 JS·WASM·타입 선언 4개를 Studio 공개 경로로 복사하며, 브라우저가 읽은 바이트를 검증한다.
- core·editor npm README, 국·영문 PDF 개발자 안내, 배포 가이드를 보완했다. Flutter Android의 로컬 Gradle 캐시도 ignore 처리했다.
- 조판 원칙 준수 검토는 비해당이다. 배포 검증과 빌드 산출물의 위치를 변경했다.

## 로컬 검증

- 배포·workflow 계약 Python 335건, CI 영향 정책 Node 196건, 편집기 38건 및 연동 5건이 모두 통과했다. 공개 타입 선언 검사와 npm 패키징 검사도 통과했다.
- 클린 제출 커밋에서 표준 release WASM을 빌드했다. 매니페스트에 `wasm-opt` 실행과 WASM SHA-256 `88395d56ea859c1c33e554673a42d86dc8b4ba3f7f0b11dbde0fd14027fb542d`를 확인했다. Studio 공개 경로와 npm core 압축의 4개 파일은 해당 빌드와 바이트 단위로 같았다. core·editor 압축에 새 README가 포함됐다.
- Chrome이 같은 WASM을 읽은 것을 HTTP 응답 해시로 확인했다. [HWP 표](../../../samples/hwp_table_test.hwp) 3쪽과 [빈 HWPX](../../../samples/hwpx/blank_hwpx.hwpx) 1쪽을 열어 SVG를 렌더했고, [ICC RGB PDF](../../../pdf/issue8174/features/icc-rgb.pdf) 1쪽을 가져와 HWPX로 저장했다. 입력 3개는 검토 커밋과 내용이 같다.

## GitHub 검증과 병합

- 제출 커밋에서 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/47665028355), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/47665028348), [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/47665028376), [Adapter](https://github.com/edwardkim/rhwp/actions/runs/47665028351), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/47665028420)가 성공했다.
- 첫 정책 컨트롤러 실행은 작업을 시작하기 전에 실패했다. [최종 자동 감사](https://github.com/edwardkim/rhwp/actions/runs/47668323420)가 같은 커밋의 `CI Impact Policy` 성공을 게시했다.
- [셀프 리뷰](https://github.com/edwardkim/rhwp/pull/9965#pullrequestreview-6211598476)를 검토 커밋에 게시한 뒤 일반 병합했다. 연결 이슈는 없다. 배포 action 변경의 검토 기록은 옵션 2에 따라 별도 PR에 담는다.
- [nextest 실행 시간 갱신](https://github.com/edwardkim/rhwp/actions/runs/47668597315)은 성공한 PR 작업의 측정값으로 정책 데이터를 [게시했다](https://github.com/edwardkim/rhwp/commit/e9f969708d819ed602c4051c468fc5ce47ce7948).
