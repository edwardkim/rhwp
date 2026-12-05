# PR #9881 리뷰 — 배포용 HWPX 오류 분류

## 최종 판정

메인터너 보정 후 수용 가능 — #8561 배포용 HWPX 오류 분류의 로컬 검증 완료. 배포 문서 열기는 계속 추적한다.

최종 통합 코드 `b454cc204a2313ddbf70f38b4df6a2c14e763137`를 검증했다. 필수 원격 CI를 확인한 뒤 병합한다.

## 접수와 체리픽

- [원 PR #9881](https://github.com/edwardkim/rhwp/pull/9881) · planet6897 · 원 head `8e161303bd98d6e7939110e19a574654ca9186ad` → `8c2dcf214e`. 충돌 없이 적용했다.
- [#8561](https://github.com/edwardkim/rhwp/issues/8561)의 사용자 안내를 개선한다. 비밀번호 HWPX 오류 인식은 #1946의 `8a89b171dc`에서 도입했다.

## 주장과 실제 문서 확인

실제 배포용 문서 3건과 배포 표시가 없는 암호 문서 1건의 `Contents/content.hpf`와 ODF manifest를 대조했다. 후보 Native CLI와 새 WASM에서 비밀번호를 전달하지 않은 경우와 시험용 값을 전달한 경우를 각각 실행했다.

| 문서 식별자 | 루트 배포 표식 | 최종 동작 |
| --- | --- | --- |
| 156644057, 156672807, 156711328 | `distribution=1` | `HWPX_DISTRIBUTION_UNSUPPORTED` |
| 156560319 | 표식 없음 | 기존 비밀번호 요구·오입력 오류 |

메인터너 보정 `c9f3f04096`에서 첫 XML 시작 요소와 속성을 실제 XML 파서로 읽게 했다. 속성 내 `>`와 등호 주위 공백이 있는 정상 표기는 원 코드에서 새 분류를 놓쳤고 보정 후 두 열기 경로에서 통과했다. 기존 비밀번호 HWPX와 `distribution=0` 대조군도 검사했다.

문서 열기 오류 분류가 검토 대상이다. 배포용 HWPX를 여는 기능은 #8561에서 계속 추적한다. [Native 검증 영수증](../assets/issue9878_storage_integration/native-contracts.json) · [WASM 영수증](../assets/issue9878_storage_integration/browser-contracts.json)

[정책·회귀·입력 검증 영수증](../assets/issue9878_storage_integration/validation.json)

## Merge 후 contributor PR comment 계획

독립적으로 확인한 문서 ID와 출력 분류, 정상 XML 표기에 필요한 메인터너 보정 SHA를 적는다. 배포용 HWPX 열기는 #8561에서 계속 추적한다.
