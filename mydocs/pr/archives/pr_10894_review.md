# PR #10894 셀프 리뷰 — PDF 가져오기 백엔드의 배포 버전과 API 일치 확인

## 최종 판정

작성자 `edwardkim`이 [PR #10894](https://github.com/edwardkim/rhwp/pull/10894)를 검토했다.
작업지시자가 승인한 범위에서 최종 커밋의 필수 검사와 최신 기준과의 병합 검증을 조건으로 일반 병합에 동의한다.
공개 레지스트리 배포는 이번 작업에서 제외한다.

## 검토 대상

- 기준 `devel`은 `71afaa4498939f0fa84e8373457c0fe80152f6c0`이다.
- 코드 제출본은 `a992705bbb3c73428e3b3baccaf230cc524a24f7`이다.
- [#10887](https://github.com/edwardkim/rhwp/pull/10887)에서 발견한 기본 기능 컴파일 오류 5건을 재현했다.
  저장소에서 경로로 연결한 백엔드와 Cargo 포장 후 선택한 공개본 `0.3.78-rhwp.2`의 소스 파일 8개가 달랐다.
  공개 기준 `981ce66b41`에는 [#10616](https://github.com/edwardkim/rhwp/pull/10616)과
  [#10624](https://github.com/edwardkim/rhwp/pull/10624)에서 반영한 API가 없다.
- `PdfImageHandle`의 `consecutive_indexed_strip`과 `decode_indexed_strips` 호출에서 E0599가 2건,
  `FontInfo::type3_empty_unicode` 접근에서 E0609가 3건 발생했다.

백엔드와 루트의 정확한 의존성 버전을 `0.3.78-rhwp.3`으로 맞추고 두 잠금 파일과 고지, 배포 안내를 확인했다.
이전 공개본의 재사용 지정을 해제했다. [소스 사전 검사](../../../scripts/crates_io_source_preflight.py)는
재사용 대상으로 남은 패키지에 현재 포장 규칙을 적용해 공개 기준과 후보의 파일 목록, Git 객체와 파일 모드를 대조한다.
기준 커밋을 읽을 수 없는 환경에서도 검사가 실패하므로 실행 전에 해당 이력을 확보해야 한다.
Rust 소스와 조판 구현은 그대로다.

## 로컬 검증

Rust와 Cargo 1.93.1에서 읽기 전용 로컬 레지스트리를 사용했다. 루트 `rhwp 0.9.3`은 9,692,464바이트,
`rhwp-pdf-import-backend 0.3.78-rhwp.3`은 6,988,041바이트, `rhwp-svg2pdf 0.13.0-rhwp.2`는 59,497바이트다.
가져오기 백엔드의 소스 420개가 저장소와 같고 독립 소비자의 잠금 파일에 세 패키지의 체크섬이 일치했다.

| 검사 | 결과 |
| --- | --- |
| 압축을 푼 루트의 기본 기능 | 컴파일 오류 5건에서 0건으로 개선 |
| 새 소비자의 기본 빌드와 잠금 파일 고정 검사 | 경로 의존성과 patch 없이 통과 |
| 최소 기능과 wasm32-unknown-unknown | 라이브러리 컴파일 검사 통과 |
| 배포 관련 검사 | 소스 검사 14개 크레이트, 패키징·릴리즈 58건, 워크플로 연결 4건 통과 |
| 최소 글꼴 환경의 PDF 회귀 | 5건 통과. 공유 ToUnicode, 색인 이미지 복원, Type3 문자와 전각 공백 보존 확인 |

### 검증 입력 커밋 확인

두 입력은 코드 제출본에 포함되어 있고 회귀 검사에 공급한 파일과 SHA-256이 같다.
공유 ToUnicode 검사는 코드에서 입력을 생성한다.

- [색인 이미지와 Type3 합성 PDF](../../../pdf/issue10154/synthetic-strips-type3.pdf)의 SHA-256은
  `cbc9bcd8a8f68872ced814e5900128faf7ced43d793dcf109afe7aef0c9bd6a3`이다.
  32×48 이미지와 문자 A가 복원되고 빈 유니코드 매핑을 가진 B와 C가 노출되지 않았다.
- [전각 공백 PDF](../../../samples/issue7957/resource-limit.pdf)의 SHA-256은
  `b5dd80e561c055c028b5297c7b5ad04c1c1de6de6b246282635b5915680e11e7`이다.
  43쪽의 전각 공백이 HWP와 HWPX 저장 후 다시 열어도 유지됐다.

## 원격 검증과 남은 조건

[코드 CI](https://github.com/edwardkim/rhwp/actions/runs/51939108581)의
[Build & Test 집계](https://github.com/edwardkim/rhwp/actions/runs/51939108581/job/160594642091)에서
준비한 Rust 회귀 15,950건과 분할 실행 합계가 같았다. Native Skia, lint와 프런트엔드 패키지 검사가 성공했다.
[왕복 검사](https://github.com/edwardkim/rhwp/actions/runs/51939108569),
[CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51939108539),
[어댑터 비교](https://github.com/edwardkim/rhwp/actions/runs/51939108591),
[인쇄 영수증 색인](https://github.com/edwardkim/rhwp/actions/runs/51939108486)과
[Native·브라우저 렌더링 비교](https://github.com/edwardkim/rhwp/actions/runs/51939108573)도 성공했다.

초기 정책 컨트롤러에서 작업 시작 전 `startup_failure`가 발생했다.
검사 완료 후 [최종 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/51943350947)가 위 기준 커밋으로 성공했다.
검토 기록과 오늘할일만 추가한 뒤 최종 필수 검사, 실제 검사 재사용 판정과 최신 병합 트리를 확인한다.

## 다음 배포 전 확인 사항

두 PDF 의존 크레이트를 새 루트 버전보다 먼저 게시하고 공개 레지스트리에서 독립 소비를 검증해야 한다.
현재 공개된 `rhwp 0.9.3`은 변경하지 않았다. `rhwp-ooxml-chart 0.1.3` 공개본과 저장소의 소스 3개 차이도 별도로 확인해야 한다.
