# rhwp — HWP 문서 뷰어 & 에디터 (Chrome/Edge 확장)

## 0.9.3

- 긴 문서의 한글 입력과 다음 쪽 갱신, 손잡이를 이용한 표 크기 조절, HWP·HWPX의 밑줄·취소선 보존을 개선했습니다.
- [변경 내역과 기여자](https://github.com/edwardkim/rhwp/blob/v0.9.3/mydocs/release/release_notes_v0.9.3.md)를 확인하세요. 설치 가능 버전은 스토어의 심사 진행 상황에 따라 다릅니다.

## 0.9.2

- 중첩 표와 그림·링크의 저장 재열기, 메모 편집과 PDF 호환성을 보강한 0.9.2 엔진을 포함합니다.
- 공개 배포와 스토어 심사 상태는 각 스토어에서 확인합니다. [전체 변경과 기여자](../mydocs/release/release_notes_v0.9.2.md)

## 0.9.1

- 표·글꼴·저장 후 재열기와 작은 화면 대화창을 보강한 0.9.1 엔진을 포함합니다.
- 공개 배포와 스토어 심사 완료 여부는 채널별로 확인합니다.


브라우저에서 HWP/HWPX 파일을 바로 열고 편집할 수 있는 확장 프로그램입니다.

## v0.9.0 변경사항

- 중첩 표·쪽을 넘는 표·글상자·셀 안 그림과 머리말/꼬리말 배치를 개선했습니다.
- 그림 이동·셀 그림 삽입·Undo/Redo, 연속 형광펜, 문단 서식과 저장 재열기 보존을 보강했습니다.
- 수식·글꼴 fallback과 큰 표/JPEG 처리 경로를 개선했습니다.
- 공통 엔진의 PDF 가져오기·암호 인증·쪽별 진행률을 제공합니다.
  CLI·Rust·Studio의 사용법과 지원 경계는 [PDF 시작 안내](../mydocs/manual/pdf_developer_onboarding.md)를 참고하세요.
  확장의 웹 링크·다운로드 자동 감지 대상은 HWP/HWPX이며 모든 웹 PDF를 가로채지는 않습니다.
- v0.8.7 대비 manifest 권한·CSP는 동일합니다. 스토어의 0.9.0 게시 완료를 뜻하지 않습니다.

전체 변경과 기여자는 [0.9.0 릴리즈 노트](../mydocs/release/release_notes_v0.9.0.md)에 정리했습니다.

## 특징

- **설치 없이 열기** — 확장 설치 한 번이면 HWP/HWPX 파일을 브라우저에서 바로 열람
- **편집 지원** — 텍스트 입력/수정, 표 편집, 서식 변경
- **인쇄** — Ctrl+P로 인쇄, PDF 저장 가능
- **자동 감지** — 웹페이지의 HWP/HWPX 링크를 자동 감지하고 아이콘 표시
- **개인정보 보호** — 파일이 서버로 전송되지 않음, 모든 처리는 브라우저 내 WASM
- **무료** — MIT 라이선스, 개인/기업 무료
- **광고 없음**

## 설치

- [Chrome Web Store](https://chromewebstore.google.com/detail/pgakpjflombjmehnebnbpnalhegaanag)
- [Microsoft Edge Add-ons](https://microsoftedge.microsoft.com/addons/detail/rhwp/nfkdfobhmanddlhdbclkpoanbccpigcn)

## 사용 방법

### HWP/HWPX 파일 열기

1. **웹 다운로드**: HWP/HWPX 파일 다운로드 시 자동으로 뷰어 탭에서 열림
2. **드래그 & 드롭**: 확장 아이콘 클릭 → 빈 뷰어 탭 → 파일 드래그
3. **우클릭 메뉴**: HWP/HWPX 링크 우클릭 → "rhwp로 열기"
4. **배지 클릭**: 웹페이지의 HWP/HWPX 링크 옆 파란색 H 배지 클릭

### 인쇄

- 파일 메뉴 → 인쇄 또는 **Ctrl+P**
- 인쇄 미리보기 창에서 [인쇄] 버튼 클릭

### 저장

- **Ctrl+S** 또는 파일 메뉴 → 저장
- **HWP 파일**: 같은 파일에 직접 덮어쓰기 (저장 다이얼로그 없음, v0.2.1 부터)
- **HWPX 파일**: 열람·편집·저장 지원. HWPX→HWP 변환 저장도 지원 ([#197](https://github.com/edwardkim/rhwp/issues/197) 완료, v0.8.0 엔진)

## 웹사이트 개발자

공공 웹사이트에 `data-hwp-*` 속성을 추가하면 사용자 경험이 향상됩니다.
자세한 내용은 [개발자 가이드](DEVELOPER_GUIDE.md)를 참조하세요.

```html
<a href="/files/공문.hwp" data-hwp="true" data-hwp-title="공문" data-hwp-pages="5">
  공문.hwp
</a>
```

## 빌드

먼저 저장소 루트에서 [확장용 합본 WASM](../mydocs/manual/chrome_edge_extension_build_deploy.md#확장용-wasm-준비)과
Studio 의존성을 준비합니다. Studio용 분리 본체를 사용하면 확장 빌드가 중단됩니다.

```bash
sh scripts/wasm-pack-locked.sh --target web --release
npm --prefix rhwp-studio ci
cd rhwp-chrome
npm ci
npm run build
```

빌드 결과물은 `dist/` 폴더에 생성됩니다.

### 개발 모드 설치

1. `chrome://extensions` (또는 `edge://extensions`)
2. 개발자 모드 활성화
3. "압축 해제된 확장 프로그램을 로드합니다" → `rhwp-chrome/dist/` 선택

## 변경 이력

### v0.8.7 (2026-10-06)

- TAC 표의 줄 배치와 중첩 표·rowspan의 페이지 분할을 보정했습니다.
- 영어 UI, 하이퍼링크 편집, 찾기 결과 표시와 표 편집을 개선했습니다.
- 문서 입력과 썸네일 처리 경계를 보강하고 다운로드·저장본 자동 열기를 보정했습니다.
- 기존 확장 권한을 유지합니다. 자세한 변경사항은 [전체 변경 이력](../CHANGELOG.md)을 확인하세요.


### v0.8.6 (2026-09-02)

- 최종 파일명이 `.xlsx`인 다운로드는 임시 source URL이 `.hwp`로 끝나거나 HWP MIME을
  제공해도 viewer로 잘못 열지 않도록 최종 파일명·MIME 우선순위를 보강
- 미리보기 압축 해제에 출력 크기 상한과 ZIP metadata·실제 길이 일치 검증을 적용해 과대한
  메모리 사용을 차단
- 조판·폰트·저장 정확도와 편집 기능을 보강한 rhwp core v0.8.6 WASM 번들 반영
- v0.8.4 대비 새 확장 권한 및 새 외부 네트워크 endpoint 없음

전체 프로젝트 변경 이력은 [root CHANGELOG](../CHANGELOG.md)를 참조하세요.

### v0.8.0 (2026-07-26)

> 이번 버전부터 확장 버전을 문서 엔진 버전과 통일합니다 (0.2.8 다음이 0.8.0).

**문서 엔진 대규모 업데이트 (rhwp core v0.8.0)**
- 저장 신뢰성 대공사 — 양식 값·책갈피·누름틀·스타일·표 테두리·수식 속성 등 편집 내용이 저장 시 유실·원복되던 문제 대량 수정
- HWPX 저장 왕복 보존 수십 건 (세로쓰기, 표 겹침, 테두리 입체/그림자, 화살표, 체크박스 상태 등)
- 편집 취소(undo) 정합 — 각주/미주/수식 삽입, 머리말/꼬리말 조작, 표 셀 문단 병합 복원
- 글꼴 처리 일원화·표시 정확도 개선 (1만 건 실문서 검증 쪽수 회귀 0), 손상/악성 파일 파서 방어 강화, 한글 입력 반응성 개선

**확장 자체 변경**
- 설정 저장·복구와 다운로드 자동 열기 방어 강화
- 새 권한 없음, 새 외부 네트워크 endpoint 없음

### v0.2.8 (2026-06-24)

- v0.2.7 후속 핫픽스 — 브라우저/서비스 워커 재시작 후 과거 다운로드 기록이 뷰어 탭을 다시 열던 문제를 시각 검증으로 추가 차단

### v0.2.7 (2026-06-24)

- v0.2.6 핫픽스 — 백그라운드 재시작 시 과거 다운로드 항목 재열림 차단 (onCreated 관찰분만 열기)

### v0.2.6 (2026-06-23)

- rhwp core `0.7.17` WASM 번들 반영
- 뷰어 CSP 준수 보강, 다른 확장과의 다운로드 동작 충돌 정정

### v0.2.5 (2026-06-19)

- rhwp core `0.7.16` WASM 번들 반영
- 로컬 파일 드래그&드롭에 보안 확인 단계 추가

### v0.2.4 (2026-06-06)

**보안 강화**
- service worker의 HWP/HWPX 문서 fetch 경로 sender 검증 보강
- localhost, loopback, private network, link-local, 내부 호스트명 URL 차단
- redirect 이후 최종 URL 재검증 및 `credentials: "omit"` 적용
- 자동 thumbnail 데이터가 page DOM에 직접 노출되지 않도록 hover card 내부 처리 보강
- 새 권한 없음, 새 외부 네트워크 endpoint 없음

**번들 업데이트**
- rhwp core `0.7.15` WASM 번들 반영
- 수식 TAC 흐름, 커서 이동, HWPX 저장 계약 후속 수정 반영

### v0.2.3 (2026-05-26)

**번들 업데이트**
- rhwp core `0.7.13` WASM 번들 반영
- 로컬 `file://` HWP 열기 안내와 중복 다운로드 억제 개선
- HWPX 렌더링/저장 호환성 누적 수정 반영

### v0.2.1 (2026-04-19)

**버그 수정**
- 일반 파일 다운로드 시 마지막 저장 위치가 기억되지 않던 문제 수정 ([#198](https://github.com/edwardkim/rhwp/issues/198))
- 옵션 페이지의 스크립트가 동작하지 않던 CSP 문제 수정 ([#166](https://github.com/edwardkim/rhwp/issues/166))
- 일부 관공서 사이트 (DEXT5 류) 다운로드 시 빈 뷰어 탭이 뜨던 문제 차단
- Windows 환경의 CFB 경로 구분자 오류 수정 (외부 기여 by [@dreamworker0](https://github.com/dreamworker0) — PR [#152](https://github.com/edwardkim/rhwp/pull/152))
- 모바일 드롭다운 메뉴 아이콘/라벨 겹침 수정 (외부 기여 by [@seunghan91](https://github.com/seunghan91) — PR [#161](https://github.com/edwardkim/rhwp/pull/161))
- 썸네일 로딩 스피너 정리 + options CSP 호환 (외부 기여 by [@postmelee](https://github.com/postmelee) — PR [#168](https://github.com/edwardkim/rhwp/pull/168))

**기능 개선**
- HWP 파일을 `Ctrl+S` 로 저장 시 같은 파일에 직접 덮어쓰기 — 저장 다이얼로그가 매번 뜨지 않음 (외부 기여 by [@ahnbu](https://github.com/ahnbu) — PR [#189](https://github.com/edwardkim/rhwp/pull/189))
- HWPX 파일 열람 시 베타 안내 표시 + 저장 비활성화 (데이터 손상 방지)
- 회전된 도형 리사이즈 커서 개선 + Flip 처리 (외부 기여 by [@bapdodi](https://github.com/bapdodi) — PR [#192](https://github.com/edwardkim/rhwp/pull/192))
- HWP 그림 효과(그레이스케일/흑백) SVG 반영 (외부 기여 by [@marsimon](https://github.com/marsimon) — PR [#149](https://github.com/edwardkim/rhwp/pull/149))
- HWPX Serializer 구현 — Document IR → HWPX 저장 (외부 기여 by [@seunghan91](https://github.com/seunghan91) — PR [#170](https://github.com/edwardkim/rhwp/pull/170))
- HWPX ZIP 압축 한도 + strikeout shape 화이트리스트 + 도형 리사이즈 클램프 (외부 기여 by [@seunghan91](https://github.com/seunghan91) — PR [#153](https://github.com/edwardkim/rhwp/pull/153), [#154](https://github.com/edwardkim/rhwp/pull/154), [#163](https://github.com/edwardkim/rhwp/pull/163))
- 제품 정보 다이얼로그의 버전 표시 정상화

**기여자 감사**
이번 배포 주기에 기여해주신 분들: [@ahnbu](https://github.com/ahnbu), [@bapdodi](https://github.com/bapdodi), [@dreamworker0](https://github.com/dreamworker0), [@marsimon](https://github.com/marsimon), [@postmelee](https://github.com/postmelee), [@seunghan91](https://github.com/seunghan91)

### v0.1.1 (이전)

- 초기 공개 베타

## 향후 예정

- **What's New 알림** — 업데이트 시 변경사항을 사용자에게 자동 안내
- **추가 다운로드 핸들러 패턴 지원** — 사용자 보고 기반으로 인터셉터 정확도 향상

## 라이선스

MIT License — Copyright (c) 2026 Edward Kim

## 개인정보 처리방침

[PRIVACY.md](PRIVACY.md) 참조
