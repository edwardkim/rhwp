# PR #9577 셀프 리뷰와 병합 기록

운영자 edwardkim이 셀프 리뷰한 뒤 일반 merge commit 13529aac69cecdff2c52cfd37ba53cde19266e3a로 devel에 반영했다. 원 PR 30건의 커밋이 병합 이력에 포함됐다. GitHub에서 30건을 MERGED로 확인했다. [통합 PR](https://github.com/edwardkim/rhwp/pull/9577) · [병합 커밋](https://github.com/edwardkim/rhwp/commit/13529aac69cecdff2c52cfd37ba53cde19266e3a)

제출 커밋 9cbb3e91b323d1bf2dc7d186e9e446a9afb57e18의 Build & Test, CodeQL, Render Diff, Adapter inter-diff, Proptest와 CI Impact Policy를 확인했다. 로컬 Rust 회귀 14,307건, Native Skia 4,230건, Studio 2,841건이 통과했다. [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46197253288) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46200108589) · [통합 검토와 원 PR별 기록](../seo_rii_20261129_first30_review.md)

GitHub CI는 제출 head 9cbb3e91b323d1bf2dc7d186e9e446a9afb57e18를 최초 기준 80d3dc3d3aea10b402c917de73eb306bee9fda6d에서 검증했다. CI 중 #9575가 병합되어 기준이 7e6a033051f99a545f64021d36f5e079bab8f13d로 바뀌었다. 최신 기준과 통합하는 트리 90ef5c85d9d47ff2920f325a12c301b84edf4bd9를 로컬에서 고정했다. 그 트리의 PR 고유 diff는 제출 시점과 바이트 단위로 같았다. #9575와 Native 호스트의 집중 회귀 105건, Windows DLL·C ABI·자체 포함 게시본의 실행, 최적화 fresh WASM의 오프라인 열기·저장·재열기와 #9575 표본 4개의 Canvas 표시를 다시 확인했다. Windows DLL SHA-256 a55fca66d46f3982c9a540cfe6726e41a3d484f464c442ebefd3c0ad3f6582e9. WASM SHA-256 4e4c5fb19e63cd4be9761878d60e5ffad3ef81a8b43d8475ed44f0b70f37c08c. [#9575 검증 기록](pr_9575_review.md)

병합 후 nextest 실행 시간 메타데이터의 수집·생성·게시 단계가 성공했다. [실행 시간 갱신](https://github.com/edwardkim/rhwp/actions/runs/46201416362)

Windows에서 개발 빌드·자체 포함 폴더 게시·단일 EXE 게시·개발 재빌드를 실행해 HWP·HWPX의 열기와 첫 쪽 접근성을 확인했다. Native API 경로에서 한글 조합과 클립보드까지 확인했다. 창 재질 픽셀과 물리 키 입력의 계측은 후속 Windows 인수 범위다.

[로드맵 #8701](https://github.com/edwardkim/rhwp/issues/8701)은 후속 범위를 추적한다. 원 PR에는 해당 원 커밋의 포함, 검증 결과, 통합 PR을 각각 안내한다.
