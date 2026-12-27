# PR #10928 리뷰 — Safari 문서 미리보기

## 최종 판정

**메인터너 보정 후 수용 가능**. 기여자의 콘텐츠 스크립트를 유지하고 미리보기 출처별 관측과 검사 근거를 기록했다. Node 4건을 다시 실행했다. WKWebView 검증은 동일한 제품 코드에 대한 최초 검토 결과를 사용했다.

- 누적 순서 3/7. 원 커밋 `4a0ec805e64889c92cfccce6d0f29654155373cb`을 `27be5d526de06c40db4c334b3c25817720bfcba5`에 병합해 보존했다. 일곱 원본은 개별 적용이 가능하다. #10933 통합 시 #10929와 겹친 한국어·영어 카탈로그에서 두 변경을 모두 유지했다.
- 보완 커밋 `cb2899fdb1d7914484a806466b6fa20221a891c6`. [보완 계획](dragonnite1221_20261227_review_impl.md)과 [최종 로컬 검증](../assets/dragonnite1221-20261227/correction/README.md)에 원본과 수정 결과를 구분했다. 수용 대상은 보완을 포함한 통합본이다.

[통합 PR #10952](https://github.com/edwardkim/rhwp/pull/10952)의 코드 제출본 `688d1becef7f199003839762f71d3fc605e8af54`에서 [CI](https://github.com/edwardkim/rhwp/actions/runs/52077614917)와 [최종 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/52080798410)가 성공했다. [셀프 리뷰와 잔여 조건](pr_10952_review.md)에 검사별 범위를 정리했다.

## 보완 전 원 PR 판정

**머지 보류 — 미리보기 표시와 캐시 재사용은 통과했다. 새 검사 파일의 입력과 검증 근거를 첫머리에 보완해야 한다.**

## 접수 정보

| PR | 작성자 | 대상 | 변경 파일 | 줄 변화 | 개별 병합 상태 |
| --- | --- | --- | ---: | ---: | --- |
| #10928 | dragonnite1221-lgtm | devel | 2 | +119 / −6 | MERGEABLE / CLEAN |

- [원 PR #10928](https://github.com/edwardkim/rhwp/pull/10928)은 `dragonnite1221-lgtm:fix/safari-thumbnail-source-validation`에서 `edwardkim/rhwp:devel`로 제출했다. GitHub 자동 종료 대상은 없다.
- 일반 PR로 접수했다. 요청된 사용자와 팀이 모두 비어 있어 2026-12-27 14:51:04 KST에 `edwardkim` 단독 지정을 재확인했다. 지정 전후 head는 `4a0ec805e64889c92cfccce6d0f29654155373cb`로 같다.
- 로컬에서 기준 `5b180ce8d7772227a3bf285ff3c542149c748371`에 개별 병합한 트리는 `f90a55b30c90cab3209f8f539623f8987350c32b`다. 충돌과 공백 오류가 없다.
- 원 커밋을 유지한 로컬 검토본은 `79d825022ccde820aa82ce9fce7105b20946894e`다. #10927 → #10930 → #10928 → #10929 → #10931 → #10932 → #10933 순으로 합쳤다. 이 순서는 검토 재현용이다.

## 검토 범위와 실행 결과

- `rhwp-safari/src/content-script.js`의 페이지 속성, 배경 응답, 캐시 경로가 이미지 삽입 전에 같은 정규화 함수를 사용한다. 조판·인쇄·문서 저장에는 관여하지 않는다.
- JavaScript 파일 5개의 구문 검사와 `node --test rhwp-safari/src/content-script-security.test.js` 4건을 통과했다. 로컬 Chrome 159에서 기준과 후보 각각 정상 URL·이미지·캐시 5건, 문서별 최초 표시와 재사용 6건을 통과했다. HWP의 GIF와 HWPX의 PNG가 표시됐고 미리보기가 없는 문서는 카드만 표시했다.
- macOS 27.2.1의 비영구 WKWebView에서 기준과 후보 각각 3건을 확인했다. 페이지에 포함된 PNG는 후보가 직접 표시해 배경 추출 호출이 1회에서 0회로 줄었다. 별도 합성 ZIP의 800×600 미리보기는 최초 1회 추출하고 다시 가리켰을 때 캐시를 썼다. 실제 이미지 디코딩과 대체 문구, `no-referrer`를 확인했다.
- 오프스크린 WebKit에서 포인터와 확장 메시지 전달, 파일 공급은 모의 처리했다. Safari 앱에 패키지를 설치해 실행하는 검사는 하지 않았다.
- 설명 정정 권고. 기준 버전도 배경에서 받은 정상 PNG를 표시한다. 페이지에 이미 있는 PNG를 재사용하고 이미지 대입 전에 허용 형식을 확인하는 것이 실측된 변화다.

## 증거와 보완 조건

- [검토본과 실행 결과](../assets/dragonnite1221-20261227/README.md)와 [공개 입력의 출처·SHA-256](../assets/dragonnite1221-20261227/inputs.tsv)을 대조했다. 합성 입력은 위 재현 절차를 따른다.
- [비시각 검사 기록 규칙](../../manual/pr_review/visual_fixture_evidence.md#회귀-테스트-파일-첫머리의-측정-근거)에 따라 `rhwp-safari/src/content-script-security.test.js` 첫머리에 검사 유형, 갱신 일시, 입력과 기대 동작의 근거, 쪽별 실루엣 측정을 적용하지 않는 이유를 기록한다. 다른 문서의 점수는 인용하지 않는다.
- 검토 과정에서 기여자 브랜치를 수정하지 않았다. 보완 후에는 이 PR의 동작과 변경 범위에 맞는 회귀 검사를 새 커밋에서 재확인한다.

## 최초 검토 시점의 원격 상태

- 제출 SHA의 [CI](https://github.com/edwardkim/rhwp/actions/runs/52038582266)와 [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/52038582227)이 성공했다. `Build & Test`와 `CI Impact Policy`의 최종 상태도 성공이다. 프런트엔드 패키지 검사 대상이다. Rust 엔진 변경은 없다.
- 초기 `pull_request_target` 실행에 `startup_failure` 기록이 남아 있다. 판정 근거는 현재 원 커밋에 게시된 [정책 감사 결과](https://github.com/edwardkim/rhwp/actions/runs/52040656007)다.
- 로컬 판정과 GitHub 승인 리뷰는 별도다. 원격 댓글·승인 리뷰·병합은 실행하지 않았다. 조치 직전에 최신 기준, 원 head와 검사 결과를 재확인한다.
