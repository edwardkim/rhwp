# #11307 WASM 크기 절감 R1 — PDF 가져오기 lazy 분리 수행계획 (2027-01-01)

base: `a28e2f4061`. 브랜치 `task/11307-wasm-size-r1`.

## 1. 실측 근거

- A(default) 37.22 MiB / B(no-pdf) 27.06 MiB — **PDF 계열 델타 10.16 MiB(27.3%)**,
  gzip 전송 기준 −3.41 MiB. (cargo release 산출물, wasm-bindgen·wasm-opt 전)
- twiggy 모듈 집계(A−B): pdf_oxide +1.43M, rhwp::parser::pdf +1.04M,
  hayro_jbig2 +0.23M, regex_automata +0.23M 직접분 ~3M. 나머지 ~7M는
  .rodata +1.68M·core +1.22M·무접두 +0.69M·이름섹션 +0.57M·serializer +0.47M 등
  제네릭 단형화·데이터 테이블로 분산 — **기능 게이트 제거만이 전량 회수 가능**
  (심볼 단위 절제로는 회수 불가).

## 2. 설계 — HWPX 중계형 분리(선택안)

PDF 가져오기를 **독립 wasm 모듈 `rhwp_pdf.wasm`(PDF→HWPX 변환기)**로 분리한다.

- 메인 `rhwp_bg.wasm`: `--no-default-features … --features wasm-api,…`(PDF 제외)로
  빌드 — 첫 로드 전송 −3.4 MiB.
- `rhwp_pdf.wasm`: 신설 thin crate(예: `crates/rhwp-pdf-wasm`)가 pdf_oxide 경로를
  감싸 `PDF bytes → HWPX bytes`만 노출. 변환 결과 HWPX는 메인 엔진의 일반 열기
  경로로 넘긴다. **IR 직렬화 경계를 새로 만들지 않고 기존 저장 포맷을 중계 계약으로
  사용** — 코어 로직 중복과 경계 드리프트를 피하는 핵심.
- Studio: `hasPdfImportCapability`가 이미 "지원 없음" 분기를 갖고 있다.
  pdf-open 경로에서 PDF 감지 시 `rhwp_pdf.wasm`을 lazy import(+로딩 진행 UI),
  변환 후 일반 open. 실패(네트워크·미배포)는 기존 capability 부재 UX로 수렴.
- CLI·native·MCP(`hwp_import_pdf`): 변경 없음 — native 빌드는 default 유지.
  npm 패키지도 현행 단일 full 빌드 유지 여부를 S2에서 결정(호환 우선이면 유지).

대안 비교: (b) full wasm 교체 로드는 세션 재초기화·상태 이전이 필요해 기각.
(c) IR 경계 직렬화는 계약 신설·코어 중복으로 기각.

## 3. 리스크·선행 검증

- **R-1: `rhwp_pdf.wasm` 자체 크기** — PDF→HWPX 변환기가 rhwp 모델·serializer를
  끌고 오는 양을 S1에서 먼저 실측한다. 델타 10.16M보다 크게 나오면(중복 심화)
  분리 손익을 재보고한다.
- R-2: 변환 충실도 — 중계 HWPX가 기존 직결 경로와 동일한 Document를 만드는지
  round-trip 대조(기존 pdf import 회귀·ir-diff).
- R-3: 빌드 파이프라인 — deploy-pages·wasm-pack-locked·verify_release_wasm에
  두 번째 모듈 추가.

## 4. 단계

- S1: thin crate 신설 + 빌드 실측(R-1 판정 게이트) — **크기 보고 후 계속/중단 판단**.
- S2: Studio lazy 로더·capability 연동 + 진행 UI + i18n(한/영).
- S3: 검증 — pdf 열기 e2e(CDP)·ir-diff 동일성·크기 게이트(메인 wasm ≤ B+오차)·
  Lighthouse 재측정. PR은 별도 승인.
