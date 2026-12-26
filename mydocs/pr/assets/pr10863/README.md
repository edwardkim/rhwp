# PR #10863의 본문 선택과 HWP 저장 검증

## 입력과 비교 조건

2026-12-26 KST에 메인테이너가 검증했다. [원 PR의 자료](../untracked-viewtext-history/README.md)와 공급 글꼴·인쇄 조건이 달라 수치는 따로 기록한다.

| 기호 | 의미 |
|---|---|
| `baseline` | 검토 기준인 `devel`의 `23039c5b2673d7497ff39391a42128abc3108c78` |
| `candidate` | 원 PR `c279a558227dc33db446b6e88c2ec451c50210ba`를 기준에 합친 `e67154c3b813b3b939e2f1146505d1f919308752` |
| `final` | 메인테이너가 저장 손실 보고와 회귀 검사를 보완한 `012e72a5b413923bb8af7de4b161a734ab546f74` |

- `fixture`는 [직접 인쇄한 공개 서식](../../../../samples/pr10863/untracked-viewtext-form.hwp)이다. [회귀 검사](../../../../tests/cases/untracked_viewtext_history.rs)의 `document(LEFTOVER)`로 만든 `form`에서 기본 스크립트 저장소만 제거했다. 그 외 8개 스트림의 바이트는 모두 같다. 스크립트 비활성화 전처리를 거친 진단 인쇄본과 아래의 직접 인쇄본은 네 쪽의 래스터와 추출 텍스트가 같다. [스트림 대조와 인쇄본 확인](fixture-identity.json)
- [공개 서식의 기준 PDF](../../../../pdf/pr10863/untracked-viewtext-form-hwp-2020.pdf)는 위 `fixture` 자체를 한컴오피스 2020으로 직접 인쇄한 4쪽이다. [인쇄 영수증](print-receipt.json)에 입력 및 출력 해시, 엔진과 전처리 상태가 있다. 인쇄 전의 개정일과 현행 개정일은 숫자 몇 개만 달라 전쪽 점수 외에 개정일도 대조한다.
- `bok`은 [한국은행 게시물](https://www.bok.or.kr/portal/bbs/B0000502/view.do?nttId=11066408&menuNo=201263)의 HWP와 같은 게시물의 발행 PDF다. [기여자가 기록한 원본과 해시](../untracked-viewtext-history/README.md#실물)를 확인했다. 원본과 화면은 재게시하지 않는다. `bodyonly`는 이 HWP에서 CFB의 `/ViewText/Section0` 스트림만 제거한 진단용 사본이다. `/BodyText/Section0`의 바이트와 기준 PDF를 고정해 현행 본문 자체의 차이를 구분했다.

## 전쪽 대조

Native Skia는 `release-test` 프로필로 빌드했다. 브라우저는 `scripts/wasm-pack-locked.sh --target web`으로 빌드한 최적화 WASM과 Chrome의 Canvas 2D를 사용했다. [공급한 글꼴 22개의 순서와 SHA-256](font-supply.tsv)은 공통이다. Native가 추가로 사용한 웹폰트 캐시 파일은 [실행별 입력과 엔진 해시](sources.tsv)에 기록했다. 실행 위치의 체크아웃과 대조용으로 고정한 실행 파일의 소스를 구분했다. 수치는 `scripts/visual_sweep.py`의 2022 호환 모드, 96 DPI, `--embed-fonts full` 출력에 대해 `--silhouette-only`로 구한 색상 경계 보정 전 2px 실루엣 일치율이다.

[쪽별 수치 및 PNG 해시](measurements.tsv)에서 `NO_REFERENCE`는 기준 PDF에 없는 추가 쪽을 뜻한다. 원래 9쪽이던 기준 빌드는 대응하는 첫 5쪽만 수치화했다. 추가 4쪽이 있는 결과는 실패다.

| 보정본 | 1쪽 | 2쪽 | 3쪽 | 4쪽 | 5쪽 |
|---|---:|---:|---:|---:|---:|
| [공개 서식 Native](fixture-native-silhouette.tsv) | 99.99 | 100.00 | 100.00 | 99.99 | — |
| [공개 서식 WASM](fixture-wasm-silhouette.tsv) | 99.99 | 100.00 | 100.00 | 99.99 | — |
| [한국은행 Native](bok-native-silhouette.tsv) | 100.00 | 99.74 | 92.56 | 100.00 | 98.93 |
| [한국은행 WASM](bok-wasm-silhouette.tsv) | 100.00 | 99.55 | 92.44 | 99.96 | 98.69 |

- **공개 서식** 1쪽의 개정일은 기준 빌드의 2022. 11. 25.에서 인쇄본과 같은 2023. 12. 26.로 돌아왔다. 원 기여와 보정본의 4쪽은 각 엔진에서 모두 같았다. [Native 대조](fixture-native-review.png) · [Native 겹침](fixture-native-overlay.png) · [WASM 대조](fixture-wasm-review.png) · [WASM 겹침](fixture-wasm-overlay.png)
- **한국은행** 원본을 그대로 연 기준 빌드에서는 내용이 섞여 9쪽이 됐다. 과거 이력만 제거한 진단본을 열면 5쪽이다. 원본을 연 원 PR과 보정본, 진단본을 연 기준 빌드 및 보정본 사이의 5쪽은 엔진별로 점수와 PNG 해시가 모두 일치했다.
- **3쪽 한정 수용** 발행 PDF의 각주 구분선은 위에서부터 y=897, 두 엔진은 y=911이었다. 첫 각주 줄이 낮고 이후 간격도 달라 마지막 줄의 위치는 가까웠다. 같은 본문을 기준 빌드로 열어도 재현되는 차이다. 이 1쪽에 한해 두 엔진의 진단 대조 결과가 일치한다는 조건으로 작업지시자가 수용했다. 각주 배치는 수정하지 않았으며 제출 기준과 정본도 유지한다.

## 저장 보고 검증

- [Native 저장 기록](native-save.tsv)은 원본 이력을 압축 해제한 바이트와 실제 저장본을 대조한다. `form`과 `bok` 외에 `kept`는 변경 추적 비트를 켠 대조본, `live-control`은 [#5169의 변경 추적 문서](../../../../samples/issue5169_viewtext_changetracking.hwp)다. `baseline`의 저장 API만 동일한 의존성을 연결한 별도의 진단 빌드를 썼다. 쪽별 비교에는 최적화 빌드를 썼다.
- [브라우저 저장 기록](browser-save.tsv)은 새 브라우저에서 `fixture`, `bok`, `kept`를 열고 `exportHwpWithReport()`의 출력 바이트와 `contentLoss()`를 검사한 결과다. `clean`은 열고 바로 저장, `edit`은 첫 문단 맨 앞에 ‘확인’을 넣고 저장한 경우다. 각 경우의 첫 저장본을 다시 열고 한 번 더 저장했다.
- 구역 분할·병합 검사는 별도의 합성 문서에서 원본 경로와 보존된 스트림을 검사한다. 여기에 페이지 배치의 절대 좌표를 적용하지 않는다.

`ReviewHistory / MetadataReduced` 경로는 `/ViewText/Section0`이다. 원 PR에서 `form`과 `bok`의 첫 저장 4건은 검토 이력을 버리고도 0건을 보고했다. 보정본은 4건 모두 해당 경로를 한 번씩 보고하고 저장본을 다시 열면 보고하지 않는다. 살아 있는 이력의 미편집 저장은 압축 해제한 원본 스트림과 같다. 원 PR과 보정본 간에는 Native HWP 16개가 바이트까지 같았다. Chrome 159에서 원 PR과 보정본 각각 12건을 실행해 공백을 제외한 전체 텍스트, 개정일, 쪽수와 보고를 검사했다. 실제로 텍스트를 삽입한 시나리오에서는 삽입 전후가 달라진 것도 확인했다.

## 재검증 방법

1. [인쇄 원본](print-receipt.json)의 입력과 PDF, 한국은행 게시물의 입력과 PDF를 각각 [실행 목록](sources.tsv)의 해시와 대조한다. `bodyonly`는 원본 CFB의 `/ViewText/Section0`만 제거하고 `/BodyText/Section0` 바이트를 다시 비교한다.
2. 같은 기준에서 `cargo build --locked --profile release-test --features native-skia --bin rhwp`와 최적화 WASM 빌드를 분리한다. 실제 비교에 사용한 실행 파일 해시는 [실행 목록](sources.tsv)에 있다. Native 보정본은 `3ff511db2a`에서 구역 수정까지 적용한 뒤 커밋하기 직전에 빌드했다. 원 PR 병합 트리와 비교한 `git diff`의 `src` 변경분 SHA-256은 빌드 시작 시점과 커밋 `012e72a5b4`에서 모두 `a55b951c43ddc05eea1afee57ac27e30560096813860ad76d28568592b4289a0`이다.
3. 각 입력과 PDF에 대해 `scripts/visual_sweep.py`에 `--hwp`, `--pdf`, `--rhwp-bin`, `--key`, `--out`과 위 설정을 지정하고, 공급 순서대로 `--font-path`를 반복한다. 브라우저만 `--wasm-pkg`를 지정한다. 전체 PNG를 만든 뒤 `--silhouette-only --png-pair`로 각 쪽의 수치와 원본 PNG 해시를 비교한다. 기준 빌드의 초과 페이지를 정상으로 집계하지 않는다.
4. 최소 글꼴 환경에서 `node scripts/rust-test-suite-manifest.mjs --prepare`를 실행한 뒤 `cargo nextest run --locked --cargo-profile release-test --tests -E 'test(untracked_viewtext_history)'`로 회귀 검사를 실행한다. HWP와 HWPX 양쪽으로 편집한 본문을 두 번 저장·재열기하는 동작, HWP 이력 손실 보고, 여러 구역 및 엄격·관대한 CFB 읽기가 포함된다.

## 전체 회귀의 최소 글꼴 환경

시각 대조에 공급한 22개 글꼴과 분리했다. Linux `bwrap`에서 시스템·사용자 글꼴 폴더와 Windows 마운트를 가리고 `RHWP_FONT_PATH`를 해제했다. Fontconfig의 노출 파일은 `ttfs/opensource`의 NotoSansKR-ExtraLight.ttf, NotoSansKR-Regular.ttf, NotoSansSymbols2-Regular.ttf, RHWPOldHangul-Regular.otf, RHWPPublicBatang-Regular.ttf 다섯 개다. 저장소의 공식 가변 글꼴 시험 자원은 직접 읽을 수 있다.

첫 실행은 웹폰트 캐시를 비운 채 네트워크를 차단했다. [#6757 검사](../../../../tests/cases/issue_6757_pdf_font_observation.rs)만 실패했다. [원 구현](https://github.com/edwardkim/rhwp/commit/92b9d73064), [통합 PR #10787](https://github.com/edwardkim/rhwp/pull/10787), [임시 폴더 정리](https://github.com/edwardkim/rhwp/commit/36330a7d0e)를 확인했다. 이 검사는 빈 HWPX에 ‘가나다라’를 넣고 호환 PDF의 글리프와 조판 기록을 대조한다. 변경 추적이 남은 HWP를 읽지 않는다.

격리에서 WSL의 이름 해석 파일을 읽을 수 없어서 기본 웹폰트 두 개도 가져오지 못했다. 이때 조판 글자 4개와 PDF 글리프 8개가 불일치했다. WSL의 이름 해석 파일만 읽을 수 있도록 한 뒤 같은 실행 파일로 기본 웹폰트를 받아 통과했다. 이어 [기본 웹폰트 두 개의 캐시](regression-webfonts.json)만 빈 홈의 기본 캐시 위치에 연결하고 네트워크를 다시 차단했다. 노출 글꼴 목록이 같고 최소 글꼴 사전 검사 및 #6757이 통과한 것을 확인했다. 이 조건에서 집중 검사와 전체 검사를 다시 실행했다. 글꼴 파일은 배포하지 않는다.
