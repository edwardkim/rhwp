# PR #9932 셀프 리뷰 — v0.9.2 배포 준비

## 판정

승인. 메인테이너가 지정한 `d757ca48428748ac975cc295e2fe4f1bc5e38d22`를 기능 기준으로 삼았으며, 검증한 코드 head는 `3e35c162b82cabafe117da0ec708bdf2035edf17`이다. 원격 `devel`과의 병합 모의 결과는 코드 head와 같은 tree `e26fe1aebb841582f02de5f3973cec35df29f69b`이며 충돌이 없다. [PR #9932](https://github.com/edwardkim/rhwp/pull/9932)

## 변경 검토

- 첫 제출 이후 반영된 기준 빌드 재사용·진단, 브라우저 WASM 캡처 복구, 인라인 로고 중복 보정을 포함했다. 지정된 기능 기준과 후보의 Rust 제품 소스·Studio 구현·GitHub workflow가 같다. 배포 버전·lockfile과 문서를 갱신하고 Archive A가 producer에서 단위 테스트를 실행하는 현행 구조에 맞춰 검사 기대값을 보강했다. [#9916](https://github.com/edwardkim/rhwp/pull/9916) · [#9925](https://github.com/edwardkim/rhwp/pull/9925) · [#9929](https://github.com/edwardkim/rhwp/pull/9929)
- 직전 태그 이후의 1,920개 커밋과 PR 252건으로 기여자 22명과 Dependabot을 대조했다. PDF 개발자 안내, 스토어 자료, 국·영문 릴리즈 노트와 crates.io의 새 버전 3개·기존 공개 버전 11개를 확인했다. [기여자 원장](../../tech/investigations/release-v0.9.2/contributor-ledger.json) · [준비 계획](../../plans/release_0_9_2_20261206.md)

## 검증

- Rust 전체 회귀 14,655건, Native Skia 라이브러리와 지정 통합 모듈 21개의 4,246건, Studio 2,856건과 npm 에디터 38건이 통과했다. 포맷, workspace 빌드, Native·WASM·workspace Clippy와 워크플로 계약 275건이 통과했다.
- 정본 보호 Native·fresh WASM 각 2,023쪽을 확인했다. 공식 하한보다 낮은 239쪽이 속한 문서·렌더러의 전 1,613쪽은 동일 글꼴·Print·DPI의 `d757ca4842` 재빌드와 점수·PNG가 모두 같았다. 새 하락·누락은 0쪽이다. 편람 HWPX Native 383쪽은 공식 하한을 충족했다. 인라인 로고의 대상과 대조군 16개 출력도 기준과 동일하며 같은 줄의 로고 두 개가 각각 한 번 표시됐다.
- Native CLI에서 PDF 쪽 선택과 암호 입력, HWPX 재열기·직접 PDF 내보내기를 확인했다. 후보 WASM을 실제 브라우저가 사용했고 Canvas 비교 및 직접 PDF 호환 검사가 각각 3건 통과했다. 확장·npm·VSIX 포장, AMO 소스 재빌드와 crates.io의 격리 소비 검증도 통과했다. AMO 재빌드는 빌드 경로를 담은 WASM 바이너리 SHA가 다르며 WASM 인터페이스, manifest·서비스 워커와 표본 SVG 10쪽은 같았다.
- 코드 head의 GitHub 필수 검사와 CI Impact Policy가 성공했다. 시작 시 job이 생성되지 못한 정책·취소 이벤트는 실제 제품 실행과 구분했다. 최신 후속 감사가 이 head에 성공 상태를 게시했다. [전체 CI](https://github.com/edwardkim/rhwp/actions/runs/47616716229) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/47616716166) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/47616716181) · [최종 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/47619898197)

## 남은 단계

이 기록 커밋의 필수 검사가 성공한 상태에서 승인받은 `devel` 일반 병합을 진행한다. 코드 스캐닝 #624의 수정은 후보에 있으며 경고 상태는 이후 main에 승격한 동일 커밋의 전체 CodeQL 분석으로 확인한다. main 승격, 태그와 외부 게시는 이후 릴리즈 단계에서 처리한다. [수정 PR #9177](https://github.com/edwardkim/rhwp/pull/9177)
