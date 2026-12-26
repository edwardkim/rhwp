# PR #10872 셀프 리뷰 — 변경 추적을 끈 HWP의 현행 본문과 이력 손실 보고

## 최종 판정

**승인**. [수용 PR #10872](https://github.com/edwardkim/rhwp/pull/10872)의 제출본 `8219ed10913b81ea070151dba13acb5671885a12`에서
본문 선택과 저장 보고를 함께 검증했다. 기록만 추가한 커밋의 CI와 최신 기준 병합 검사를 거쳐 일반 병합했다.

## 범위와 근거

- `edwardkim`이 [원 PR #10863](https://github.com/edwardkim/rhwp/pull/10863)의 `jwgo` 님 커밋
  `c279a558227dc33db446b6e88c2ec451c50210ba`을 보존해 제출했다. 별도 리뷰어 요청은 없다.
  [원안의 판정과 반례](pr_10863_review.md)를 확인했다.
- 변경 추적이 꺼지고 기록도 없는데 변경 범위가 남은 구역에서는 현행 본문의 첫 레코드, 글자 모양 참조, 변경 범위를 검사한다.
  변경 추적이 켜졌거나 기록이 있거나 현행 본문이 유효하지 않으면 기존 선택을 유지한다. 조판·분할 및 출력 알고리즘은 그대로다.
- 원안에서는 선택하지 않은 검토 이력을 HWP 저장 시 버리면서도 손실로 보고하지 않았다.
  `3ff511db2a`와 `012e72a5b4`가 원본 구역별로 실제 보존한 이력을 제외하고 `ReviewHistory / MetadataReduced`를 한 번씩 보고한다.
  재열기 후에는 이미 사라진 이력을 다시 보고하지 않는다. 이력을 복원하지는 않는다.
- 구역 분할과 양방향 병합을 검증했다. 두 구역의 첫 구역에 글자와 메모를 추가한 별도 진단에서도
  원본 이력에 메모가 추가된 경우와 이력 자체가 제거된 경우를 구분해 보고했다.
- 공개 구조체 필드를 열거하는 Rust 호출부에서는 새 문서의 `DocInfo`에 `source_viewtext_sections: Vec::new()`,
  새 `SectionSeal`에 `viewtext_source_section: None`이 필요하다. 기존 구역은 읽어 온 값을 유지한다.

## 직접 검증

[원본·인쇄본과 검증 기록](../assets/pr10863/README.md) · [쪽별 측정](../assets/pr10863/measurements.tsv) ·
[저장 대조](../assets/pr10863/native-save.tsv) · [브라우저 저장 대조](../assets/pr10863/browser-save.tsv)

로컬 Rust 회귀 16,142건이 통과했고 기존 43건은 제외됐다. 집중 회귀 28건, Native Skia 집중 27건,
Chrome 저장·재열기 12건이 통과했다. HWP 출력 16쌍에서 원안과 보정본의 바이트가 같았다.
기존에 누락된 이력 손실이 저장 보고에 나타나는지 별도로 검사했다. 최소 글꼴 회귀에서 필요한 기본 웹폰트 두 개와
시각 비교에 명시적으로 공급한 22개 글꼴을 구분했다.

공개 서식 첫 쪽과 한국은행 문서의 쪽수를 직접 확인했다. 한컴 인쇄 대비 96 DPI의 색상 보정 전 2px 실루엣 일치율을 쪽별로 판정했다.
본문 선택 경로에 해당하는 정본 보호 문서는 없었다. 보호 문서 전쪽을 다시 그리지는 않았다.

| 입력 및 확인 위치 | 자동 검토 후보 | 실루엣 | 전체 픽셀 일치율 | 내용 픽셀 일치율 |
| --- | ---: | ---: | ---: | ---: |
| [공개 서식 1쪽 Native](../assets/pr10863/fixture-native-review.png) | 0/4 | 99.99% | 99.12815% | 86.34566% |
| [공개 서식 1쪽 WASM](../assets/pr10863/fixture-wasm-review.png) | 0/4 | 99.99% | 99.12939% | 86.36523% |
| 한국은행 3쪽 Native | 0/5 | 92.56% | 90.69963% | 35.13348% |
| 한국은행 3쪽 WASM | 0/5 | 92.44% | 91.13976% | 37.37464% |

자동 검토 후보 수와 내용 픽셀 일치율은 보조값이다. 공개 서식은 개정일이 한컴 인쇄와 같은 2023. 12. 26.로 돌아왔다.
한국은행 문서는 9쪽에서 발행본과 같은 5쪽으로 돌아왔다. 3쪽 각주 구분선이 14px 낮은 차이는 남는다.
이력만 제거한 대조본을 기준 빌드로 열어 두 렌더러에서 각각 최종 후보와 5쪽의 점수·PNG가 모두 같은 것을 확인했다.
작업지시자는 이 3쪽 차이만 수용했다.

## 제출본 CI와 병합 확인

기준은 `23039c5b2673d7497ff39391a42128abc3108c78`이다. GitHub 임시 병합 `3b280076771d0381c736075d210464592aa05576`의
트리 `5a402389638772a6b3cd907d3bd149cd1338cbd5`는 로컬 모의 병합 및 제출본과 일치했다.
2026년 12월 26일 13시 KST에 검사 33건 성공과 조건부 생략 7건을 확인했다.

- [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/51890983250/job/160440803083)에서 Rust 5개 묶음의 전체 예상 건수와 실제 실행 건수는 모두 15,948건이었다.
  [Native Skia](https://github.com/edwardkim/rhwp/actions/runs/51890983250/job/160432261882), lint와 프런트엔드 검사도 통과했다.
- [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51890983148), [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/51890983058),
  [Adapter](https://github.com/edwardkim/rhwp/actions/runs/51890983060), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/51890983103),
  [인쇄 영수증](https://github.com/edwardkim/rhwp/actions/runs/51890983035)이 성공했다. CodeQL의 새 경고는 없었다.
- [열기 이벤트](https://github.com/edwardkim/rhwp/actions/runs/51890983091)의 정책 실행은 작업 생성 전에 중단됐다.
  [완료 후 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/51893739658)가 같은 제출본과 기준에 대해 전체 검사 성공을 게시했다.

## Merge 후 contributor PR comment 계획

원 기여의 포함 여부를 확인한 뒤 [원 PR](https://github.com/edwardkim/rhwp/pull/10863)에 개정일과 쪽수 개선, 이력 손실 보고 보완 이유를 설명한다.
위 자동 수치와 판독 결과를 구분하고 병합 커밋의 공개 서식 1쪽 Native·WASM 비교 및 겹침 그림을 첨부한다.
한국은행 문서는 원본과 화면의 재배포 제한에 따라 [쪽별 수치](../assets/pr10863/measurements.tsv)를 연결한다.
관련 [#5169](https://github.com/edwardkim/rhwp/issues/5169)와 [#9248](https://github.com/edwardkim/rhwp/issues/9248)은 이미 닫혔다.

## 최종 커밋과 병합

- 셀프 리뷰와 오늘할일만 담은 `c8825617fe2ef2e630d28bd7020d593e30545723`에서 [필수 검사](https://github.com/edwardkim/rhwp/actions/runs/51894019049)와
  [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51894018967)이 모두 제출본 `8219ed1091`의 성공을 재사용했다.
  커밋 검사 12건 성공, 25건 조건부 생략으로 집계됐다.
- 정책 및 이전 실행 정리의 `pull_request_target` 실행은 시작 단계에서 중단됐다.
  [PR 이벤트의 정리 작업](https://github.com/edwardkim/rhwp/actions/runs/51894018951)과 [완료 후 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/51894134825)는 성공했다.
- `23039c5b26`과의 모의 병합에서 공백, 상대 링크와 기존 작업 기록 보존을 확인했다.
  GitHub 임시 병합과 [일반 병합 커밋](https://github.com/edwardkim/rhwp/commit/45ad5b9694fed200f98200524644e9bf12cdf176)의
  트리 `03b02ff057163c379dea347f4ad1295539c5d756`는 로컬 모의 병합과 일치했다.
  [셀프 리뷰](https://github.com/edwardkim/rhwp/pull/10872#pullrequestreview-6512251471)를 게시하고 병합 후 원 기여 커밋이 `devel`에 포함된 것을 확인했다.
- [nextest 실행 시간 자료 갱신](https://github.com/edwardkim/rhwp/actions/runs/51894322773/job/160442801883)에서 병합 커밋과 `sourceMergeSha`가 일치했다.
  후속 문서 반영 전에 `published=true`와 [게시 커밋 `f969d6718b`](https://github.com/edwardkim/rhwp/commit/f969d6718bd606954f349f35867e969f213cb5f3)을 확인했다.
