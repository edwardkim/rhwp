# #10629 후속 검증 — Chrome 찾기·바꾸기 입력란의 한양 옛한글

2026-12-22 · [구현 계획](../plans/task_m100_10629_find_display_impl.md) · [선행 검증](task_m100_10629_report.md) · [표본](../../tests/fixtures/issue_10629/README.md)

## 결과

`962a25fa1499cf9fce808042050c692f27bca713`에서 [#10632](https://github.com/edwardkim/rhwp/pull/10632)의
혼용 검색은 정상 동작했지만 Chrome의 입력란에서 U+F53A가 네모로 보였다.
구현 `32129970b96580f34fd8a3f7083b80cb88c879ef`에서는 두 입력란에 직접 붙여 넣은 PUA가 옛한글로 표시된다.
아래 그림에서 왼쪽 낱말의 첫 글자는 U+F53A, 오른쪽은 첫가끝 U+1112 U+119E U+11AB다.

| 입력란 | 수정 전 | 수정 후 |
| --- | --- | --- |
| HWP에서 찾을 내용 | ![찾기 수정 전](assets/issue10629/find-display/base-find.png) | ![찾기 수정 후](assets/issue10629/find-display/final-find.png) |
| HWPX에서 바꿀 내용 | ![바꾸기 수정 전](assets/issue10629/find-display/base-replace.png) | ![바꾸기 수정 후](assets/issue10629/find-display/final-replace.png) |

## 표시와 원문 보존

문서 본문과 달리 브라우저 입력란은 원래 코드로 글꼴을 찾는다. 기존 RHWP Old Hangul에는
첫가끝 자모만 있고 해당 PUA의 문자 매핑이 없다. [생성 스크립트](../../scripts/build-find-old-hangul-font.py)가
[엔진 변환표](../../src/renderer/pua_oldhangul.rs)의 각 자모열을 원본 OTF로 조형해 PUA 하나에 대응시킨다.
[입력란 CSS](../../rhwp-studio/src/styles/find-dialog.css)에서만 이 다섯 구간을 사용한다.
[재생성 절차와 고지](../../ttfs/opensource/README.md)를 기록했다. 두 번 생성한 WOFF2는 모두 224,620바이트이며
SHA-256은 `f2739830eed6c374ef06f34e905766f34ba63ee4636ccb5552d80f38325477b8`이다.

- [5,660개 문자 대조표](assets/issue10629/find-display/glyphs.tsv)에서 압축을 푼 글리프의 윤곽 명령·좌표와 전진 폭이 원본을 HarfBuzz로 조형한 결과와 모두 같다. 두 음절을 담은 U+E231의 폭은 1,932이고, 채움 문자 U+F784와 U+F806은 원본에서도 잉크가 없다.
- [Chrome 입력란 대조 32건](assets/issue10629/find-display/fields.tsv)은 HWP·HWPX 각각에서 찾기(0)와 바꾸기(1)에 8개 문자열을 입력한 결과다. PUA(U+F53A), 혼용 낱말, 두 음절(U+E231), 다른 옛한글(U+E1A7)은 두 입력란에서 표시용 글꼴을 선택했다. 첫가끝, 현대 한글과 영문, U+F06C, 미등록 U+E000은 수정 전후 PNG가 일치했다. 32건 모두 문자열과 선택 범위가 유지됐다.
- [브라우저 회귀 검사](../../rhwp-studio/e2e/find-old-hangul-issue10629.test.mjs)에서 U+F53A와 U+E231을 붙여 쓰면 원문 두 문자 뒤에 캐럿이 있다. Chrome 개발자 도구로 확인한 실제 글꼴은 수정 전 Noto Sans KR Thin, 수정 후 두 입력란 모두 RHWP Find Old Hangul이다. 같은 검사가 기준 소스에서 글꼴 판정에 실패하고 수정본에서 통과했다.

## 실행 환경과 검증

WSL의 Chrome 159.0.8154.59에서 외부 웹 글꼴을 끄고 검사했다. 웹 WASM SHA-256은
`8c04e1e49fb643b8dfccc52699464edc466a4fae9e4f5db625cb80c1183280cc`로 양쪽이 같다.

| 검사 | 결과 |
| --- | --- |
| Studio 타입 검사·프로덕션 빌드, Chrome 확장 빌드 | 통과. 두 빌드 모두 같은 글꼴과 OFL 고지 포함 |
| Studio 전체 테스트 | 첫 실행은 자동 저장 지연 검사 1건 실패. 소스 변경 없이 해당 파일 17건, 전체 3,006건 재실행 통과 |
| Chrome 찾기 | 혼용 검색, 첫 클릭과 IME, 편집 후 결과 갱신 3건 통과 |
| HWP·HWPX 저장 및 재열기 | 찾기·한 건 치환·모두 치환·실행 취소 등 40건이 [기존 결과](assets/issue10629/studio-roundtrip.tsv)와 바이트 단위로 일치 |
| [실제 배포용 화면](assets/issue10629/find-display/extension-dialog.png) | Studio와 로컬 Chrome 확장에서 혼용 낱말의 두 입력란을 확인했다. 화면 PNG가 같고, 찾기에서 바꾸기로 Ctrl+C·Ctrl+V 했을 때 U+F53A U+AE00이 보존됐다. |

문서 조판·검색 엔진·파일 직렬화는 그대로다. 한양 변환표 밖의 전용 기호와 브라우저 자체의 페이지 검색 창은 적용 범위에서 제외했다.
Windows와 macOS에서는 이번 입력란을 별도로 실행하지 않았다.

## 성능과 캐시 비용

2026-12-22에 같은 WASM과 Chrome 159를 사용해 [실행별 측정값](assets/issue10629/find-display/performance.tsv)을 기록했다.
Studio는 로컬 배포용 빌드 두 개를 새 브라우저 컨텍스트에서 순서를 바꿔 가며 각 8회 열었다.
Chrome 확장은 수정본을 설치한 브라우저를 6회 새로 실행했다. 표는 중앙값이며, 측정하지 않은 항목은 대시로 표시했다.

| 측정 구간 | Studio 기준 | Studio 수정 후 | Chrome 확장 수정 후 |
| --- | ---: | ---: | ---: |
| 탐색 시작부터 첫 화면 확인까지 | 589.7ms | 583.1ms | — |
| 일반 한글 입력 처리 | 0.4ms | 0.4ms | — |
| 첫 PUA 입력부터 전용 글꼴 준비까지 | — | 36.9ms | 39.2ms |
| 이후 PUA 입력 처리 | 0.4ms | 0.4ms | 0.4ms |

- 첫 화면은 캔버스 또는 시작 카드가 나타나고 시작 버튼이 있으면 누른 직후에 측정했다. 서비스 워커 설치와 문서 열기는 이후에 진행했다. 첫 화면 시간의 차이로 속도 개선을 주장하지 않는다.
- 공개 표본 `mixed.hwp`에서 Ctrl+F2로 찾기 창을 열고, 입력란 전체를 선택한 뒤 문자열을 교체했다. Studio에서는 일반 한글 20회와 첫 PUA 이후 20회, 확장에서는 첫 PUA 이후 5회씩 반복했다. 입력 처리 시간은 `beforeinput`부터 `input` 처리 중 입력란의 경계를 읽은 시점까지다. 실제 화면에 픽셀이 나타나는 시간이나 IME 조합 전체를 측정한 값은 아니다.
- 첫 PUA는 `beforeinput`부터 `FontFace.loaded`가 완료될 때까지 재었다. Studio에서 34.0~43.9ms, 확장에서 37.3~45.6ms가 걸렸다. 첫 표시 때 글꼴이 바뀌는 순간이 보일 수 있다.
- Studio 수정본 8회 모두 서비스 워커가 초기 캐시에 글꼴 파일을 한 번 저장했다. 일반 한글 입력까지 글꼴 상태는 `unloaded`였고, 첫 PUA를 표시한 뒤 `loaded`를 유지했다. 사전 캐시 대상의 중복 URL을 제외한 파일 크기 합은 32,760,352바이트에서 32,985,220바이트로 224,868바이트(약 0.69%) 늘었다. 이 중 224,620바이트가 글꼴 파일이다. 실제 전송량은 서버 압축과 캐시 상태에 따라 달라진다.
