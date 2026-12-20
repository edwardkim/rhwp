# PR #10566 검토 — v0.9.3 기능 마감 갱신과 렌더러 검증

[갱신 PR](https://github.com/edwardkim/rhwp/pull/10566) · [셀프 리뷰](https://github.com/edwardkim/rhwp/pull/10566#pullrequestreview-6430247342) · [기존 준비 검토](pr_10559_review.md) · [릴리즈 계획](../../plans/release_0_9_3_20261220.md)

## 변경 범위와 병합

- [#10562](https://github.com/edwardkim/rhwp/pull/10562)의 `25036b860d62d9ab1fa9a55805fe1931296e90f5`로 기능을 마감했다. #10557·#10558·#10560을 포함한 [기여자 원장](../../tech/investigations/release-v0.9.3/contributor-ledger.json)과 [한국어](../../release/release_notes_v0.9.3.md)·[영어](../../release/release_notes_v0.9.3_EN.md) 안내를 갱신했다. v0.9.2 이후 1,535개 커밋에서 기여자 25명과 봇 1개를 집계했다.
- 안내 갱신 `e8f728b4cc26d97622dc562056d354d6d264c6f3`에 렌더러 검증 실행기 보정만 더했다. 제품 코드, CI workflow, 검사 기준은 기능 마감과 같다.
- 제출 커밋 `3e708d56fa9b20ee895c958e9e2191fc40593539`의 셀프 리뷰와 필수 검사 뒤 [일반 병합](https://github.com/edwardkim/rhwp/commit/0532563b384e545b97b9cc808dafdae29fd93993)을 완료했다. 두 부모가 기능 마감과 제출 커밋이고, 병합 트리 `d8fd181e97db76b1351ed2f16bd048d16b81b48c`는 제출 트리와 같다.

## 렌더러 검증 실행기

[기존 승격 검사](https://github.com/edwardkim/rhwp/actions/runs/50609084948/job/156161093969)에서 첫 캡처 뒤 npm만 끝나고 Vite가 프로젝트 잠금을 유지했다. 새 포트에서도 다음 캡처를 시작할 수 없었다. 마감본에서 같은 현상을 확인한 뒤 [캡처 코드](../../../scripts/renderer_baseline.py)가 [공용 실행기](../../../rhwp-studio/e2e/run-with-vite.mjs)를 통해 서버를 직접 열고 자식 명령의 결과를 전달한 뒤 닫도록 변경했다.

- Chrome 146의 첫 단독 캡처에서는 Vite 의존성 최적화 중 페이지가 다시 로드되어 중단됐다. 빈 캐시로 실제 CI의 Canvas 비교 11건을 먼저 실행하고 `paragraph-line-basic`의 기본 4개 프로필, WebGPU 우선, 소프트웨어 캡처를 연속 실행했다. 매번 같은 포트를 다시 사용할 수 있었고, 의도적으로 실패시킨 명령의 종료 코드 23과 포트 해제도 확인했다.
- 로컬 WebGPU 우선 실행에서 `webgpuBuildUnavailable`로 소프트웨어가 선택됐다. 로컬 실측 범위는 선택 경로와 서버 종료까지다. CanvasKit 준비 검사 8건도 통과했다. 전체 대표 표본의 연속 실행은 최종 devel의 승격 검증에서 별도로 확인한다.

## 로컬 검증과 배포물

| 검증 | 결과 |
|---|---|
| 최소 글꼴 Rust 회귀 | 55개 바이너리, 15,682건 통과, 43건 제외 |
| Native Skia | 라이브러리와 CI 통합 모듈 21개에서 4,259건 통과, 11건 제외 |
| 빌드·정적 검사 | fmt, Native·WASM·workspace Clippy, workspace 빌드와 Linux CLI 압축본의 PNG 출력 통과 |
| 웹 편집 | Studio 3,000건 통과, 2건 제외. Chrome 편집 49건과 일반 입력·한글 조합 중 다음 쪽 갱신 통과 |
| 크레이트 | 14개 출처·해시 대조. 새 게시 대상은 rhwp 0.9.3, rhwp-contracts 0.1.1, rhwp-ooxml-chart 0.1.3이다. 본체는 9,956,981바이트다. 모의 레지스트리에서 예제와 CLI를 확인했다. |
| 브라우저·편집기 | Chrome·Edge·Firefox, npm 2종과 VSIX의 내부 파일은 실행기 보정 전후 같다. Firefox 심사용 소스에서 재빌드한 112개 파일도 배포 ZIP과 일치했다. npm 두 패키지의 설치와 HWP·HWPX 열기를 확인했다. |

기능 마감과 안내 갱신 커밋을 각각 빌드했다. [정본 보호 문서](../../verification/protected-font-supply/README.md) 24종의 Native 2,632쪽과 브라우저 WASM 2,632쪽은 같은 쪽끼리 점수와 PNG가 모두 일치했다. 새 하락과 누락은 없었다. 기존 하한 미달 616쪽은 Native 419쪽(최저 97.27%)과 WASM 197쪽(최저 98.82%)으로, 이번 릴리즈에서만 같은 기존 차이를 수용했다. 농업직업교육 보고서에만 `MunhwaGothicStd-Regular.otf`를 사용해 두 경로에서 각각 609쪽을 대조했다. 정본은 변경하지 않았다.

제출 커밋에서 다시 빌드한 WASM·JS가 보호 검증에 쓴 파일과 일치했다. WASM SHA-256은 `941270140a18a5503d7d6618c3dc5481a3a5eeaca64fa5221795b9b6f53a22de`이다.

## 원격 판정

[CI](https://github.com/edwardkim/rhwp/actions/runs/50624009256), [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/50624008967), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50624009249), [Print](https://github.com/edwardkim/rhwp/actions/runs/50624008983), [Adapter](https://github.com/edwardkim/rhwp/actions/runs/50624009041), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/50624009223)가 통과했다. [초기 정책 실행](https://github.com/edwardkim/rhwp/actions/runs/50624009020)은 작업 없이 종료됐고, [최종 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/50626851543)가 해당 제출 커밋에서 성공했다. 범위별 검사에서 Python 분석이 실행됐고 다른 세 구성은 CodeQL의 중립 표시에 해당한다. 검사 결과는 성공 19건, 생략 19건, 중립 1건이다.

[실행 시간 자료 수집](https://github.com/edwardkim/rhwp/actions/runs/50627108148/job/156217399880)은 병합 커밋 `0532563b384e545b97b9cc808dafdae29fd93993`에서 성공했다. [PR CI](https://github.com/edwardkim/rhwp/actions/runs/50624009256)의 범위 판정은 `rust=0`, `render=1`, `skia=1`이었다. Archive A–E 작업이 모두 생략됐고 시간 측정 파일이 없었다. [수집 코드](../../../scripts/collect-postmerge-duration-data.mjs)가 `no-verified-pr-duration-measurements`를 반환해 게시 단계가 생략됐다. 새 측정값을 게시하지 않았으며 이 사유로 CI를 반복하지 않았다.
