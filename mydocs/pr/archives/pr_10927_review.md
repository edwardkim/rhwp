# PR #10927 리뷰 — UTF-16 길이 검사

## 최종 판정

**메인터너 보정 후 수용 가능**. 오류 길이 두 건에서 읽기 위치를 유지했고, 올바른 네 문자열은 끝까지 읽었다. 검사 유형과 길이의 단위, 입력 바이트와 반환값을 명시했다.

- 누적 순서 1/7. 원 커밋 `cc552c2673141d33d70d405d83e90d49ab88cc3d`을 `c8271ea80bb363515c476e87093265fd15c95e84`에 병합해 보존했다. 일곱 원본은 개별 적용이 가능하다. #10933 통합 시 #10929와 겹친 한국어·영어 카탈로그에서 두 변경을 모두 유지했다.
- 보완 커밋 `cb2899fdb1d7914484a806466b6fa20221a891c6`. [보완 계획](dragonnite1221_20261227_review_impl.md)과 [최종 로컬 검증](../assets/dragonnite1221-20261227/correction/README.md)에 원본과 수정 결과를 구분했다. 수용 대상은 보완을 포함한 통합본이다.

[통합 PR #10952](https://github.com/edwardkim/rhwp/pull/10952)의 코드 제출본 `688d1becef7f199003839762f71d3fc605e8af54`에서 [CI](https://github.com/edwardkim/rhwp/actions/runs/52077614917)와 [최종 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/52080798410)가 성공했다. [셀프 리뷰와 잔여 조건](pr_10952_review.md)에 검사별 범위를 정리했다.

## 보완 전 원 PR 판정

**머지 보류 — UTF-16 길이 검사는 통과했다. 새 검사 파일의 입력과 검증 근거를 첫머리에 보완해야 한다.**

## 접수 정보

| PR | 작성자 | 대상 | 변경 파일 | 줄 변화 | 개별 병합 상태 |
| --- | --- | --- | ---: | ---: | --- |
| #10927 | dragonnite1221-lgtm | devel | 2 | +35 / −1 | MERGEABLE / CLEAN |

- [원 PR #10927](https://github.com/edwardkim/rhwp/pull/10927)은 `dragonnite1221-lgtm:fix/parser-utf16-length-overflow`에서 `edwardkim/rhwp:devel`로 제출했다. GitHub 자동 종료 대상은 없다.
- 일반 PR로 접수했다. 요청된 사용자와 팀이 모두 비어 있어 2026-12-27 14:51:01 KST에 `edwardkim` 단독 지정을 재확인했다. 지정 전후 head는 `cc552c2673141d33d70d405d83e90d49ab88cc3d`로 같다.
- 로컬에서 기준 `5b180ce8d7772227a3bf285ff3c542149c748371`에 개별 병합한 트리는 `82c9992701e325882f20a2d6c2f0b97bf77bf77d`다. 충돌과 공백 오류가 없다.
- 원 커밋을 유지한 로컬 검토본은 `79d825022ccde820aa82ce9fce7105b20946894e`다. #10927 → #10930 → #10928 → #10929 → #10931 → #10932 → #10933 순으로 합쳤다. 이 순서는 검토 재현용이다.

## 검토 범위와 실행 결과

- `ByteReader::read_utf16_string`은 요청한 단위 수를 바이트 수로 변환하는 동안의 넘침과 남은 길이를 확인한 뒤 읽는다. 실패 시 `InvalidData`를 반환하고 위치를 유지한다. 정상 길이에서 디코딩 방식과 짝 없는 서로게이트를 대체 문자로 읽는 동작은 유지된다.
- 제안한 오류 입력 2건과 기존 바이트 리더 검사를 실행했다. 빈 문자열·한글·보조 평면 문자가 있는 문자열·내부 NUL을 포함한 문자열을 정확한 길이로 읽었고 남은 바이트 수는 0이었다.
- 같은 빌드의 Node 바인딩에서 공개 문서 3개에 한글과 이모지를 넣고 HWP·HWPX로 두 번씩 저장해 다시 열었다. 12개 비교에서 첫 문단의 대상 범위와 쪽수가 유지됐다.
- 원 PR 본문의 라이브러리 테스트 위치 설명과 달리 최종 제출에서는 신규 두 사례가 `regression_suite_006`에 등록된다. HWP 문자열을 읽기 전의 경계 검사로, 조판과 페이지 출력의 규칙에는 변경이 없다.

## 증거와 보완 조건

- [검토본과 실행 결과](../assets/dragonnite1221-20261227/README.md)와 [공개 입력의 출처·SHA-256](../assets/dragonnite1221-20261227/inputs.tsv)을 대조했다. 합성 입력은 위 재현 절차를 따른다.
- [비시각 검사 기록 규칙](../../manual/pr_review/visual_fixture_evidence.md#회귀-테스트-파일-첫머리의-측정-근거)에 따라 `tests/cases/parser_utf16_length_overflow.rs` 첫머리에 검사 유형, 갱신 일시, 입력과 기대 동작의 근거, 쪽별 실루엣 측정을 적용하지 않는 이유를 기록한다. 다른 문서의 점수는 인용하지 않는다.
- 검토 과정에서 기여자 브랜치를 수정하지 않았다. 보완 후에는 이 PR의 동작과 변경 범위에 맞는 회귀 검사를 새 커밋에서 재확인한다.

## 최초 검토 시점의 원격 상태

- 제출 SHA의 [CI](https://github.com/edwardkim/rhwp/actions/runs/52054988658)와 [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/52054988623)이 성공했다. `Build & Test`와 `CI Impact Policy`의 최종 상태도 성공이다. GitHub가 원 커밋에 실행한 Rust 검사 결과를 확인했다. 같은 전체 Rust 회귀는 중복 실행하지 않고 변경 경로를 로컬에서 집중 검증했다.
- 초기 `pull_request_target` 실행에 `startup_failure` 기록이 남아 있다. 판정 근거는 현재 원 커밋에 게시된 [정책 감사 결과](https://github.com/edwardkim/rhwp/actions/runs/52057911382)다.
- 로컬 판정과 GitHub 승인 리뷰는 별도다. 원격 댓글·승인 리뷰·병합은 실행하지 않았다. 조치 직전에 최신 기준, 원 head와 검사 결과를 재확인한다.
