# PR #10560 검토 — Native 웹 글꼴 다운로드 선택 기능

## 최종 판정

**승인 — 선택적 다운로드 기능의 로컬 검증 완료.**

## 접수 정보

원 PR [#10560](https://github.com/edwardkim/rhwp/pull/10560), 작성자 `liberlate2025-dotcom`, 원 head `b84f58d03091cc2fe775d1e4698cb3f5752b2f4b`, 검토 base `4c2b23ac86c12319856a49f3b2d947d5c48c139b`, 통합 코드 `b3a648b64b8b420895b372195a5fee0f9521d779`. 리뷰어 `jangster77` 사전 지정. GitHub의 `FIRST_TIME_CONTRIBUTOR`로 첫 기여자 절차를 적용한다. 관련 이슈 없음.

## 구현 검토

`native-webfont-download` 기본 기능은 기존 HTTP 요청, 15초 한도, 리다이렉트 차단 및 다운로드 크기와 SHA 검사를 유지한다. 기능을 끄면 검증된 캐시 조회 이후 네트워크 다운로드가 오류로 종료되며 `ureq` 의존성이 빠진다. 기본 기능의 글꼴 선택 및 배치 계약, HWP/HWPX 저장 경로는 변화하지 않는다. #9433이 함께 적용한 글꼴 DB 재사용은 별도의 증적에 연결한다. 해당 PR 자체의 독립 시각 비교는 비해당이며, 통합 후보의 보호문서 전쪽 검증으로 기본 출력 보존을 확인한다.

`cargo tree --locked -p rhwp -e normal -i ureq --depth 0`은 `ureq v3.6.0` 포함을 확인했다. `--no-default-features`에서는 패키지 미포함에 해당하는 종료 101과 `did not match any packages`를 확인했다. no-default Clippy 통과. 소스 기여를 그대로 적용했고 별도 제품 보정은 필요하지 않았다.

전체 최소 글꼴 nextest 15,667건 통과, 실패 0건, Native Skia 4,257건 통과, Native/fresh WASM 정본 보호 전체 5,264쪽 하락 없음, 기능별 Clippy·workspace build·doc test 모두 통과했다. [공통 검증](../assets/issues-oldest-batch10-20261220/README.md). 원격 CI는 통합 PR에서 확인한다.
