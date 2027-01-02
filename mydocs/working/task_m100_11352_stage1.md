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
