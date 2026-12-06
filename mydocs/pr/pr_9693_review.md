# PR #9693 리뷰 — 복원한 외부 그림의 저장 형식

## 최종 판정

**메인테이너 보정 후 수용 가능.** 원 제출본은 PNG 외부 링크에 유효한 SVG를 주입하면 SVG를
렌더링하지만 HWPX에 `BinData/image1.png`와 `image/png`로 기록했다. 보완본은 내장 파일명과
MIME을 실제 SVG 형식으로 기록한다. [#9690](https://github.com/edwardkim/rhwp/issues/9690)의
저장 계약을 확인했으며, 보완 head의 GitHub 필수 검사 성공을 병합 조건으로 둔다.

## 접수 정보

- [원 PR #9693](https://github.com/edwardkim/rhwp/pull/9693) · turbobit · 원 head
  `aedceb0c2c5c0beb31f2ceb894492a81582532d2` · `edwardkim` 리뷰어 지정 API 확인 2026-12-01 09:08:43 KST.
- [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46538631307/job/142286883849) ·
  [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46543202592) 성공.
- 실제 코드 검토 후보는 `d9bc8ac7eb2356cf9de2f0aecc62262535d82be8`다. #9688까지 병합한
  `devel` `4a2f39fe2e7ed4109761affb327eae7e04228667`에 원 head를 충돌 없이 병합했다.
  그 뒤의 devel `06db483492334f6042bb0cabd8a6dc5fa8bd0055`는 이 기준과 제품·테스트 파일이 같다.

## 검증과 원인

- HWPX에 PNG 외부 링크를 하나 둔 합성 문서를 사용했다. 명명·키로 PNG·BMP·GIF·JPEG·TIFF를
  주입하는 기여자 집중 검사 2건은 통과했다. 두 저장 형식의 20조합에서 실제 바이트·확장자를 대조한다.
- 같은 합성 입력에 2×3 SVG를 실제 키로 주입했다. SVG 렌더러가 `data:image/svg+xml`을 내보냈고,
  내장 파일의 바이트도 주입한 SVG와 같다. 다만 `Contents/content.hpf`가 PNG 이름과 MIME을 쓴다.
  추가한 로컬 진단 1건은 다음 독립 기대값에서 실패했다.
  - 실제 `BinData/image1.png`
  - 기대 `BinData/image1.svg`와 `image/svg+xml`
- #9693을 넣기 전 제품 `devel`과 내용이 같은 최적화 WASM의 실제 재현에서도
  `BinData/image1.png / image/png`에 동일 SVG가 저장됐다. 기존 문제이며 #9693이 바꾸지 않은 경계다.
- 원인은 `Document::inject_external_image_data`가 신호를 검사한 뒤 다섯 래스터 형식만 저장 확장자로
  변환하고, 인식한 SVG에서도 기존 PNG 링크 확장자를 계속 쓰는 데 있다. HWPX 쓰기는 `svg` 확장자의
  MIME을 이미 `image/svg+xml`로 지원한다.
- 검증 범위는 자원 바이트와 패키지의 형식 표기다. 조판 계산을 수정하는 변경은 없다. 실행한 Native
  `release-test` 3건 중 기여자 검사 2건은 통과, 추가 SVG 진단 1건은 실패했다.
  진단 테스트는 로컬 패치로 보존했고 검토 파일에서는 원 기여 상태를 복원했다.

## 보완 범위

공통 외부 그림 주입에서 기존 지원 SVG의 형식을 올바르게 선택하도록 보완하고, 이름과 키 주입을 HWPX
저장·재열기·재저장으로 확인한다. 기존 다섯 형식과 이웃 자원·렌더링 보존 회귀도 다시 실행한다.

## 메인테이너 보완

- 보완 커밋 `51dc71bfc118677897e75f7438827a2e900f9970`은 감지된 SVG에 저장 확장자 `svg`를
  선택한다. HWPX writer는 기존 확장자 표를 사용해 MIME을 `image/svg+xml`로 기록한다.
- 원 기여의 두 저장 계약 검사에 SVG를 추가했다. PNG·BMP·GIF·JPEG·TIFF·SVG의 파일명/키 주입과
  HWPX 및 HWPX 내장 후 HWP 저장을 대조했다. Native에서 24개 조합이 모두 통과했다.
- Chromium 155의 수정 전 대조본에서는 두 주입 방식 모두 SVG가 Canvas에 그려지지만 HWPX를
  두 차례 저장해도 내장 파일명이 `.png`로 남았다.
- 보완은 최신 `devel` `06db483492334f6042bb0cabd8a6dc5fa8bd0055`를 반영한 원 기여 이력
  위에 쌓았다. 보완 커밋을 이 기준과 병합해 같은 트리가 나오는 것을 확인했다.
- 최소 글꼴 환경에서 `release-test` 전체 회귀 14,393건이 통과했고 45건은 기존 설정으로
  제외됐다. 초기 실행에서 sparse checkout이 누락한 문서를 복원한 뒤 그대로 재실행했다.
- Rust 포맷, Native 및 WASM Clippy, 워크스페이스 빌드·전체 타깃 Clippy, Rust suite 계약
  24건과 최신 `devel` 기준 suite manifest 검사가 통과했다.
- `scripts/wasm-pack-locked.sh --target web --release`로 새로 빌드한 WASM을 Chromium
  155.0.8059.79에 로드했다. 두 주입 방식에서 최초 저장과 재열기 후 재저장으로 만든
  HWPX 4개 모두 `BinData/image1.svg`, `image/svg+xml`, 내장 플래그와 SVG 바이트가 일치했다.
  재열기 전후의 SVG 문자열과 Canvas PNG가 같았고, Canvas PNG는 보정 전 대조본과도 같다.
  원본 SVG SHA-256은 `5f2e722809a78efc4e011d03826f96329b06dd256cec2dbdefff6415de2ce222`,
  Canvas PNG SHA-256은 `072dcb11d5734d8c2c3cc332de53f2249adbf873158f49cf00c093c0402633c0`이다.
