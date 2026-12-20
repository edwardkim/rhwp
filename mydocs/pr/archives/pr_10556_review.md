# PR #10556 검토 — 한글 2024 열기 암호 HWP의 문서 속성

[원 PR](https://github.com/edwardkim/rhwp/pull/10556) · [이슈 #10549](https://github.com/edwardkim/rhwp/issues/10549) · [릴리즈 준비 PR](https://github.com/edwardkim/rhwp/pull/10559)

## 검토 범위

기여자 chrisryugj의 원 커밋 `7bc74e7857d9344002c2ff91c554389813d3de75`과 #10552의 `98bac0608836f49db8719ac246f0b80b17f98f6c`를 대조했다. 리뷰어는 edwardkim이다. 원 PR의 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/50570279538/job/156047057246)와 CI Impact Policy가 성공했다. 선택 CI로 실행되어 전체 로컬 검사를 병행했다.

#10552 기준의 GitHub 병합 검증 커밋 `716a24076280f186cf4e89648ca056e6449ac73b`에서 최소 글꼴 환경의 Rust 회귀 15,647건이 통과했다. 검사 중 같은 빌드 폴더를 사용해 발생한 CLI 대조 오류를 분리한 뒤 전체 검사를 다시 실행했다.

#10561 병합 뒤 `4c2b23ac86c12319856a49f3b2d947d5c48c139b`와 원 커밋을 다시 통합했다. 최종 기능 마감 커밋 `639681e46226e54836999615e1eae7f1db80f480`의 트리 `4723f8e7dc3cd1a2d4d9db7acb7830b5744822e6`는 두 커밋의 병합 시뮬레이션 결과와 같다. #10559 후보 `d03033d71313845973626e4de54b4436c4211450`에 원 기여를 보존했다. 기여자의 브랜치는 변경하지 않았다.

## 주장과 대조 방법

[저장소 표본](https://github.com/edwardkim/rhwp/blob/7bc74e7857d9344002c2ff91c554389813d3de75/samples/hwp3-sample16-hwp5-2024-password-123456.hwp)은 구역 스트림이 하나다. 일반 문서의 속성은 26바이트이며 해당 표본은 앞 256바이트와 뒤 26바이트가 한 레코드에 있다. 파서와 저장기의 구역 수 갱신, 캐럿 범위 계산이 같은 함수로 필드 시작 위치를 정한다. 282바이트일 때만 시작 위치가 달라진다. 앞부분의 용도나 다른 길이의 레코드 구조로 해석을 확대하지 않는다. 문서 속성 처리에 한정하며 조판 규칙과 출력 좌표는 바꾸지 않는다.

배포된 @rhwp/core 0.9.2로 연 뒤 암호 HWP, 일반 HWP와 HWPX로 각각 저장했다. 새 버전에서는 격리 레지스트리에서 설치한 CLI의 HWPX 내보내기와 최적화 WASM의 편집 후 두 차례 저장·재열기를 대조했다. HWPX의 Contents/header.xml에서 여섯 시작 번호를 읽었다.

| 입력과 처리 경로 | 쪽 | 각주 | 미주·그림·표·수식 |
| --- | ---: | ---: | ---: |
| 원본을 0.9.2 또는 #10552로 변환 | 48830 | 36542 | 각각 6168 |
| 원본을 후보로 변환 | 1 | 1 | 각각 1 |
| 0.9.2가 저장한 일반·암호 HWP를 후보로 변환 | 1 | 1 | 각각 1 |
| 0.9.2가 내보낸 HWPX를 후보로 재저장 | 48830 | 36542 | 각각 6168 |

HWP 세 경로에서 첫 문단 앞에 ‘가’와 ‘나’를 순서대로 삽입한 뒤 캐럿 문자 위치 1과 2, 본문 ‘나가’와 여섯 시작 번호가 보존됐다. HWPX에 잘못된 번호가 이미 명시된 경우 정상 사용자 지정 번호와 구별할 수 없으므로 원본 HWP에서 다시 변환해야 한다.

[집중 회귀](https://github.com/edwardkim/rhwp/blob/7bc74e7857d9344002c2ff91c554389813d3de75/tests/cases/hwp5_2024_password_doc_properties.rs) 6건이 모두 통과했다. 일반 26바이트 표본의 2구역 및 시작 번호 5·7, 앞 256바이트 보존, 편집하지 않은 저장과 반복 저장을 확인했다. 원 PR의 첫 병합 검증본과 최종 후보에서 각각 Rust fmt, 기본 및 WASM Clippy, workspace 빌드와 전체 대상 Clippy를 통과했다.

## 병합 결과

[릴리즈 준비 PR #10559](https://github.com/edwardkim/rhwp/pull/10559)에 원 커밋을 포함했다. GitHub는 원 PR을 `639681e46226e54836999615e1eae7f1db80f480`에서 병합한 것으로 표시한다. [최종 devel 병합](https://github.com/edwardkim/rhwp/commit/57f2b9bf85a6e115b4cead057776c68af639f8cd) 뒤 [이슈 #10549 종료](https://github.com/edwardkim/rhwp/issues/10549#issuecomment-7884254348)를 확인했다. [통합 검토](pr_10559_review.md)에 최종 검증과 적용 범위를 기록했다.
