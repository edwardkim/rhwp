# PR #11095 셀프 리뷰 — quick-xml·libc와 함초롬바탕 공급

## 최종 판정

**메인테이너 보완 후 승인**. [통합 PR #11095](https://github.com/edwardkim/rhwp/pull/11095)의 작성자와 검토자는 `edwardkim`이다. 작업지시자는 검증 성공을 조건으로 셀프 리뷰와 일반 병합, 두 원 PR의 완료 확인을 승인했다. 원 커밋과 원 PR의 실패 기록을 보존했다. 종료할 별도 이슈는 없다.

| 원 PR | 제출 SHA | 검토 결과 |
| --- | --- | --- |
| [#11040](pr_11040_review.md) | `1a698580666bbc992f29cac90cad56a7ecb18017` | quick-xml 0.43.0에 맞춰 XML 검사에서 들여쓰기 문자를 `char`로 전달했다. HWPX 예상 바이트를 유지했다. 의존성이 달라진 `rhwp-password-crypto`를 0.1.2로 준비했다. |
| [#11043](pr_11043_review.md) | `d0527acfce6b18a7fa1928d53b1f51b4c1a9650e` | libc 0.2.192를 반영했다. 두 실행에서 실패한 네 표본의 함초롬바탕 요청을 별도로 검증해 글꼴 주소를 고정하고 요청 결과를 기록했다. |

[통합 검증 원장](pr_11040_review_impl.md)에 원 커밋의 병합 순서와 보완 SHA, 반례와 전쪽 대조를 기록했다. [crate 사용 안내](../../manual/crates_io_guide.md#사용자와-지원-계약)에 따라 저수준 `write_xml_decl`을 직접 호출하는 경우 quick-xml 0.43의 `Writer`가 필요하다. 패키지 게시는 이번 작업에서 수행하지 않았다.

## 코드 검증

기준은 #11072를 포함한 `a124c511325be4b14ee621b1fce71589fdca66c7`, 제출 커밋은 [`84017c08a0d2e1f649e92105725491817181b063`](https://github.com/edwardkim/rhwp/commit/84017c08a0d2e1f649e92105725491817181b063)이다. 2026년 12월 29일 00시 32분 KST에 이 커밋의 결과를 확인했다.

- 로컬에서 Rust 16,451건과 Native Skia 4,262건, Studio 3,115건을 통과했다. Rust의 기본 제외 43건은 통과 수에 넣지 않았다. crates.io 소스 패키지 15종을 점검했다.
- [CI](https://github.com/edwardkim/rhwp/actions/runs/52321514810)의 lint, Native Skia, Frontend package gates, Archive A–E 및 Build & Test가 성공했다. #11060과 #11071에서 반영한 ts-loader 10.0.0, TypeScript 7.1.2, webpack 5.114.4를 유지했다. VS Code Host와 Webview를 빌드했고 Webview의 기존 경고 41건은 남아 있다.
- [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/52321514724), [CodeQL 네 언어](https://github.com/edwardkim/rhwp/actions/runs/52321514820), [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/52321514752), [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/52321514657), [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/52321514605)가 성공했다.
- [초기 정책 실행](https://github.com/edwardkim/rhwp/actions/runs/52321514444)은 작업이 시작되기 전에 `startup_failure`로 끝났다. 이후 [완료 시점 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/52326636303/job/161834780701)가 `mode=full`로 성공했고, 같은 커밋의 `CI Impact Policy` 상태도 `success`였다.

## 실제 글꼴 요청과 출력

글꼴 등록 순서와 조판 규칙은 유지했다. [원본 커밋과 파일 해시](../../../assets/font-rules/evidence/pr-11043-hanbatang.json)를 기준으로 Studio·Native·VS Code와 검사 도구가 같은 주소를 사용한다. 글꼴 프로그램은 배포물에 추가하지 않았다.

- [실제 CI 캡처](https://github.com/edwardkim/rhwp/actions/runs/52321514724/job/161817369953)에서 Chrome 152.0.7946.0의 첫 네트워크 요청은 HTTP 200이고 캐시 응답 27건에도 오류가 없었다. 공개 문서 검사기가 받은 11,613,312바이트의 SHA-256은 `b3192018e3bd4da76b29b0530f71c79fb6f465a2b7cd41308bc38f9a4ae09a6c`였다.
- CanvasKit 8건이 모두 통과했다. CI 산출물의 [Canvas2D와 CanvasKit 화면 16장](../assets/dependabot-11040-11043/readiness-rgba.tsv)을 RGBA로 읽어 #11040과 일치함을 확인했다. [공개 문서 4종의 Native·WASM 8개 결과](../assets/dependabot-11040-11043/public-render.tsv)는 로컬 대조와 화면·인쇄본 픽셀 및 점수가 모두 같았다. 한컴 인쇄 대비 2px 실루엣 최저 일치율은 99.99756%였다.
- 함초롬바탕 요청만 실패시킨 대조군에서 같은 네 검사가 실패했다. 원 실행 당시의 응답 코드와 리전의 인과관계는 확인할 수 없다. 고정 주소도 외부 CDN의 가용성에 의존한다. 정본 보호 문서 24종의 지정 공급 목록에는 이번 웹폰트가 없어 정본 전체 검사는 실행하지 않았다.

## 검토 중 병합된 #11094와의 대조

검사 도중 [#11094](https://github.com/edwardkim/rhwp/pull/11094)가 `devel`의 `3f675c34bf01da88d15f070181b97d0e550f45ad`에 들어왔다. 해당 441개 변경 경로와 이번 33개 경로가 겹치지 않았고, 양쪽 변경을 그대로 포함한 병합 트리는 `a4a8da607e1846ba79da0e749627c9fff1721386`이다. 이 트리에서 두 작업이 함께 사용하는 글꼴 준비와 화면 출력을 추가 검증했다.

- 글꼴 규칙 생성물 검사와 Studio의 호스트 글꼴·렌더러 로딩 검사 24건이 통과했다. 서로 다른 수식 글꼴을 한 쪽에서 준비하고 기본 글꼴을 유지하는 검사도 포함했다.
- 최적화한 WASM과 Studio를 다시 빌드했다. Chrome에서 함초롬바탕의 네트워크 응답 1건과 캐시 응답 27건 모두 HTTP 200이었다. 8개 표본의 실제 렌더러는 각각 Canvas2D와 CanvasKit이었다. 준비 검사 8건이 통과했고 16장 모두 #11040의 RGBA 해시를 재현했다.
- Liberation 글꼴을 포함한 격리 환경에서 첫 표본을 그리는 도중 바탕체 준비 전이라는 콘솔 오류가 한 번 있었다. #11094 반영 전에도 같은 메시지가 있었다. 두 실행의 최종 캡처에서 `actualBackend=canvaskit-default`, `fallbackReason=null`이고 첫 표본 PNG의 SHA-256도 `570ce36458da7b4ae31325c1cb3a0d498087cc610c89f31d90f02d196e684009`로 같았다. 초기 표시 시점의 메시지는 남아 있다.

## 병합 조건

12월 28일에 시작한 검토 기록과 [오늘할일](../../orders/20261228.md)을 문서 커밋으로 제출한다. #11094의 12월 29일 기록은 그대로 보존한다. 최종 커밋의 필수 검사와 정책 감사, 최신 `devel`의 병합 트리와 두 원 커밋을 재확인한 뒤 일반 병합한다. 병합 후 원 PR 두 건의 완료 상태와 실행 시간 자료 게시 결과를 확인한다.
