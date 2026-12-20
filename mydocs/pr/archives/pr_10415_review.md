# PR #10415 검토

[원 PR](https://github.com/edwardkim/rhwp/pull/10415)의 head `15485b53c69fde31056afec48444205237fd31c7`를 고정했습니다.
통합 순서는 17번째입니다.

## 제출 변경과 검증 범위

네이티브 저장과 PDF 출력을 백그라운드에서 실행하고 검색과 일괄 치환을 줄인다.

- 확인 대상은 저장 스냅샷, PDF 워커 취소·오버랩, 검색·치환 및 공통 인쇄 대조군입니다.
- 누적 체리픽 충돌은 0건입니다.

## 적용 커밋

- `b018a18bb436` → `c6d696dd1495`
- `8ba308c8b869` → `9bd70619abba`
- `0d1fce4b00ed` → `eac400d209dc`
- `2359dc4d9f15` → `0008514b44f8`
- `c10dc7b95f75` → `023104c7f98f`
- `b46e27d5595d` → `a4add2dfc5c2`
- `b786fcd098cc` → `92cad1bc6605`
- `762ec624fed3` → `381fa645f4ab`
- `8c506c7308a1` → `4482f435bf08`
- `7c2e9f319a37` → `2275819e7729`
- `15485b53c69f` → `910a5db3f1f3`

## 확인한 통합판 산출물

기준 `devel`은 `5f84083f1ebb7e243411576c63543c8a8c3460e6`이고 검증한 통합판은 `a7c5e280b5ee2b39eddd06d05e5f277b3446a270`입니다.

## 판정

**승인**

Mac의 Native 바인딩에서 저장 스냅샷·검색·세션·백그라운드 완료를 확인했습니다. 같은 제품 소스의 Linux GDB 비정지 검사는 저장과 PDF의 정상 완료·취소 4건에서 보조 스레드가 멈춘 동안 소유 스레드의 타일과 IME 조합 처리를 확인했습니다.

### 확인한 Rust 검사

- `tests/cases/issue_10269_cache_pressure.rs`의 2건이 통과했다.
- `tests/cases/issue_10269_page_cache.rs`의 4건이 통과했다.
- `tests/cases/issue_10269_page_generations.rs`의 5건이 통과했다.
- `tests/cases/issue_10269_section_cell_units.rs`의 2건이 통과했다.
- `tests/cases/issue_10279_region_cancellation.rs`의 1건이 통과했다.
- `tests/cases/issue_10279_visible_regions.rs`의 3건이 통과했다.
- `tests/cases/issue_10346_native_viewport.rs`의 2건이 통과했다.
- `tests/cases/issue_10346_runtime_layout.rs`의 4건이 통과했다.
- `tests/cases/issue_10358_pdf.rs`의 1건이 통과했다.
- `tests/cases/issue_10358_save.rs`의 4건이 통과했다.
- `tests/cases/issue_10358_search.rs`의 8건이 통과했다.

[공개 공통 인쇄 대조군의 제출 TSV 대조](../assets/integration_20261217_unassigned/shared-original-tsv-identity.json) · [4종 15쪽 통합판 증적](pr_10375_review.md#페이지별-증적)

[Linux Native FFI의 저장·PDF 동시 처리 검사](../assets/integration_20261217_unassigned/native-background-ffi.json)

[공통 검증 기록](../assets/integration_20261217_unassigned/README.md)

## Merge 후 contributor PR comment 계획

- 원 head `15485b53c69fde31056afec48444205237fd31c7`의 판정과 실제 확인 범위를 남깁니다.
- 병합한 [통합 PR #10440](https://github.com/edwardkim/rhwp/pull/10440)와 [제출 head CI](https://github.com/edwardkim/rhwp/actions/runs/49896522631)를 연결합니다.
- 위 대조에 사용한 같은 입력·쪽·출력의 비교와 오버레이를 병합 커밋의 고정 URL로 표시합니다.
- 지정 리뷰어의 Comment 리뷰가 남고 리뷰 요청이 해소됐는지 확인한 뒤 원 PR을 종료합니다.
