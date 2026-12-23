# #10689 부분 조판의 잘못된 글꼴 프로그램 처리

- 기준 `0f0eeca90fdb6a8a8c227652cffaa60c79a7e958`, 브랜치 `task/10689-viewport-invalid-font`, [이슈 #10689](https://github.com/edwardkim/rhwp/issues/10689).
- macOS Chrome에서 로컬 글꼴 감지를 활성화했다. `samples/kps-ai.hwp`의 첫 쪽이 요구하는 HY헤드라인M에 대해 `H2hdrM` 프로그램이 반환되며 OTS가 `cmap: Range glyph reference too high (65535 > 16841)`로 거부한다. 같은 오류를 `H2HDRM-variant-2.TTF`의 직접 `FontFace.load()`로 확인했다. 정상 `H2HDRM.TTF`도 직접 로드했다. `대각선샘플4.hwp` 저장소·Downloads 원본은 모두 정상 대조군이다.
- Worker의 `publish()` → `ViewportDocumentFonts.prepare()` → `FontFace.load()` 실패가 `dispatch(open)`을 중단하고 클라이언트의 파일 열기 실패로 전달된다. 다른 정상 face는 계속 설치할 수 있음에도 요청 전체가 중단된다.
- 브라우저의 잘못된 글꼴 프로그램 로딩 오류만 설치 경계에서 기록하고 해당 face를 제외한다. 기존 시스템 글꼴/대체 경로 및 다른 face의 공급을 유지하며 취소·기타 Worker 오류는 전파한다.
- 공개 합성 글꼴의 cmap을 메모리 내에서 손상시켜 실제 Chrome Worker 회귀를 만들고 정상 공급 및 정상 문서 열기·전체 편집기 전환과 대조한다. 실제 설치 글꼴은 저장소에 추가하지 않는다.
