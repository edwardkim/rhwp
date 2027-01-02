# #11352 Lighthouse 비성능 수선 수행계획 (2027-01-02)

base: `a06cdbfc60`. 브랜치 `task/11352-lighthouse-fixes`.

## 감점 대상(실측 노드)과 수선

1. **meta description 부재(SEO)** → `rhwp-studio/index.html`에 추가.
2. **터치 타깃(target-size)**: 상태바 크기·줄간격 화살표 4버튼(`.sb-arrow`,
   14×13.5px, 수직 스택). 데스크톱 조밀 밀도는 의도이므로
   `@media (pointer: coarse)`에서만 24×24px 로 확장 — 터치 환경·Lighthouse
   모바일 에뮬레이션 기준 충족, 데스크톱 UI 불변.
3. **소스맵(valid-source-maps)**: 공개 저장소이므로 숨길 소스가 없다 —
   vite `build.sourcemap: true`. 배포 용량은 .map 요청 시에만 전송.
4. **paste-preventing-inputs(비수정·근거 기록)**: 대상은 에디터 입력 프록시
   textarea — 자체 클립보드 파이프라인(performPaste 경로)이 붙여넣기를 온전히
   처리하므로 사용자 기능 손실이 없다. preventDefault 제거는 편집 클립보드
   경로 회귀 위험만 있어 수선하지 않는다.

검증: 빌드 후 Lighthouse 재측정(SEO·접근성·BP), 두 언어 표시 확인(문구
신설은 meta 뿐 — 카탈로그 비대상 정적 head), npm test·e2e.

## 4. 결과 (2027-01-02)

| 항목 | 판정 |
| --- | --- |
| meta description | 해결 — SEO 82→**91** (감사 0→1) |
| paste-preventing-inputs | 의도적 수용 — 자체 클립보드 파이프라인이 처리 |
| 터치 타깃(target-size) | `@media (pointer: coarse)` 24px 는 **실제 터치 기기에서 적용**되나 Lighthouse 는 데스크톱 크롬의 실제 포인터 능력을 쓰므로 감사 점수에는 미반영. 점수 확보는 버튼 rect 수술(상태바 레이아웃 영향)이라 보류 |
| 소스맵(valid-source-maps) | vite 산출 맵의 매핑 오류("mapping for last column out of bounds")로 감사 통과 불가 — 업스트림 한계. 소스맵 자체는 유지(디버깅 가치, .map 은 요청 시 전송) |

## 5. 부수 성과 — Chrome 159+ CDP 제한 규명과 측정 체계 전환

- Chrome 업데이트(159) 후 WSL2→호스트 CDP 가 전면 불통. 조사 결과
  `--remote-debugging-address` 는 Chromium 에서 제거된 플래그(항상 127.0.0.1
  바인딩)이고, portproxy·ssh 터널 등 비직결 경유도 Chrome 이 연결을 끊는다.
  공식 권고는 Chrome for Testing — WSL 내 puppeteer 크롬(146)으로 측정 체계를
  전환해 Lighthouse·e2e(49/49·headless)가 호스트 의존 없이 동작함을 실증.
- e2e-cdp.md 를 갱신: 1.4 절 제한 경고, 2.1 절 기본 경로를 로컬 headless 로,
  트러블슈팅에 판별법(netstat 크롬 PID 바인딩) 추가.
