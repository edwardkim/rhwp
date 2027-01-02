# #11365 Studio production 확인 환경 수행계획 (2027-01-02)

base: 최신 devel. 브랜치 `task/11365-studio-prod-env`. 설계는 이슈 본문(수용안).

## 단계

- S1: `scripts/studio_prod_refresh.py` — ① 상태 파일(`output/` 아래,
  ignored)에 마지막 wasm 빌드 source SHA 기록 ② `git diff --name-only`
  로 rs/Cargo 변경 감지 ③ 변경 시 OS wrapper 로 본편(분리 features)·
  pkg-pdf 빌드(+stale 재링크 touch) ④ `npx vite build` ⑤ 산출 요약.
  `--serve` 로 preview(7701) 기동, `--force-wasm`·`--skip-wasm` 탈출구.
- S2: dev_environment_guide 에 「production 확인 환경」 절(포트 규약·사용법·
  PWA 하드 리로드·OS별 상시화 부록) + e2e-cdp.md 의 7701 언급 정합.
- S3: 검증 — 3경로 실측은 Linux(WSL)만 가능하므로 Linux 에서 전 단계 실행
  검증, Windows/macOS 는 wrapper 분기 코드 검토와 기존 wrapper 쌍의 검증
  실적에 의존(문서에 명시). npm test·tsc 게이트.

## 4. 결과 (2027-01-02)

- S1 스크립트 실측(Linux/WSL): ① 초기 실행 — 전체 경로(wasm 본편 분리
  구성+pkg-pdf+vite build+분리 검증+요약, state 기록) 성공: pkg 23.29 MiB
  (sha 15cfadba…)·pkg-pdf 19.85 MiB(sha 5dd5af5b…). ② 재실행 — 엔진 변경
  없음 감지로 wasm 생략, vite build 만 수행. --serve/--force-wasm/--skip-wasm
  은 코드 경로 단순(동일 함수 재사용).
- Windows/macOS 는 wrapper 분기(`wasm-pack-locked.ps1`/`.sh`)가 기존
  measure_render_diff_wasm.py 와 같은 패턴이라 그 검증 실적에 의존(문서 명시).
- S2: dev_environment_guide 에 「production 확인 환경」 절(포트 규약 7700/7701·
  사용법·PWA 하드 리로드·OS별 상시화 부록).
