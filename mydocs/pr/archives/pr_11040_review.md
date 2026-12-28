# PR #11040 검토 — quick-xml 0.42.0 → 0.43.0

## 최종 판정

**메인터너 보정 후 수용 가능** — 원 커밋의 XML 검사 컴파일 오류와 게시 패키지 재사용 문제를 보완했다. XML 출력과 패키지 검증을 통과했다. 두 기여를 포함한 [통합 후보](pr_11040_review_impl.md)의 로컬 검증을 마쳤다. 원 PR의 실패 기록은 유지한다. 원격 제출 승인 후 통합 PR의 필수 검사와 정책 감사 성공을 확인하고 셀프 리뷰와 일반 병합을 진행한다.

## 접수 정보

- [#11040](https://github.com/edwardkim/rhwp/pull/11040)은 Dependabot이 `devel`에 제출한 일반 PR이다. 리뷰어는 `edwardkim`이고 라벨은 `dependencies`, `rust`이다. 닫을 연결 이슈는 없다.
- 원 커밋 `1a698580666bbc992f29cac90cad56a7ecb18017`, 분기점 `9e96b23e110c27bf0a0144466a42d674bc3a4d63`. #11072 병합 후 `devel`과 충돌이 없으며 [통합 검증](pr_11040_review_impl.md)에 원 커밋을 보존했다.
- [원 CI](https://github.com/edwardkim/rhwp/actions/runs/52213039252)의 lint, Native Skia, Archive C가 같은 타입 오류로 실패했다. [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/52213039177)는 성공했다.
- [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/52222795608/job/161494143264)도 `workflow-not-success:CI:failure`로 실패했다. GitHub의 원 PR은 충돌 없이 병합 가능한 상태이지만 해당 커밋의 필수 검사를 통과하지 못했다.

## 변경과 검토 범위

엔진, 차트, 암호화 크레이트가 사용하는 quick-xml을 갱신한다. 전이 의존성의 0.41과 PDF 가져오기 백엔드의 0.42는 각 매니페스트에 따라 남는다. 기존 ZIP 및 cipher 갱신은 유지한다.

1. #8174의 XML 출력 검사에서 `Writer::new_with_indent`의 두 번째 인수 형식이 `u8`에서 `char`로 바뀌었다. 들여쓰기 공백을 문자로 전달했다. XML 선언, 속성, 본문 이스케이프와 빈 요소의 예상 바이트는 그대로다.
2. [소스 검사 규칙](../../manual/crates_io_guide.md)에 따라 이미 게시한 `rhwp-password-crypto 0.1.1`의 아카이브를 재사용할 수 없다. 원본 `c5208776a4d6c53eb228ad240a5253f79934eb19`과 비교해 매니페스트 차이를 확인했다. 0.1.2 후보를 만들고 엔진·CLI의 최소 버전, 잠금 파일과 소스 정책을 함께 수정했다. 실제 배포 전에는 이 패키지를 먼저 공급해야 한다.
3. 외부 Rust 호출 예제에서 `serializer::hwpx::utils::write_xml_decl`에 quick-xml 0.42의 `Writer`를 넘기면 E0308이 발생한다. 엔진과 같은 0.43 타입은 통과했다. [이행 방법](../../manual/crates_io_guide.md#사용자와-지원-계약)을 추가했다. 공식 `serialize_hwpx`, `serialize_hwpx_with_report`의 호출 형식은 유지된다.

## 검증 입력과 결과

[원 검사](../../../tests/cases/issue_8174_hwpx_xml_wire.rs)는 생성된 `regression_suite_028`에 속한다. 두 원 PR을 합친 `8c77231eb8`에서 `cargo check --locked -p rhwp --test regression_suite_028`로 27행의 E0308을 재현했다. 보정 `d4268a7db7`에서 같은 컴파일과 두 검사 모두 성공했다. 검사에 사용한 문자열과 예상 출력은 해당 테스트에 포함돼 있다. 차트 165건과 암호화 2건이 통과했고 `cargo package --offline --locked -p rhwp-password-crypto`로 새 패키지의 포장과 재컴파일을 확인했다.

조판 원칙 검토에서 이 PR의 직접 변경은 XML 의존성과 테스트의 호출 형식이다. 문서별 예외나 레이아웃 보정은 없다. 웹폰트와 최종 검증은 [#11043 검토](pr_11043_review.md) 및 [공통 기록](pr_11040_review_impl.md)에서 구분한다.

## 통합 검토 결과

두 원 커밋을 보존한 [수용 PR #11095](https://github.com/edwardkim/rhwp/pull/11095)의 `84017c08a0`에서 [전체 CI](https://github.com/edwardkim/rhwp/actions/runs/52321514810)와 [정책 감사](https://github.com/edwardkim/rhwp/actions/runs/52326636303)가 성공했다. 원 PR의 검사 결과와 구분해 [통합 셀프 리뷰](pr_11095_review.md)에 보완 범위와 병합 조건을 기록했다.

## Merge 후 contributor PR comment 계획

원 커밋이 병합 이력에 포함됐는지와 Dependabot의 자동 완료 여부를 확인한다. 수동 종료가 필요하면 통합 PR과 병합 SHA를 연결하고, quick-xml 0.43.0 수용과 `d4268a7db7`의 검사·패키지 보완, `72119e90ed`의 이행 안내, XML 출력 2건과 소스 패키지 15종의 결과를 기록한다. 이 의존성 PR에서 제출한 조판 표본은 없다.
