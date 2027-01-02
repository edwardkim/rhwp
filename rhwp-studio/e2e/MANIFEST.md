# rhwp-studio e2e MANIFEST

e2e 스크립트의 **단일 권위 목록**이다. 파일 추가/변경/폐기 시 이 표를 함께
갱신한다 — `python3 scripts/check_e2e_manifest.py` 가 파일 목록(git tracked)과
이 표를 양방향 대조하고, 배선(npm script/CI)이 가리키는 파일의 실재를 검증한다.

- 분류: `상시`(회귀 게이트) / `진단`(프로브·디버그·보류 진단) / `유틸`(헬퍼·러너)
- 상태: `active` / `hold`(보류 이슈 종속) / `deprecated`(폐기 예고 — 사유 병기)
- 명명 규칙(신규): 상시 `<도메인>[-issue<N>].test.mjs` · 진단 `probe-*`/`debug-*`(비-test) ·
  유틸 무접미. 기존 비준수 파일은 비고 `legacy-name` 으로 면제 (개명하지 않음).
- 폐기 = 파일 삭제 + 행 제거 (git history 가 archive). 로컬 전용(gitignore 예:
  `kps-ai*.test.mjs`)은 이 목록 밖이다.
- 실행 방법은 [e2e-cdp.md](../../mydocs/manual/e2e-cdp.md) 참조.

| 파일 | 분류 | 상태 | 용도 | 샘플 | 배선 | 비고 |
|------|------|------|------|------|------|------|
| `ai-panel.test.mjs` | 상시 | active | AI 대화·문서 도구·명령 확인·스트리밍 및 오류 복구 | 합성 문서 | npm e2e:ai-panel | Anthropic 응답 가로채기, 실제 키·외부 API 미사용 |
| `ai-providers.test.mjs` | 상시 | active | OpenAI·Gemini 연결·모델·전송 동의·도구 왕복·오류·문서 바이트 보존 | 합성 문서 | npm e2e:ai-providers | SSE 응답 가로채기, 실제 키·외부 API 미사용 |
| `i18n-language-issue5852.test.mjs` | 상시 | active | #5852 브라우저 언어·저장된 선택·URL 우선순위 및 한·영 동일 문서 저장 바이트 | leading-space-box.hwpx | npm e2e:i18n-language | 격리 Chrome 프로필, 즉시 전환·편집 이력 및 문서 보존 (#10705) |
| `i18n-live-locale-audit.test.mjs` | 상시 | active | #10707 동적 메뉴·AI·여백 메모·책갈피 기본 이름 양방향 전환 | 합성 문서 | npm e2e:i18n-live-locale-audit | 격리 Chrome 프로필 |
| `ai-settings.test.mjs` | 상시 | active | AI 모델·키 설정·동의·암호화 저장·잠금·삭제 | 빈 문서 | npm e2e:ai-settings | Anthropic 응답 가로채기, 실제 키·외부 API 미사용 |
| `page-text-accessibility.test.mjs` | 상시 | active | 캔버스 본문·중첩 표의 접근성 트리, 여러 쪽 문단 이어 읽기, 확대·스크롤·문서 교체, 캐럿·선택·IME·이모지·실행 취소 동기화 (#10643) | issue5599_oracle/3191107_leave_request_form.hwpx, 합성 새 문서 | npm e2e:page-text-accessibility | 기본·CanvasKit software 렌더러; 화면 읽기 프로그램 발화는 별도 |
| `viewport-document-accessibility.test.mjs` | 상시 | active | 화면 우선 편집기 본문·중첩 표의 접근성 트리, 뒤쪽 조판 중지 상태의 여러 쪽 문단, 캐럿·IME·실행 취소 동기화 (#10643) | issue5599_oracle/3191107_leave_request_form.hwpx, 2025 행정업무운영 편람(최종).hwpx, 합성 새 문서 | npm e2e:viewport-accessibility | 화면 읽기 프로그램 발화는 별도 |
| `standard-rapid-korean.test.mjs` | 상시 | active | #10041 일반 편집기에서 열 음절의 연속 조합 중 글자·캐럿 표시, 마지막 문단의 선택·복사 | 2025 행정업무운영 편람(최종).hwpx | 수동 | 383쪽 중 물리 2쪽, Chrome 합성 프레임과 단계별 화면 비교 |
| `standard-next-page-issue10041.test.mjs` | 상시 | active | #10041 일반 편집기에서 쪽 경계의 입력과 Backspace 뒤 본문과 캐럿 갱신 | agri_vocational_education_report.hwp | 수동 | 물리 22·23쪽을 함께 표시하고 본문·캔버스·캐럿 대조, `--ime`으로 한글 조합 검사 |
| `viewport-document-edit.test.mjs` | 상시 | active | #10041 뒤쪽 조판 중지 상태의 본문 조합·삭제·자동 저장·실행 취소·HWP와 HWPX 재열기·인쇄 | 2025 행정업무운영 편람(최종).hwpx, hwp3-sample14-hwp5.hwpx | 수동 | 화면 우선 편집기 |
| `viewport-invalid-font-issue10689.test.mjs` | 상시 | active | #10689 손상 cmap 글꼴의 부분 조판 열기·정상 글꼴 대조와 전체 편집기 전환 | kps-ai.hwp, RHWPHostFixture-Regular.ttf | npm e2e:issue-10689 | 공개 합성 글꼴을 메모리에서 손상시켜 실제 FontFace 및 Worker 검증 |
| `viewport-document-paint-timing.mjs` | 유틸 | active | 한 글자씩 입력할 때 Chrome 합성 프레임에서 글자·캐럿의 첫 표시 측정 | 호출한 입력 검사의 문서 | 수동 | viewport-document-edit.test.mjs의 --measure 옵션으로 실행 |
| `viewport-document-priority.test.mjs` | 상시 | active | #10041 뒤쪽 글꼴·그림 지연 중의 편집과 편집 도중 보이기 시작한 다음 쪽 갱신 | 2025 행정업무운영 편람(최종).hwpx, hwp3-sample14-hwp5.hwpx, 합성 본문 | 수동 | 이전 요청 취소, 줄 추가 및 Backspace 뒤 픽셀 대조 |
| `viewport-document-replacement.test.mjs` | 상시 | active | #10041 문서 교체 중 본문 입력 잠금과 열기 실패·취소 후 조합 및 캐럿 복원 | 2025 행정업무운영 편람(최종).hwpx, hwp3-sample14-hwp5.hwpx | 수동 | 교체 전 두 쪽의 본문을 HWPX에 저장해 확인 |
| `side-panel.test.mjs` | 상시 | active | AI 도우미 패널 열기·닫기·폭·눈금자·선택문 보존 | 합성 문서 | npm e2e:side-panel | 실제 Studio DOM·키 입력 |
| `canvaskit-periodic-borders-issue7998.test.mjs` | 상시 | active | #7998 주기 괘선의 CanvasKit dash 소비와 투명 프레임 무출력 | issue7998/periodic-borders/native-dot-widths.hwpx | 수동 | 실제 software CanvasKit·독립 Print 주기 대조 |
| `control-only-table-selection-issue9866.test.mjs` | 상시 | active | #9866 글자 없는 문단의 여러 표를 논리 위치별로 선택 | `issue2020/passport_application_lawgo.hwp` | 수동 | 선택 범위별 표 영역 확인 |
| `composition-overlay-keeps-glyph.test.mjs` | 상시 | active | 한글 조합 표시가 문서 글자의 크기·글꼴·자리를 유지하는지 화면 화소로 대조 | 새 문서 | 수동 | CDP IME 조합 사용 |
| `continuous-highlighter.test.mjs` | 상시 | active | 연속 형광펜 모드: 블록 없이 색 선택 시 진입·드래그마다 칠·undo 단계·Esc/버튼 재클릭 종료·블록 있으면 즉시 적용·같은 색 다시 칠하면 지움(넓은 블록은 전체 칠함, 다른 색은 덮어씀, 본문·셀 안 선택) | 새 문서 | npm e2e:continuous-highlighter | dev server 필요 — run-with-vite.mjs 경유 |
| `form-keyboard.test.mjs` | 상시 | active | 양식 개체의 F11·Tab 이동, 키보드 조작, 실행 취소, 접근성 트리 역할과 누르기, 셀 안 개체 (#10643) | form-01.hwp, hwpx/form-002.hwpx | npm e2e:form-keyboard |  |
| `object-description.test.mjs` | 상시 | active | 설명 없는 그림 모아 보기, 미리보기, 초점 순환, 일괄 적용과 거절, 실행 취소, 접근성 자료 (#10643) | kps-ai.hwp, form-01.hwp | npm e2e:object-description |  |
| `high-contrast.test.mjs` | 상시 | active | 강제 색상(어두움·밝음)의 커서·선택·메뉴·포커스 대비 (#10643) | form-01.hwp, 합성 새 문서 | npm e2e:high-contrast | 브라우저 에뮬레이션; 실제 Windows 대비 테마는 별도 |
| `vscode-page-text-accessibility.test.mjs` | 상시 | active | VS Code 읽기 전용 뷰어 본문의 접근성 트리·CSP·확대·스크롤·초점 복귀 (#10643) | issue5599_oracle/3191107_leave_request_form.hwpx, nested_tac_table_wrap.hwp | npm e2e:vscode-page-text | rhwp-vscode를 먼저 compile; VS Code 프로세스는 별도 |
| `web-font-deadline.test.mjs` | 상시 | active | #8614 정상·실패·무응답 초기화와 문서 열기·늦은 완료·후속 편집 | 합성 문서·번들 테스트 글꼴·네트워크 응답 주입 | npm e2e:web-font-deadline | 자체 Vite·Chrome, output 아래 프로필 |
| `command-error-contract.test.mjs` | 상시 | active | #8104 오류 복구·호스트 전달 계약 | 빈 문서·실패 주입 | 수동 | 내용·선택·history·dirty·후속 편집·MessagePort·세션 교체 |
| `cell-target-issue8102.test.mjs` | 상시 | active | #8102 생성·클릭·키보드·undo 진입 선택 삭제, 다중 문단·중첩·인접 셀·invalid target | 편집 API 합성 | npm e2e:issue-8102 | fresh WASM·Studio 실제 입력 |
| `automation-commands.test.mjs` | 상시 | active | studio 자동화 표면 — 커맨드 질의·실행·메뉴 모델·드리프트 가드·다이얼로그 정책·`insert:field` 매개변수 삽입 | — | npm e2e:automation |  |
| `enter-caret-reveal-issue7486.test.mjs` | 상시 | active | #7486 본문 Enter 새 쪽의 DOM 캐럿·viewport 및 Undo/Redo, 100%/66% 배율·160/200/300% 줄간격 | 편집 API 합성 | npm e2e:enter-caret | 추가 입력 없이 layout 완료 경계 검사 |
| `issue8174-modal-focus.test.mjs` | 상시 | active | #8174 암호 모달·중첩 모달의 입력 소유 보존 | 빈 문서 | 수동 | 늦은 편집기 focus가 암호 입력을 빼앗지 않음 |
| `about-dialog-issue8905.test.mjs` | 상시 | active | #8905 낮거나 좁은 화면의 제품 정보 창 — 화면 안 배치·본문 스크롤·닫기 버튼·배경·Escape 닫기 | 문서 없음 | npm e2e:issue-8905 | dev server 필요 — run-with-vite.mjs 경유, 800x360·360x640·1280x900 |
| `dialog-viewport-issue9133.test.mjs` | 상시 | active | #9133 공통 창 11종·66개 화면 조합의 제목/버튼·본문/탭/목록 스크롤, resize 입력 보존, F7 확인·Undo/Redo·취소 | 새 문서·합성 표/그림·복구 metadata | npm e2e:dialog-viewport | run-with-vite.mjs 경유, 767/768px 경계·320x240·가로/세로·데스크톱 |
| `initial-page-render-issue9164.test.mjs` | 상시 | active | 최초 페이지 렌더 완료와 성공 표시 순서, 글꼴 갱신·준비 실패·빠른 문서 교체 | 기존 합성 HWP·HWPX | 수동 | 같은 실행의 정상 대조군과 첫 페이지 대조 |
| `selection-layout-issue8103.test.mjs` | 상시 | active | #8103 Canvas2D/auto의 400문단 Undo/Redo 선택·focus 원점, smooth zoom·scroll·배치·지연 중 새 선택·문서 교체 보존 | plain-text paste 합성 | npm e2e:selection-layout | 첫/중간/마지막 쪽 관계 검사, 명시 CanvasKit·원본 font cache 옵션 |
| `canvaskit-periodic-borders-issue7998.test.mjs` | 상시 | active | 기존 CanvasKit 주기 테두리의 실제 dash 소비와 잉크 검사 | pdf/issue7998/periodic-borders/native-dot-widths.hwpx | 수동 | 기준 devel의 목록 누락 보완, 테스트 구현 변경 없음 |
| `autosave-recovery.test.mjs` | 상시 | active | Task #1448 — 미저장 문서 자동 백업 복구 E2E | — | 수동 |  |
| `blogform.test.mjs` | 상시 | active | BlogForm_BookReview.hwp 누름틀 안내문 | BlogForm_BookReview.hwp | 수동 |  |
| `body-char-format-batch-issue10604.test.mjs` | 상시 | active | #10604 본문 여러 문단 글자 서식의 batch 한 번 적용, 실행 취소·다시 실행, 문단 하나의 종전 경로, HWP·HWPX 재열기 | 새 문서 | npm e2e:issue-10604 | dev server 필요 — run-with-vite.mjs 경유 |
| `body-outside-click-fallback.test.mjs` | 진단 | hold | 보류 ② 본문 외곽 클릭 fallback 결함 — 가설 (b) master page 글상자 hit 확정 e2e | hwpctl_Action_Table__v1.1.hwp | 수동 | legacy-name · 보류② 이슈 종속 |
| `long-selection-visible-pages.test.mjs` | 상시 | active | 긴 본문 선택의 음영 계산 범위, 스크롤·배율·두 쪽 보기 뒤 보이는 쪽 음영, 선택 전체의 복사·지우기·실행 취소, 해제한 선택, 표가 밀려 문단·쪽 순서가 어긋난 문서, 표 상자의 쪽과 안쪽 표의 겹침 | 새 문서(900문단)·issue8842/1351000-201800239_hpv_cohort_final_report.hwp·hwpx/hancom-hwp/form-002.hwp | npm e2e:long-selection | dev server 필요 — run-with-vite.mjs 경유 |
| `body-paragraph-restructure-metrics.test.mjs` | 상시 | active | 본문 Enter·문단 합치기의 글자 폭 조회 범위, 탭 문단·표 칸의 문서 전체 조회, 실행 취소·다시 실행, HWP·HWPX 재열기 | 새 문서 | npm e2e:paragraph-restructure | dev server 필요 — run-with-vite.mjs 경유 |
| `body-plain-text-paste-issue8197.test.mjs` | 상시 | active | #8197 본문 400문단 배치, 형식별 재저장·복구·Undo/Redo·선택 대체 | 합성 평문 | 수동 | 실제 붙여넣기 이벤트와 WASM |
| `bridge-lifecycle.test.mjs` | 상시 | active | Studio Bridge — 부모 페이지에서 createStudio 로 chrome·커맨드·hwpctrl 제어와 destroy 회수 | table-001.hwp | npm e2e:bridge |  |
| `bridge-perf.test.mjs` | 상시 | active | 브리지 성능 게이트 — 배치 RPC 1왕복·배치 이득·undo 1스텝·수명 잔여 (계획서 §6) | table-001.hwp | npm e2e:bridge-perf |  |
| `canvas-render-diff.test.mjs` | 상시 | active | Browser canvas visual diff between the legacy PageRenderTree path  | — | npm+CI |  |
| `canvas-font-alias-issue9077.test.mjs` | 상시 | active | #9077 미공급/공급된 TTF·intrinsic 별칭의 실제 Studio font setter·measureText·fillText 선택 | 라이선스 확인 RHWPHostFixture TTF | npm e2e:issue-9077 | 웹/로컬 공급을 원시 Canvas와 픽셀·폭 비교; 문서 조판 golden 아님 |
| `equation-source-font-issue9455.test.mjs` | 상시 | active | #9455 수식 원 face가 없을 때(의미 문자)와 승인된 로컬 글꼴에 있을 때(원 글리프)의 실제 Canvas2D fillText 문자·글꼴 | hml/exambank_math_equations_min.hwpx | npm e2e:issue-9455 | Local Font Access 응답 주입(공개 LastResortHE fixture), 독점 글꼴 미사용 |
| `canvas-metric-recovery.test.mjs` | 상시 | active | #7084 실제 CanvasView descriptor 오류의 1회 자동 복구·지속 오류 제한·오래된 view 거부·일반 오류 분리 | issue3587/c-form-labnote-001-stage11-filled.hwp/.hwpx | npm e2e:canvas-metric-recovery | 통제 오류 주입, 자연 발생 폰트 장애와 구분 |
| `canvaskit-font-coverage.test.mjs` | 상시 | active | CanvasKit 번들 폰트와 exact TTC GlyphRun 등록/픽셀 replay 검증 | — | npm+CI |  |
| `canvaskit-font-preparation-issue7688.test.mjs` | 상시 | active | #7688 명시 CanvasKit의 문서 글꼴 준비·Regular/Bold 실제 outline 선택·자원 실패 Canvas2D fallback | group-drawing-02.hwp, 번들 NotoSerifKR | npm e2e:issue-7688-fonts | software surface, 두 face 공급 순서와 screen/print 대조 |
| `canvaskit-image-matrix-query.test.mjs` | 상시 | active | 이미지 확대·축소와 타일 그리기에서 기기 변환 행렬 조회 횟수와 실제 그리기 명령을 대조 | 합성 캔버스 | 수동 | software CanvasKit |
| `canvaskit-local-face-identity.test.mjs` | 상시 | active | 표시 이름이 같은 두 local face를 고유 PostScript 식별자로 준비하고 실제 replay를 대조 | 공개 NotoSerifKR·NotoSansSymbols2, 합성 Local Font Access 메타데이터 | 수동 | 설치 글꼴에 의존하지 않으며 두 실제 프로그램의 직접 공급과 비교 |
| `canvaskit-prepared-bitmap-cache.test.mjs` | 상시 | active | 같은 그림을 반복해서 그릴 때 캐시 재사용과 해제 뒤 출력 일치를 확인 | 합성 비트맵 | 수동 | software CanvasKit |
| `canvaskit-print-hatches.test.mjs` | 상시 | active | 화면·인쇄 프로필의 빗금 채움을 한컴 기준의 잉크 비율과 대조 | issue8978/fill-patterns-0-6.hwp, 한컴 HWPX 저장본 | 수동 | software CanvasKit |
| `canvaskit-font-family-fallback-issue7445.test.mjs` | 상시 | active | #7445 선언 글꼴 후보의 glyph coverage·선택 순서·기본 face 소유·결측 진단 | 합성 LayerTree, 공개 NotoSansKR/Pretendard/NanumGothic | npm e2e:issue-7445-font-family | 실제 software CanvasKit의 screen/print를 독립 face 대조군과 비교 |
| `footnote-marker-replay-contract.mjs` | 유틸 | active | 각주 표식의 저장 기준선과 기존 fallback 소비 계약 | 합성 footnoteMarker | 수동 | `renderer-contract.test.mjs`에서 간접 import |
| `pattern-image-replay-api.mjs` | 유틸 | active | 반복 이미지 shader의 생성·소유·해제 계약용 API 모형 | 합성 pattern image | 수동 | `renderer-contract.test.mjs`에서 간접 import |
| `middle-dot-canvas-paint.test.mjs` | 상시 | active | 가운뎃점의 실제 Canvas 원형 경로와 앞뒤 내용 소유 | k-water-rfp.hwp | npm e2e:middle-dot-canvas-paint | 원본 공개 WASM·Canvas paint 소비 검사 |
| `canvaskit-cropped-contain.test.mjs` | 상시 | active | #7235 crop 이후 이미지 비율과 letterbox의 실제 CanvasKit replay 검사 | 합성 이미지 | 수동 | run-with-vite.mjs 경유 |
| `char-overlap-monochrome-fallback.test.mjs` | 상시 | active | #8616 겹침 모양 단색·덧말 원색과 공개 글꼴 후보 소비 | char_overlap/hancom-mac-shapes.hwpx, dutmal/hancom-mac-dutmal.hwpx | 수동 | run-with-vite.mjs 경유, 최소 글꼴·좌표 독립 관계 검사 |
| `glyph-outline-portable-geometry.test.mjs` | 상시 | active | #536 strict outline의 유효 좌표 replay와 f32 범위 초과 시 전체 TextRun fallback 픽셀 보존 | 합성 outline·TextRun | npm e2e:glyph-outline-portable-geometry | Chromium software CanvasKit, run-with-vite.mjs 경유 |
| `issue-7442-nested-table-pointer.test.mjs` | 상시 | active | #7442 F5 선택 후 드래그·일반 hover/resize·Undo·블록 선택·외곽선 클릭 | basic/issue1994_behindtext_table_20200830.hwp | 수동 | fresh WASM 필수 |
| `table-handle-resize-issue10403.test.mjs` | 상시 | active | #10403 표 개체 오른쪽 아래 손잡이 끌기 크기 조절·Undo·끄는 중 Esc 취소 | tests/fixtures/issue_10403/table_handle_A.hwpx | 수동 | fresh WASM 필수 |
| `floating-table-page-drag.test.mjs` | 상시 | active | 떠 있는 표를 다른 쪽에 놓으면 그 쪽 문단으로 옮겨 붙기·Undo | 합성 문서 | 수동 | 실제 마우스, 붙을 문단은 표 없는 배치에서 셈 |
| `table-outer-border-select.test.mjs` | 상시 | active | 표의 네 바깥 선을 눌러 표 고르기, 왼쪽·위쪽 선을 끌어도 크기 유지, 안쪽 선은 고르지 않음(본문 표·표 안의 표·뒤쪽 조각) | 합성 문서 | 수동 | 실제 마우스 |
| `ios-fallback-history-issue3415.test.mjs` | 상시 | active | #3415 iOS 폴백 입력의 확정 음절 이력·본문·머리말·꼬리말·각주 Undo 복원 | 합성 문서 | 수동 | 실제 iOS 입력 순서를 Studio/WASM에서 재생 |
| `issue-7623-symbol-supplier.test.mjs` | 상시 | active | #7623 CanvasKit 화면의 측정된 기호 공급자와 실제 localFonts 선택 | issue7623/issue7623.hwp | 수동 | software surface, 로컬 글꼴 감지 권한 |
| `issue-6806-zero-shape-resize-undo.test.mjs` | 상시 | active | #6806 저장 높이 0 도형의 실제 WASM 리사이즈·Studio undo/redo | issue6023/30269_reform_recommendation.hwp | 수동 | 기존 누락 항목 등록 |
| `issue-7333-line-selection.test.mjs` | 상시 | active | #7333 넓은 도형 위 화살표 실클릭 선택과 z-order·undo 무변경 검사 | issue7333/aaaaaa.hwp | npm e2e:issue-7333-line |  |
| `connector-midpoint.test.mjs` | 상시 | active | #9325 본문·셀 연결선의 가운데 손잡이 이동과 실행 취소·다시 실행·저장, 꺾임 0·1개인 선 선택 | semanticist21-20261124-rework/ 연결선 8종 | npm e2e:connector-midpoint | 실제 마우스·키보드 |
| `number-shape-selection-issue7375.test.mjs` | 상시 | active | #7375 표 셀 번호 도형의 독립 선택·셀 경로·이동·삭제·Ctrl+Z/Command+Z | issue7333/aaaaaa.hwp | 수동 | `run-with-vite.mjs`로 실행; 공통 소유 경로 관계 검사는 기존 unit glob에서 실행 |
| `probe-flow-input-latency-issue3794.mjs` | 진단 | active | #3794 flow 입력 budget·scheduler·restart 지연 측정 | issue1949_giant_cell_nested_tables_perf.hwp/.hwpx | 수동 | 시간 수치는 비-CI 진단 |
| `probe-host-font-visual-issue7403.mjs` | 진단 | active | #7403 실제 HCRBatang host face의 CanvasKit/Canvas2D 출력과 해제 후 원복 시각 증거 | re-01-hangul-only-hancom.hwp | 수동 | RHWP_HOST_FONT_PATH로 검증한 글꼴 공급, run-with-vite.mjs 경유 |
| `chart-data-structure-issue6053.test.mjs` | 상시 | active | #6053 차트 행·열·라벨 구조 편집 UI — 우클릭 행 추가·저장본 반영·Ctrl+Z 원복·무편집 무흔적·ESC 는 메뉴만 닫음·종류별 사전 판정(원형 안내/주식형 캔들 양끝 비활성) | chart/세로막대형/묶은세로막대형.hwp, chart/원형/2차원원형.hwp, chart/기타/시가고가저가종가.hwp | npm e2e:issue-6053 | dev server 필요 — run-with-vite.mjs 경유 |
| `cell-enter-pagination-issue4031.test.mjs` | 상시 | active | Issue #4031 — pending 중 셀 Enter의 pre-navigation full flush 0회·split 1회·barrier 대조군 계약 | issue1949_giant_cell_nested_tables_perf.hwp/.hwpx | npm e2e:issue-4031-cell-enter |  |
| `f11-same-place-fields.test.mjs` | 상시 | active | F11로 같은 자리 빈 누름틀을 나·가 차례로 고르고 고른 누름틀에 입력, 셀 누름틀 → 표 → 본문 누름틀 | 편집 API 합성 | 수동 | run-with-vite.mjs 경유, 실제 F11·문자 키 |
| `issue-7989-7990-cell-selection-enter-format.test.mjs` | 상시 | active | #7989 F5/Shift 셀 범위 확장, #7990 Enter 후 글자모양 보존 | 새 문서·합성 표 | 수동 | 실제 키 입력과 HWP/HWPX 저장·재열기 |
| `cell-block-delete-keys.test.mjs` | 상시 | active | 셀 블록 지우기 키 — Backspace/Delete 내용 지우기와 Cmd+Backspace/Cmd+E 구조 삭제 확인·Undo | — | npm e2e:cell-block-delete-keys | 합성 keydown, run-with-vite.mjs 경유 |
| `cell-block-shape-shortcuts.test.mjs` | 상시 | active | F5 셀 블록에서 Ctrl+B·Alt+L·Alt+T가 블록을 둔 채 고른 칸 모두에 적용, 되돌리기 | 새 빈 문서 | 수동 | 실제 키와 대화상자 조작 |
| `cell-border-inside.test.mjs` | 상시 | active | 셀 테두리/배경 창의 [안쪽]·[바깥쪽]이 고른 범위의 안쪽 선과 둘레를 따로 바꾸는지, 표 안의 표·되돌리기 포함 | 새 문서 | 수동 | — |
| `nested-table-formula.test.mjs` | 상시 | active | 본문 표와 표 안의 표에서 계산식 창·블록 합계의 결과 셀, 합친 칸이 있는 표, 바깥 표 보존, 되돌리기 | 새 빈 문서 | 수동 | 실제 키와 대화상자 조작 |
| `cell-block-equalize-issue9767.test.mjs` | 상시 | active | #9767 본문·중첩 표 실제 F5 H/W 조작과 Undo 복원 | 새 빈 문서 | 수동 | 실제 키·Chromium |
| `cell-plain-text-paste-issue6638.test.mjs` | 상시 | active | #6638 셀 평문 붙여넣기 빈 문단·끝 개행·커서·undo/redo 보존 | — | npm e2e:issue-6638 | 합성 paste 이벤트, OS 클립보드 미사용 |
| `plain-text-paste-over-selection-undo.test.mjs` | 상시 | active | 고른 글 위에 서식 없는 글을 붙인 뒤 되돌리기 한 번에 고른 글까지 복원(본문·표 칸) | 새 빈 문서 | 수동 | 합성 paste 이벤트, OS 클립보드 미사용 |
| `word-move-inline-objects.test.mjs` | 상시 | active | 글자처럼 취급한 그림이 있는 문단에서 Ctrl+←/→·Ctrl+Backspace/Delete 가 단어 경계를 지킴(본문·표 칸) | 새 빈 문서 | 수동 | 멈추는 자리는 한/글 2022 실측값 |
| `deleted-object-caret.test.mjs` | 상시 | active | 마우스로 고른 그림을 지우거나 그 위에 붙인 뒤 캐럿이 그림이 있던 자리에 남음·undo/redo(본문·표 칸·표 안의 표) | 새 빈 문서 | 수동 | 자리는 한/글 2022 실측값, 합성 paste 이벤트 |
| `paste-paragraphs-with-object.test.mjs` | 상시 | active | 첫 문단에 표나 그림이 든 여러 문단을 골라 복사해 본문에 붙이면 문단이 모두 들어감·캐럿·undo/redo | 새 빈 문서 | 수동 | 합성 copy·paste 이벤트, OS 클립보드 미사용 |
| `hwpjson-paste-in-cell-issue7943.test.mjs` | 상시 | active | #7943 표 칸 안에 한글 클립보드(문서 모델 주석이 든 HTML)를 붙이면 그 칸에 들어가고 캐럿이 칸에 남음·undo | — | npm e2e:issue-7943 | 합성 paste 이벤트, OS 클립보드 미사용 |
| `hwpjson-paste-in-cell-styles-issue7944.test.mjs` | 상시 | active | #7944 한글 클립보드의 글자 모양·정렬·딸린 표가 본문 표·안쪽 표의 칸에 그대로 들어감·고른 글 위에 붙이기·undo/redo | — | 수동 | 한/글 2022 클립보드 문서모델 fixture, 합성 paste 이벤트 |
| `paste-invisible-text-color.test.mjs` | 상시 | active | 외부 HTML 붙여넣기에서 흰 종이에 안 보이는 기본 글자색·어두운 배경 제거, 명시한 유채색 보존 | 새 빈 문서 | npm e2e:paste-invisible-text-color | 합성 paste 이벤트, OS 클립보드 미사용 |
| `office-clipboard-objects.test.mjs` | 상시 | active | Word 의 RTF 그림 붙이기와, 본문을 드래그해 복사한 HTML 의 표·그림 보존과 순서 | 새 빈 문서 | npm e2e:office-clipboard-objects | 합성 paste·copy 이벤트, OS 클립보드 미사용 |
| `toolbar-clipboard-buttons.test.mjs` | 상시 | active | 도구 상자 오려두기·복사하기·붙이기 단추와 편집 메뉴 붙이기, 클립보드 읽기 권한이 없을 때 내부 복사본 붙이기 | 새 빈 문서 | 수동 | 임시 headless 프로필의 실제 클립보드 |
| `hwpjson-footer-issue9172.test.mjs` | 상시 | active | #9172 한컴 2020 실제 클립보드 문서 모델의 양쪽·짝수·홀수 꼬리말 붙여넣기, HWP/HWPX 두 번 저장·재열기 | 실제 CF_HTML fixture 3종 | npm e2e:issue-9172 | 실제 한컴 캡처 HTML을 Studio paste 이벤트로 입력 |
| `command-palette.test.mjs` | 상시 | active | /커맨드 팔레트 | — | 수동 |  |
| `content-loss-save-issue4430.test.mjs` | 상시 | active | Issue #4430/#5986 — serializer 내용 손실 보고의 명시 저장·fallback·암호 저장, 저장 실패의 보호 상태 보존 및 취소 무알림 계약 | test-image.hwpx | npm e2e:issue-4430-content-loss | fresh WASM 필수 · synthetic 보고서 주입 없음 |
| `copy-paste.test.mjs` | 상시 | active | 텍스트 블럭 복사/붙여넣기 버그 (Task 227) | — | 수동 |  |
| `debug-pagination.mjs` | 진단 | active | E2E 디버그: 50줄 입력 후 페이지네이션 확인 | — | 수동 | 수동 디버그 |
| `debug-table-pos.mjs` | 진단 | active | E2E 디버그: 표 삽입 후 텍스트 위치 확인 | — | 수동 | 수동 디버그 |
| `debug-textbox.mjs` | 진단 | active | E2E 디버그: 글상자 삽입 후 텍스트 위치 확인 | — | 수동 | 수동 디버그 |
| `dialog-theme.test.mjs` | 상시 | active | 다이얼로그 다크 테마 색상 정책 | — | 수동 |  |
| `document-agent-command.test.mjs` | 상시 | active | HWP/HWPX exact command apply·strict render·revert·focus·native typing·일반 Ctrl+Z·modal 0회 | para-001.hwp, hwpx/para-001.hwpx | npm e2e:document-agent | fresh WASM 필수 |
| `document-title-issue6566.test.mjs` | 상시 | active | #6566 문서 열기·실패·새 문서·다른 이름 저장·호스트 저장·보조 bridge 제목 | para-001.hwp | npm e2e:document-title | fresh WASM · OS 작업 표시줄 렌더링 제외 |
| `drag-selection-autoscroll.test.mjs` | 상시 | active | 텍스트 드래그 선택 edge 자동 스크롤 | — | npm e2e:drag-autoscroll |  |
| `drop-confirm.test.mjs` | 상시 | active | 드롭 확인 대화상자 경계 (문서=없음, 이미지=#1439 게이트) | — | 수동 |  |
| `edit-pipeline.test.mjs` | 상시 | active | 편집 파이프라인 검증 (Issue #2) | — | 수동 |  |
| `embed-field-events.test.mjs` | 상시 | active | `field-focus-events-v1` 누름틀 진입·변경·이탈 이벤트가 부모 페이지까지 오고 같은 누름틀 안 이동·해지 후는 무알림, 문서 교체 이탈·동일 ID 재진입 | field-01.hwp | npm e2e:field-events |  |
| `embed-svg-profile.test.mjs` | 상시 | active | SDK SVG 4종 profile·기존 경로·인쇄 안내문 제외·내용/Undo 보존 | field-01.hwp | 수동 | 독립 Print PDF와 별도 Visual Sweep |
| `embed-save-ack.test.mjs` | 상시 | active | Task #2660 호스트 저장 완료 통지와 dirty/autosave 정리 계약 | footnote-01.hwp | 수동 |  |
| `embed-password-save.test.mjs` | 상시 | active | #5987 암호 보호 저장, 리비전 확인, draft 수명, HWP5/HWPX 재열기와 HWP3 변환 | footnote-01.hwp, HWP3-password-123456.hwp | npm e2e:embed-password-save |  |
| `embed-transport.test.mjs` | 상시 | active | Issue #2186 @rhwp/editor MessageChannel v1 iframe transport | — | npm e2e:embed |  |
| `embed-init-failure.test.mjs` | 상시 | active | Studio WASM 초기화 실패를 `createEditor()`가 `STUDIO_INIT_FAILED`와 원인으로 거절하고 iframe을 정리 | — | npm e2e:embed-init-failure | wasm 요청을 끊어 실패 주입 |
| `export-hwpx.test.mjs` | 상시 | active | Issue #557 — npm/editor RPC + Wrapper 에 exportHwpx / exportHwpVeri | — | 수동 |  |
| `footnote-delete-confirm.test.mjs` | 상시 | active | #598 본문 각주 삭제 확인창/취소/Undo | footnote-01.hwp | 수동 |  |
| `footnote-insert.test.mjs` | 상시 | active | footnote-01.hwp 각주 삽입 시 문단 위치 이상 확인 | footnote-01.hwp | 수동 |  |
| `footnote-marker-replay-contract.mjs` | 유틸 | active | 각주 표식의 줄 내부 기준선과 fallback 계약 | — | 수동 | `renderer-contract.test.mjs`에서 import |
| `footnote-vpos.test.mjs` | 상시 | active | footnote-01.hwp "원료를" 뒤 스페이스 입력 시 문단 위치 이상 / WASM API 직접 호출로 정확한 재 | footnote-01.hwp | 수동 |  |
| `form-control.test.mjs` | 상시 | active | 양식 컨트롤 — 셀 커서 진입(#111) + 체크박스 클릭 토글(#112) | form-002.hwpx | 수동 |  |
| `find-count-edit-refresh.test.mjs` | 상시 | active | #7485 일반 입력·삭제·undo/redo 개수 갱신 1회, 커서 보존과 닫힌 창 검색 0회 | 합성 새 문서 foo foo | 수동 | 실제 Studio 키 이벤트·최적화 WASM |
| `find-first-click-ime.test.mjs` | 상시 | active | #7485 양방향 첫 클릭, IME 확정·고립 mouseup·늦은 input·중복 click·Enter·드래그 취소와 상태 행 고정 | 합성 새 문서 한글 | 수동 | Chrome IME 및 Mac 이벤트 순서 재현; 네이티브 사용자 확인과 구분 |
| `find-old-hangul-issue10629.test.mjs` | 상시 | active | #10629 한양 PUA와 첫가끝 혼용 본문의 연속 선택·한 곳 및 모두 바꾸기·실행 취소 | 합성 새 문서 | 수동 | 실제 Studio 찾기 대화상자와 최적화 WASM |
| `form-edit-escape-cancel.test.mjs` | 상시 | active | #2375 Edit 양식 필드 Escape는 blur 뒤에도 취소·무기록 | form-01.hwp | npm e2e:form-edit-escape |  |
| `gen-screenshot.mjs` | 유틸 | active | README 용 렌더 스크린샷 생성기 | basic/KTX.hwp | 수동 |  |
| `global-shortcut.test.mjs` | 상시 | active | 시작 시 빈 문서 + 전역 단축키 | — | 수동 |  |
| `grid-mode-click-coord.test.mjs` | 진단 | hold | 시험지 회귀 실행 제거·파일 보존 | exam_kor.hwp | — | legacy-name · 사용자 지시로 실행 진입점 제거 |
| `header-footer-selection-issue4121.test.mjs` | 상시 | active | #4121 HF 선택 생성·반복 페이지 투영과 delete/type/paste/copy/cut/format history | biz_plan.hwp | npm e2e:issue-4121 | Stage 2~3 선택 생성·소비 계약 |
| `home-end-key.test.mjs` | 상시 | active | Home/End 줄 처음·끝, Ctrl+Home/End 문서 처음·끝 — 포커스 밖·머리말·각주 모드 포함 | biz_plan.hwp, footnote-01.hwp | npm e2e:home-end-key |  |
| `header-footer-tab-key.test.mjs` | 상시 | active | 머리말·꼬리말 편집 중 Tab 의 탭 문자 삽입과 포커스 유지, Shift+Tab, 실행 취소·다시 실행, 선택 치환, HWP·HWPX 재열기 | 새 문서 | npm e2e:header-footer-tab | dev server 필요 — run-with-vite.mjs 경유 |
| `ime-navigation.test.mjs` | 상시 | active | Linux/fcitx 조합 확정 뒤 전달되는 탐색 키 1회 처리·Shift 선택·keyup·Enter·Undo | 합성 새 문서 ABCDEF한글 | npm e2e:ime-navigation | 실제 OS 이벤트 기록을 DOM으로 재생; native 확인과 구분 |
| `helpers.mjs` | 유틸 | active | E2E 테스트 헬퍼 — Puppeteer + Chrome CDP | — | 수동 |  |
| `hml-equation-embed.test.mjs` | 상시 | hold | 시험지 회귀 실행 제거·파일 보존 | — | — | legacy-name · 사용자 지시로 실행 진입점 제거 |
| `hml-open.check.mjs` | 상시 | active | Standalone HML browser regression. | — | 수동 | legacy-name |
| `hwpctl-basic.test.mjs` | 상시 | active | hwpctl 호환 레이어 기본 동작 | — | 수동 |  |
| `hwp-password-open.test.mjs` | 상시 | active | #3474/#3481/#5986 HWP3·HWPX 암호 문서: 대화상자·오답·취소·Enter·저장소 비보존·저장 보호 상태 수명주기, HWP3 A4 144dpi Canvas 경계 | HWP3-password-123456.hwp, HWP5-password-123456.hwpx, HWP5-nopassword-123456.hwpx | npm e2e:hwp-password-open | 실제 암호 fixture; 비밀번호와 로컬 E2E 보고서는 비커밋 |
| `issue_8160_password_open.test.mjs` | 상시 | active | #8160 sample16 HWP5 EncryptVersion 4 암호 대화상자·오답·취소·Enter·저장 보호 상태 | hwp3-sample16-hwp5-2024-password-123456.hwp | 수동 | 직접 npm 진입점은 없음. hwp-password-open.test.mjs가 import하여 npm e2e:hwp-password-open에서 순차 호출하며 직접 실행도 가능 |
| `crlf-insert-history.test.mjs` | 상시 | active | CRLF 입력의 커서·Undo/Redo·HWP 저장 보존 | 합성 본문·셀·중첩 셀 | 수동 | #8001, run-with-vite·fresh WASM 실동작 |
| `hwpctrl-nested-caret.test.mjs` | 상시 | active | SDK 캐럿 동기화→CreateField의 중첩 셀 부모 문단 소유·Undo | issue1949_giant_cell_nested_tables_perf.hwp | 수동 | 조판 좌표 고정 없음 |
| `hwpctrl-plugin.test.mjs` | 상시 | active | hwpctrl 플러그인 — studio 문서 공유·배치 편집·좌표 변환·사용자 캐럿 동기화·unload 생존 | — | npm e2e:hwpctrl-plugin |  |
| `hwpx-direct-save.test.mjs` | 상시 | active | HWPX 직접 저장 (file:save) E2E — #1532 | — | 수동 |  |
| `issue-1280-textbox-text-input.test.mjs` | 상시 | active | E2E 회귀: #1280 — rhwp-studio가 삽입한 글상자가 text_box 없는 Rectangle로 생성되어  | — | 수동 |  |
| `issue-1456-chart-rerender.test.mjs` | 상시 | active | E2E 회귀 — #1456: rhwp-studio 캔버스 차트/OLE(rawSvg) 비동기 디코드 재렌더 안전망 | — | 수동 |  |
| `issue-2069-ole-object-selection.test.mjs` | 상시 | active | E2E: 한셀 OLE 미리보기는 표처럼 보이더라도 셀 내부 편집으로 진입하지 않는다. | 한셀OLE.hwp | 수동 |  |
| `issue-2214-page-local-repaint.test.mjs` | 상시 | active | #2214 focused GREEN과 #3815 stack #3937·#3822 연속 IME·두 번 wrap 통합 회귀 | issue1949_giant_cell_nested_tables_perf.hwp, issue1949_giant_cell_nested_tables_perf.hwpx | npm e2e:issue-2214, npm e2e:issue-3815, CI node-check | production WASM·Chrome의 시간·쪽수·revision 결과는 로컬 증적 |
| `issue-2318-master-page-zorder.test.mjs` | 상시 | active | Issue #2318: 바탕쪽 개체가 본문 텍스트를 가림 — studio 다층 canvas 합성 검증. /  / sho | basic/shortcut.hwp | 수동 |  |
| `issue-2635-rawsvg-first-paint.test.mjs` | 상시 | active | Issue #2635: 순수 RawSvg 차트가 첫 화면에 늦게 표시되는 회귀 | chart/원형/쪼개진원형.hwp | 수동 |  |
| `issue-270-set-field-persist.test.mjs` | 상시 | active | 이슈 #270 — set_field 후 저장/재오픈 시 필드 값 유실 회귀 | field-01.hwp | 수동 |  |
| `issue-2809-split-alignment.test.mjs` | 상시 | active | Issue #2809 위·아래 Split 문단 속성 및 WASM/editor 정렬 회귀 | issues/2809/jubo_20260104.hwp | npm e2e:issue-2809 |  |
| `issue-3682-chart-object-probe.test.mjs` | 진단 | active | #3682 차트 개체 P1~P5 행동 현황 수집 프로브 | chart/세로막대형/묶은세로막대형.hwp | 수동 | legacy-name · 최신 devel의 기존 미등재 항목 보완 |
| `issue-3953-large-document-goto.test.mjs` | 상시 | active | #3953 대형 HWP 후반부 찾아가기, 오류 재입력과 상태 표시줄 진입 | 정책연구용역사업 중간진도보고서(살아있는 간장 기증자의 의학적 선별기준 연구).hwp | 수동 | |
| `issue-4026-footnote-global-shortcuts.test.mjs` | 상시 | active | #4026 각주 편집 중 Cmd+Z 되돌리기와 Option+G 찾아가기 | footnote-01.hwp | 수동 | |
| `issue-4030-footnote-goto-transition.test.mjs` | 상시 | active | #4030 실제 대형 HWP 각주에서 Option+G 200쪽 이동 시 본문 모드·상태 표시·viewport 전환 | 정책연구용역사업 중간진도보고서(살아있는 간장 기증자의 의학적 선별기준 연구).hwp | 수동 | |
| `issue-4158-char-overlap-boxed-pua-canvas2d.test.mjs` | 상시 | active | #4158 실제 CharOverlap의 사각 안 숫자 PUA를 Canvas2D가 숫자와 사각형으로 합성 | basic/issue2007_nested_cell_pagination_42065.hwp | npm e2e:issue-4158 | 17쪽·물리 10쪽 raw IR 보존 계약 포함 |
| `issue-4159-terminal-nested-bottom-border-canvas2d.test.mjs` | 상시 | active | #4159 실제 HWP 물리 3쪽 종료 재귀 중첩 표 bottom 선의 Canvas2D clip 포섭 | basic/issue2007_nested_cell_pagination_42065.hwp | npm e2e:issue-4159 | #4069 17쪽 pagination 계약 포함 |
| `issue-8125-hairline-canvas2d.test.mjs` | 상시 | active | #8125 장치 한 칸보다 가는 표 괘선을 Canvas2D 가 한 칸 굵기로 그림(Native `subpixel_stroke_hairline` 과 같은 판정) | basic/calendar_year.hwp | npm e2e:issue-8125-canvas2d | run-with-vite.mjs 경유, 수정 전 182곳 미달 |
| `issue-4252-nested-partial-table-object-selection.test.mjs` | 상시 | active | #4252 재귀 분할 중첩 표의 실제 IR cellPath·bbox 조회·Esc 객체 선택과 브라우저 성능 증적 | basic/issue2007_nested_cell_pagination_42065.hwp | npm e2e:issue-4252 | 물리 5쪽 외부→래퍼→자식 표 경로와 `output/4252/perf-*.json` |
| `header-footer-inline-text-history.test.mjs` | 상시 | active | #9354 머리말·꼬리말의 표 뒤 글 입력·실행 취소 | tests/fixtures/issue9354/ | 수동 | 실제 입력과 HWP·HWPX 저장 검증 |
| `nested-text-box-editing.test.mjs` | 상시 | active | #9398·#9399 묶음 테두리 선택과 글상자 편집, 수식 뒤 문단 병합·실행 취소 | tests/fixtures/group_textbox_cell/ | 수동 | 실제 포인터·키보드·fresh WASM |
| `issue-8578-group-text-editing.test.mjs` | 상시 | active | #8578 묶음 자식 글상자·목차 본문의 실제 클릭, 입력·드래그·undo/redo·Esc 소유 보존 | 2025 행정업무운영 편람(최종).hwpx | 수동 | `run-with-vite.mjs`로 실행; core 관계 검사와 Esc 단위 검사는 기존 자동 suite에서 실행 |
| `issue-4694-chart-data-edit.test.mjs` | 상시 | active | #4694 차트 데이터 편집 — 메뉴 노출·더블클릭 진입·값 수정 반영·Ctrl+Z 원복·무편집 무흔적 | chart/세로막대형/묶은세로막대형.hwp | 수동 | |
| `issue-4969-shaping-replay.test.mjs` | 상시 | active | #4969 common GlyphRun의 strict CanvasKit 선택·Source Han exact face·affine advance와 √ratio ink 계약 | RHWPOldHangul-Regular.otf | npm e2e:issue-4969 | software CanvasKit pixel 대조 |
| `issue-4272-page11-nested-cell-copy.test.mjs` | 상시 | active | #4272 물리 11쪽 자식 표 셀 문단 22의 실제 드래그·Ctrl+C 최내곽 문단 축 검증 | basic/issue2007_nested_cell_pagination_42065.hwp | npm e2e:issue-4272-page11 | `output/4272/page11-child-cell-copy.{json,png}` |
| `issue-4272-nested-table-object-copy.test.mjs` | 상시 | active | #4272 물리 5쪽 3중 중첩 표 객체 선택의 owner path·control index 분리와 Ctrl+C 검증 | basic/issue2007_nested_cell_pagination_42065.hwp | npm e2e:issue-4272-table-copy | `output/4272/nested-table-object-copy.{json,png}` |
| `issue-4272-nested-cell-text-selection.test.mjs` | 상시 | active | #4272 중첩 표 안쪽 셀의 전체 cellPath 선택 rect, 실제 마우스 드래그와 Ctrl+C/V | basic/issue2007_nested_cell_pagination_42065.hwp | npm e2e:issue-4272 | 물리 5쪽 `23,504`, `output/4272/nested-cell-*.{json,png}` |
| `issue-536-boxed-pua-canvas2d.test.mjs` | 상시 | active | #536 실제 HWP의 사각 안 숫자 PUA를 기본 Canvas2D가 결정적으로 합성 | basic/issue2007_nested_cell_pagination_42065.hwp | npm e2e:issue-536 | #4122 17쪽 pagination stack 계약 포함 |
| `layer-export-issue536.test.mjs` | 상시 | active | #536 JSON/value·v2 compat/strict export, font/image byte 생략 4조합, content-key 재조회·입력 변이 격리·편집 후 자원 계약 | test-image.hwpx, render-p35-font-native-bitmap.hwpx, para-001.hwp | npm e2e:layer-export-issue536 | fresh WASM 필수, Chromium·임시 Vite 자체 기동, 비시각 API 검사 |
| `local-font-count-issue8371.test.mjs` | 상시 | active | 로컬 글꼴 재감지와 설정 재열기의 face 수 보존 | 합성 글꼴 목록 | 수동 | #8397 기존 파일의 원장 누락 보완 |
| `local-font-list-issue8371.test.mjs` | 상시 | active | 로컬 글꼴 목록의 별칭 표시와 검색 | 합성 글꼴 목록 | 수동 | #8397 기존 파일의 원장 누락 보완 |
| `local-font-partial-enumeration-issue4741.test.mjs` | 상시 | active | #4741 Local Font Access 부분 열거를 강제해 raw probe·exact Canvas2D face·폭·cache 계약 검증 | 합성 Canvas2D 글꼴 표본 | npm e2e:issue-4741 | KoPub바탕체 Light 설치 호스트 Chrome 전용 |
| `local-font-prompt-issue8371.test.mjs` | 상시 | active | 빈 문서 입력과 문서 열기의 로컬 글꼴 선택 | samples/eq-002.hwp | 수동 | #8397 기존 파일의 원장 누락 보완 |
| `local-font-refresh-issue8371.test.mjs` | 상시 | active | 문서에서 사용하는 글꼴이 변경될 때만 재조판 | samples/eq-002.hwp | 수동 | #8397 기존 파일의 원장 누락 보완 |
| `middle-dot-canvas-paint.test.mjs` | 상시 | active | 실제 Canvas 가운뎃점 원형 경로와 앞뒤 본문 소유 보존 | k-water-rfp.hwp | npm e2e:middle-dot-canvas-paint | 독립 Print 근거와 기존 시각 증적은 테스트 주석 참조 |
| `issue-595.test.mjs` | 진단 | hold | 시험지 회귀 실행 제거·파일 보존 | exam_math.hwp | — | legacy-name · 사용자 지시로 실행 진입점 제거 |
| `issue-6099-probe.mjs` | 진단 | active | #6099 90° 회전 그림 DOM frame/img 실측과 스크린샷 생성 프로브 | samples 하위 지정 파일 | 수동 | legacy-name · 일회성 실측 프로브 |
| `issue-6117-cell-underline-canvas2d.test.mjs` | 상시 | active | #6117 표 칸 안 밑줄이 우측 괘선을 넘어 그려지지 않는 Canvas2D 잉크 경계 | issue6117/52690_higher_education_decree.hwp | 수동 | 9쪽 실제 fixture, `output/6117` 증적 |
| `issue-6202-picture-move-reflow.test.mjs` | 상시 | active | #6202 어울림 그림 이동 뒤 본문 화면 갱신 | 143E433F503322BD33.hwp | 수동 | legacy-name |
| `issue-8263-picture-move-preview.test.mjs` | 상시 | active | #8263 그림 이동 예비선·한 번의 적용·Undo/Redo·반복 저장 | 143E433F503322BD33.hwp | 수동 | issue-number |
| `line-spacing.test.mjs` | 상시 | active | 줄간격 변경에 따른 페이지 넘김 검증 | — | 수동 |  |
| `merged-cell-boundary-drag.test.mjs` | 상시 | active | #6557 세로 병합 셀 표에서 하위 행만 선택하고 열 경계를 드래그 — 선택 필터의 병합 셀 포함·걸친 모든 행의 이웃 보상·균일 결과 무마킹 세 층이 함께 고쳐져야 경계가 전 행에서 같은 x 로 이동 | — | npm e2e:issue-6557-merged-col | dev server 필요 — run-with-vite.mjs 경유 · 증적 [assets/merged-cell-resize-evidence](https://github.com/jeong-sik/rhwp/tree/assets/merged-cell-resize-evidence) |
| `merged-cell-row-boundary-drag.test.mjs` | 상시 | active | #6557 가로 병합 셀 표의 행 경계 드래그 — 병합 셀이 걸친 모든 열의 아래 이웃이 보상을 받아 표 전체 높이가 보존되는지 검증 | — | npm e2e:issue-6557-merged-row | dev server 필요 — run-with-vite.mjs 경유 · 증적 [assets/merged-cell-resize-evidence](https://github.com/jeong-sik/rhwp/tree/assets/merged-cell-resize-evidence) |
| `navigation-shortcuts.test.mjs` | 상시 | active | 플랫폼별 navigation shortcut | — | 수동 |  |
| `overwrite-mode-issue7489.test.mjs` | 상시 | active | #7489 수정 모드 😀 뒤 캐럿·병합·Undo/Redo(삽입 모드 포함), IME 😀 확정 뒤 조합, 덮은 IME 조합 중 새 문서·문서 열기의 문단 조각 해제 | para-001.hwp | 수동 | fresh WASM · CDP IME, run-with-vite.mjs 경유 |
| `edited-indent-issue7490.test.mjs` | 상시 | active | #7490 문단 모양·입력·실행 취소·병합 복원·저장 좌표와 단 정의 보존 | 새 문서, issue6190/center_align_first_line_indent.hwp, semanticist21-20261124-rework/b5-no-column.hwpx | 수동 | 실제 Studio 키와 새 WASM |
| `paragraph-length-units-issue8860.test.mjs` | 상시 | active | #8860 절대 들여쓰기·여백 입력과 기존 CHAR 서식 보존, 본문·표 셀의 모양 복사와 저장·재열기 | 새 문서의 본문과 표 셀 | 수동 | 실제 Studio 대화창·단축키와 HWP·HWPX 2회 저장 |
| `shift-tab-hanging-indent-issue10435.test.mjs` | 상시 | active | #10435 본문 Shift+Tab 내어쓰기의 한컴 대조: 첫 줄 들여쓰기(절대·글자 단위)를 왼쪽 여백으로 옮기기, 첫 줄보다 왼쪽 커서는 바꾸지 않기, Undo/Redo와 HWP·HWPX 2회 저장 | 새 문서의 합성 본문 | 수동 | 실제 Studio 단축키, 첫 줄·둘째 줄 시작 x 대조 |
| `screen-tree-issue10356.test.mjs` | 상시 | active | #10356 쪽 레이어의 그림 키, 실제 조회량 및 화면 픽셀 대조 | tac-img-02.hwpx, forest-press-release-tac-table-shape-tail.hwpx | 수동 | `--large-image`로 화면 캐시 한도를 넘는 원본 포함 |
| `replay-issue10360.test.mjs` | 상시 | active | #10360 확대와 그림 재생 후 두 화면 경로의 픽셀 및 자원 조회 대조 | tac-img-02.hwpx, 3191107_leave_request_form.hwpx | 수동 | Canvas2D와 software CanvasKit에서 실제 브라우저 실행 |
| `scroll-zoom-issue10360.test.mjs` | 상시 | active | #10360 1,000쪽 문서에서 가시 쪽 표시, 스크롤과 확대의 재생 횟수 확인 | 합성 1,000쪽 문서 | 수동 | 화면 경로별로 실행하고 시간은 관찰값으로 기록 |
| `page-border-toggle.test.mjs` | 상시 | active | 쪽 테두리/배경 미리보기 버튼 토글 | — | 수동 |  |
| `page-border-keeps-background.test.mjs` | 상시 | active | 테두리만 바꿔도 그림·그러데이션 쪽 배경 유지, 채우기 없음 선택과 되돌리기 | issue2816/imgbrush_total_page_fill.hwpx, basic/NewYear_s_Day.hwp | 수동 | 실제 대화상자 조작 |
| `page-break.test.mjs` | 상시 | active | biz_plan.hwp 강제 쪽 나누기 / "5. 사업추진조직" 문단 앞에 쪽 나누기 삽입 후 페이지 재배치 확인 | biz_plan.hwp | 수동 |  |
| `page-break-caret-reveal.test.mjs` | 상시 | active | Cmd+Enter 쪽 나누기 뒤 새 쪽 캐럿 DOM 재배치와 편집 영역 viewport 자동 스크롤 | — | npm e2e:page-break-caret | dev server 필요 — run-with-vite.mjs 경유 |
| `page-key-scroll.test.mjs` | 상시 | active | PgUp/PgDn 쪽 단위 스크롤 — 건너뜀 없음·쪽 머리 착지·캐럿 추종·포커스 밖 동작 | biz_plan.hwp | npm e2e:page-key-scroll |  |
| `page-setup-orientation-icon.test.mjs` | 상시 | active | 편집 용지 대화창의 용지 방향 아이콘 식별성 | — | 수동 |  |
| `pdf-import-busy-issue8398.test.mjs` | 상시 | active | #8398 PDF 선택·재시도 커서, 파일/바이트/드롭 열기, Worker 취소와 기존 문서 보존 | pdf/pr8224/lseg-tab-insert-2020.pdf, para-001.hwp | 수동 | 실제 최적화 WASM, 조판 수치 검사가 아닌 UI 상태 계약 |
| `pdf-import-dialog-issue8411.test.mjs` | 상시 | active | #8411 PDF 가져오기 화면·키보드·한도·시간 초과·재시도 | pdf/issue8403/image-patterns.pdf | 수동 | 실제 최적화 WASM·Worker, 두 테마와 작은 화면의 UI 계약 |
| `pdf-import-split-module.test.mjs` | 상시 | active | #11307 PDF 가져오기 모듈 지연 로드·변환·재열기와 미리보기 실패 후 내보내기 | pdf/lseg-06-multisize-2022.pdf | 수동 | Vite 개발 서버와 분리 빌드한 `pkg/`·`pkg-pdf/` 필요 |
| `pdf-page-progress-issue8413.test.mjs` | 상시 | active | #8413 실제 PDF 쪽 진행률·취소·기존 문서 보존 | pdf/issue8413/resource-policy/resource-8k.pdf | 수동 | RHWP_PDF_PROGRESS_INPUT/PAGES로 37쪽 실물 검증도 수행 |
| `pdf-password-issue8415.test.mjs` | 상시 | active | #8415 암호 입력·재시도·취소 | pdf/issue8415/authentication/password-r6.pdf | 수동 | 실제 Worker 인증·기존 문서 보존 |
| `pdf-render-diff-report.mjs` | 상시 | active | Report-only visual diff between browser Canvas output and SVG-deri | — | npm+CI | legacy-name |
| `picture-corner-resize-ratio-issue10851.test.mjs` | 상시 | active | #10851 그림 모서리 조절점의 비율 유지, 가운데 조절점의 한 방향 조절, 넘겨 끌기·최소 크기·Undo | 새 문서 | npm e2e:picture-corner-resize | 실제 마우스 드래그, run-with-vite.mjs |
| `plugin-lifecycle.test.mjs` | 상시 | active | 플러그인 호스트 — allowlist·트랜잭션 1스냅샷·롤백·unload 회수 | — | npm e2e:plugin-lifecycle |  |
| `print-pdf-issue3126.test.mjs` | 상시 | active | #3126 same-origin iframe 인쇄/PDF UX, 상태 불변, #2524/#2525 browser PDF 회귀 | render-p35-font-native-bitmap.hwpx, hwpx/hwpx-02.hwpx | 수동 | native dialog는 Chrome/Edge 수동 절차 병행 |
| `equation-host-glyph-replay.mjs` | 상시 | active | 수식 글꼴 공급 여부에 따른 Canvas2D 화면·인쇄·복원, 독립 SVG와 CanvasKit 대조 | eq-01.hwp | 수동 | legacy-name · HYHWPEQ.TTF 1.13 공급 시 추가 검사 |
| `hyperlink-bookmark-spaces-issue9898.test.mjs` | 상시 | active | 공백과 퍼센트 문자가 있는 책갈피 이름을 보존하고 저장본에서 링크를 따라 이동 | 합성 HWP·HWPX | 수동 | 실제 브라우저 포인터 입력 |
| `hyperlink-pdf-issue6963.test.mjs` | 상시 | active | #6963 링크 dialog, HWP/HWPX 저장·재열기, Chromium PDF URI·영역 및 뷰어 클릭 | 새 문서, basic/Textmail.hwp, hwpx_sample2.hwpx | 수동 | full Chrome headless, PYTHON의 pypdf 필요; native picker/print만 캡처 |
| `probe-image-repaint-issue3315.mjs` | 진단 | active | Issue #3315 Track 4 종결 측정 — 그림 1장 문서의 타이핑·`document-changed`·개체 이동 비용을 그림 없음과 대조 (#2520 프로브 형식, 브리지 메서드별 내역 포함) | images/tiger01.jpg | npm e2e:issue-3315-perf | 시간 수치는 비-CI 진단 |
| `probe-input-perf-issue3137.mjs` | 진단 | active | Issue #3137 거대 표 셀 입력의 mutation·cursor update·focused repaint·operation·2-rAF·long task 성능 매트릭스 | issue1949_giant_cell_nested_tables_perf.hwp/.hwpx | npm e2e:issue-3137-perf | 시간 수치는 비-CI, 문서·cursor·focused repaint·flush 계약만 hard assertion |
| `pr2260-vscode-zoom-menu.test.mjs` | 상시 | active | [PR #2260 검증] rhwp-vscode 배율 메뉴 — 호스트 Chrome CDP 로 webview 하네스 구동. | — | 수동 |  |
| `issue-4224-pua-f02fb-small-right-triangle-canvas2d.test.mjs` | 상시 | active | #4224 한컴 문자표 U+F02FB 일반 TextRun을 작은 오른쪽 방향 삼각형으로 Canvas2D 투영 | basic/pau-004.hwp | npm e2e:issue-4224 | raw IR 보존·공개 글꼴 tofu 차단 |
| `renderer-baseline-native-diff.mjs` | 유틸 | active | 렌더러 baseline — studio vs native 산출 대조 | — | CI |  |
| `pattern-image-replay-api.mjs` | 유틸 | active | CanvasKit 이미지·반복 shader API 계약 모형 | — | 수동 | `renderer-contract.test.mjs`에서 import |
| `renderer-baseline-contract.mjs` | 유틸 | active | CanvasKit runtime 실패 진단 정규화 helper | — | 수동 | `renderer-baseline.mjs`에서 import |
| `renderer-baseline.mjs` | 유틸 | active | 렌더러 baseline 스윕 러너 (manifest 기반 다문서 측정) | — | npm+CI |  |
| `renderer-contract.test.mjs` | 상시 | active | 렌더러 백엔드 계약 검증 (plane/replay 정합) | — | npm+CI |  |
| `report-generator.mjs` | 유틸 | active | E2E 테스트 HTML 보고서 생성기 | — | 수동 |  |
| `responsive.test.mjs` | 상시 | active | #6118 서식 바 경계·문단 더보기, #6138 도구 한 줄 스크롤, #6187 모든 너비·낮은 높이의 눈금자 표시와 grid 정렬 검증 (resize 프레임 공백 검증은 별도) | — | npm e2e:responsive + CI |  |
| `ruler-document-switch.test.mjs` | 상시 | active | 문서를 바꿔 열면 눈금자가 새 문서의 쪽을 다시 그린다 (`document-view-loaded`) — 문단 여백이 같은 문서를 잇달아 열 때 앞 문서 눈금이 남는 회귀 가드 | 누름틀-2024.hwp · 253E164F57A1BC6934-empty.hwp | npm e2e:ruler-document-switch |  |
| `page-virtualization-image-failure.test.mjs` | 상시 | active | #6042 실제 Chromium에서 첫 embedded-image decode 실패를 주입하고 PageRenderer fallback 뒤 scheduler·image job·flow layer 정착을 검사 | test-image.hwp | 수동 |  |
| `run-render-diff.mjs` | 유틸 | active | render-diff CI 러너 (canvas/pdf diff 오케스트레이션) | — | npm+CI |  |
| `run-with-vite.mjs` | 유틸 | active | Vite dev server 기동 + 임의 명령 실행 공용 러너 (VITE_URL 주입, 종료 코드 전파) | — | npm e2e:undo-depth |  |
| `page-shortcut-browser-default.test.mjs` | 상시 | active | Ctrl+F·P·O 가 포커스 위치와 무관하게 Studio 명령을 한 번만 실행하고 브라우저 찾기·인쇄·파일 열기로 넘어가지 않음 | 새 문서 | npm e2e:page-shortcut | 실제 키 입력(CDP), run-with-vite.mjs 경유 |
| `save-as-format.test.mjs` | 상시 | active | 저장 출력 포맷 선택 (file:save-as-hwp / file:save-as-hwpx) E2E — #1613 | biz_plan.hwp, hwpx/footnote-01.hwpx | 수동 |  |
| `save-shortcut-browser-default.test.mjs` | 상시 | active | Ctrl+S 가 한글 IME 상태·포커스 위치와 무관하게 문서 저장으로 가고 브라우저 페이지 저장(HTML)으로 넘어가지 않음 | 새 문서 | npm e2e:save-shortcut | 실제 키 입력(CDP), run-with-vite.mjs 경유 |
| `select-all-cmd-a.test.mjs` | 상시 | active | 한컴 정합 ⌘A — 본문 전체·셀 내용만·셀 블록 해제·표 하이라이트·포커스 밖 전역 경로·IME 키·전체 삭제 회귀 | 새 문서, hml/formatting_table.hml | npm e2e:select-all-cmd-a | dev server 필요 — run-with-vite.mjs 경유 |
| `scenario-runner.mjs` | 유틸 | active | 시나리오 실행기 + 렌더 트리 측정기 + 규칙 검증기 | — | 수동 |  |
| `wasm-artifact-check.mjs` | 유틸 | active | #7473 앱 초기화 중 실제 수신 WASM과 빌드 manifest SHA-256 대조 | — | 수동 | `helpers.mjs`에서 opt-in, `tests/wasm-artifact-check.test.ts`로 실패 경계 검사 |
| `vite-server.mjs` | 유틸 | active | Vite dev server 기동·종료 공용 헬퍼 — vite Node API(createServer) in-process 기동, 로그는 customLogger 로 target/ 에 유지 | — | 수동 | `run-render-diff.mjs`·`run-with-vite.mjs`에서 import |
| `shape-inline.test.mjs` | 상시 | active | 도형 인라인 컨트롤 — 커서 이동 및 텍스트 삽입 | — | 수동 |  |
| `shift-end.test.mjs` | 상시 | active | shift-return.hwp Shift+End 블록 선택 | shift-return.hwp | 수동 |  |
| `status-page-number.test.mjs` | 상시 | active | #5749 상태 표시줄 쪽 번호가 물리 순번이 아니라 문서 쪽번호를 따르는 계약 | 쪽기준.hwp | npm e2e:status-page-number |  |
| `table-border-hover-resize-issue4117.test.mjs` | 상시 | active | #4117 셀 선택 모드 클릭 없이 표 경계 hover → 리사이즈 커서·드래그 동작 — 이동 스톰 60회 중 엔진 호출 ≤2 단정으로 task 2010 랙 재발 방지 | — | npm e2e:issue-4117-border-hover | dev server 필요 — run-with-vite.mjs 경유 |
| `table-border-width-list.test.mjs` | 상시 | active | 셀 테두리/배경 창과 표/셀 속성 창의 테두리 굵기 목록이 5.0mm까지이고 저장된 굵은 선이 창에 보이는지 | 새 문서 | 수동 | — |
| `table-delete-row-selection.test.mjs` | 상시 | active | 셀 드래그 선택 뒤 줄·칸·표 지우기에서 선택 하이라이트가 빈 공간에 남지 않음 | 새 문서 | npm e2e:table-delete-selection | 실제 마우스 드래그, run-with-vite.mjs 경유 |
| `table-guide-grid-arrangement-issue7025.test.mjs` | 상시 | active | #7025 그리드 보기(두 쪽·맞쪽·여러 쪽)에서 표 리사이즈 안내선이 그 쪽의 실제 X 를 따르는지 — 마커 left 를 `getPageLeftResolved` 기준값과 대조하고 단일 열 공식으로 되돌아가면 실패 (#685 의 출력 축 잔여) | — | npm e2e:issue-7025-grid-overlay | dev server 필요 — run-with-vite.mjs 경유 |
| `table-picture-resize-1282.test.mjs` | 상시 | active | E2E 테스트 (Issue #1282): 회전된 표 셀 내부 picture 리사이즈. | ta-pic-001-r-쪽영역안제한.hwp, ta-pic-001-r-쪽영역안제한 | 수동 |  |
| `tac-prefix-page-handoff-issue7491.test.mjs` | 상시 | active | 실제 셀 Enter 8회 후 TAC의 다음 쪽 소유·상단·본문 끝 좌표 | issue6882/synth_cell_enter_table_growth.hwp | 수동 | fresh WASM / CDP; 저장 셀 높이는 별도 계약 |
| `tac-inline-create.test.mjs` | 상시 | active | 빈 문서에서 인라인 TAC 표 직접 생성 (Issue #32) | — | 수동 |  |
| `tac-inline-table.test.mjs` | 상시 | active | 인라인 TAC 표 배치 검증 (Issue #31) | tac-case-001.hwp | 수동 |  |
| `tac-verify.test.mjs` | 상시 | active | E2E 자동 검증: 인라인 TAC 표 조판 (Issue #33) | — | 수동 |  |
| `task-871-clipboard-priority.test.mjs` | 상시 | active | 외부 클립보드가 rhwp-studio 내부 클립보드보다 우선되어야 함 (Task 871) | — | npm e2e:clipboard-priority |  |
| `text-flow.test.mjs` | 상시 | active | 텍스트 플로우 (입력, 줄바꿈, 엔터, 페이지 넘김) | — | npm e2e |  |
| `textbox-insert-floating-1280v2.test.mjs` | 상시 | active | E2E 테스트 (Issue #1280 v2): 삽입 글상자 = floating + 글앞으로(InFrontOfText) | — | 수동 |  |
| `textbox-picture-1171.test.mjs` | 상시 | active | E2E 테스트 (Issue #1171): 사각형 글상자(Shape text_box) 안 picture | tac-img-02.hwp | 수동 |  |
| `textbox-picture-insert-1171.test.mjs` | 상시 | active | E2E 테스트 (Issue #1171 v2): 사각형 글상자 위에 이미지 드롭 → 본문(body) sibling 삽입 | tac-img-02.hwp | 수동 |  |
| `textbox-picture-ops-1273.test.mjs` | 상시 | active | E2E 테스트 (Issue #1273): 사각형 글상자(Shape text_box) 안 picture 의 / 마우스 드 | tac-img-02.hwp | 수동 |  |
| `inline-control-ctrl-drag-copy.test.mjs` | 상시 | active | 글자처럼 취급하는 표·그림을 Ctrl 을 누른 채 끌어 복사 — 원본 보존, 자기 칸 안 복사, 한 번에 되돌리기, Ctrl 없이 끌면 옮기기 | — | 수동 | dev server 필요 — run-with-vite.mjs 경유 |
| `theme-auto-dark.test.mjs` | 상시 | active | Chrome Auto Dark Mode 대응 | — | 수동 |  |
| `theme-bootstrap.test.mjs` | 상시 | active | 초기 테마 bootstrap | — | 수동 |  |
| `theme-mode.test.mjs` | 상시 | active | 보기 > 테마 | — | 수동 |  |
| `toolbar-color-activation-issue6635.test.mjs` | 상시 | active | #6635 색상 버튼 Enter/Space·마우스 활성화, Tab 이동·Esc 닫기·포커스 복원, 선택 보존과 색 적용·undo | 없음 | npm e2e:issue-6635 | dev server 필요, native picker 창 표시는 별도 검증 |
| `style-combo-issue9452.test.mjs` | 상시 | active | #9452 스타일 목록 열림 유지, 재클릭·Escape·외부 클릭 닫기, 선택 적용 | hwp3-sample16-hwp5-2024.hwp | 수동 | 실제 Studio 마우스·키 입력, 스타일·실행 취소 기록 확인 |
| `toolbox-visibility.test.mjs` | 상시 | active | 기본 도구 상자 접기/펴기와 표시 상태 저장·복원 | — | npm e2e:toolbox-visibility |  |
| `topmost-hittest.test.mjs` | 상시 | active | E2E 테스트 (Issue #1280 v2): 겹침 클릭 = "최상단 개체" 선택 | textbox-under-image.hwp | 수동 |  |
| `topmost-lifecycle.test.mjs` | 상시 | active | E2E 테스트 (Issue #1280 v2): 겹침 최상단 선택 → 연산 lifecycle | textbox-under-image.hwp | 수동 |  |
| `typesetting.test.mjs` | 상시 | active | 조판 품질 검증 (문단부호 표시 상태) | — | 수동 |  |
| `cross-section-selection.test.mjs` | 상시 | active | #7983 교차 구역 선택 변경 거절, 문서·선택·히스토리 보존 및 동일 구역 대조군 | hml/aligns.hml 기반 합성 2구역 | npm e2e:cross-section-selection | 구역 병합은 미지원 |
| `undo-contracts.test.mjs` | 상시 | active | 편집 undo 계약 실동작 검증 (Task #2301), #7977 HF/FN 보조 평면 문자 입력·undo/redo, #7984 Unicode 원문 범위의 모두 바꾸기·undo/redo | — | npm e2e:undo |  |
| `undo-delete-fragment-bytes.test.mjs` | 상시 | active | [#5769] 다문단 선택 삭제 조각 undo 저장 바이트 왕복 동일성 (Delete 키 → Ctrl+Z → exportHwp 대조) | — | npm e2e:undo-delete-fragment-bytes |  |
| `undo-typing-stored-layout.test.mjs` | 상시 | active | 입력·한글 조합을 실행 취소·다시 실행·조합 취소한 뒤 저장된 줄 배치(쪽수)와 HWP 저장 바이트가 편집 전과 같음 | s-hwpx-02.hwpx, no-auto.hwp, extracted.hwp, tail_spacing.hwp | npm e2e:undo-typing-stored-layout | 실제 키 입력·CDP IME 조합 |
| `undo-depth-issue5769.test.mjs` | 상시 | active | [#5769] 혼합 세션(선택 삭제+재입력 R라운드) 실효 undo 깊이 무축출 계약 — 슬롯 합 0·조각 경로 다수 라운드(≥⌈R/2⌉, 짧아진 문단은 refill 분기)·스택 전량 복원·새 문서 상태 복귀. 회귀 시 예산 축출로 ③④가 깨진다 | — | npm e2e:undo-depth | E2E_DEPTH_ROUNDS 로 스모크 |
| `undo-object-selection.test.mjs` | 상시 | active | E2E: undo/redo 후 개체/표 선택 stale ref 해제 (Task #2303) /  / 계약: undo/r | — | npm e2e:undo-object-selection |  |
| `unsaved-changes-guard.test.mjs` | 상시 | active | #886 저장되지 않은 변경사항 보호 모달 | — | npm e2e:unsaved-guard |  |
| `unsupported-format-error.test.mjs` | 상시 | active | 미지원 문서 오류 알림 후 정상 문서 재로드 | field-01.hwp | 수동 |  |
| `zoom-fit-mode-persistence.test.mjs` | 상시 | active | 쪽 맞춤/폭 맞춤 선택 저장과 문서 로드 시 복원 — 새 문서 쪽 크기로 재계산, 수치 배율은 맞춤 해제 | 2010-01-06.hwp · 253E164F57A1BC6934-empty.hwp | npm e2e:zoom-fit-mode |  |
| `zoom-dialog-transaction.test.mjs` | 상시 | active | #6109 사용자 배율 오류·ARIA·Enter/Escape/취소와 배치+이동+배율 단일 transaction — 최종 상태 `recalcLayout()` 1회 | — | npm e2e:zoom-dialog-transaction | dev server 필요 — run-with-vite.mjs 경유 |

| `hyperlink-ui-issue6963.test.mjs` | 상시 | active | #6963 한컴형 링크 UI·우클릭·방문 색·undo/redo·드래그 선택 | 새 문서 | 수동 | 실제 WASM 필요 |
| `memo-delete-undo.test.mjs` | 상시 | active | #8017 메모 기준 글자 Backspace·Delete 삭제와 Ctrl+Z·Ctrl+Y의 메모·범위 복원, 떨어진 삭제 병합 유지 | 새 문서 | npm e2e:memo-delete-undo | 실제 Studio 키 입력·fresh WASM |
| `memo-ui-issue9011.test.mjs` | 상시 | active | #9011 본문·표 셀 메모 추가·편집·삭제, undo/redo 및 HWP/HWPX 저장·재열기 | 새 문서 | npm e2e:memo-ui | 실제 Studio 메뉴·fresh WASM |

| `host-font-input-issue9165.test.mjs` | 상시 | active | #9165 셀 입력의 호스트 글꼴 페이지 조회와 입력 지연 | 합성 3쪽 표·RHWPHostFixture | npm e2e:issue-9165 | Canvas2D, 공급자 3조건 |
| `host-font-provider-issue7403.test.mjs` | 상시 | active | #7403 호스트 face 선택·동명 교체·실패 복구·저장 이름/dirty 보존 | 새 문서·합성 TTC·번들 Noto·basic/issue2007_nested_cell_pagination_42065.hwp | npm e2e:issue-7403 / e2e:issue-7403-canvas2d | 명시적 CanvasKit/Canvas2D, 측정·paint·SVG 경계 포함 |

| `issue-7593-dyad-display.test.mjs` | 상시 | active | dyad와 복합 수식의 실제 표시·CanvasKit 누락 방지 | `samples/issue7593/` 2개 | 수동 | `VITE_URL=… node e2e/issue-7593-dyad-display.test.mjs --mode=headless`; Native/fresh WASM 전쪽90% 선행 확인; 실제 WASM 바이트·내용·replay 진단 |

| `ruler-resize-support.mjs` | 유틸 | active | 시험지 실행을 제외한 ruler 상태 조회 보조 함수 | — | — | 회귀 실행 진입점 없음 |
| `supplementary-private-glyph-replay.test.mjs` | 상시 | active | #8389 보충 사설 문자 공급 글꼴의 실제 glyph replay | tests/fixtures/fonts/RHWPHostFixture-Regular.ttf | 수동 | 기존 c417310cab 도입 파일의 목록 누락 보완, 검사 내용 변경 없음 |

| `char-outline-canvaskit.test.mjs` | 상시 | active | #8369 투명한 글자 외곽선·공통 점선 실제 CanvasKit 소비 | tests/fixtures/char_outline_types/outline.hwp | 수동 | software surface, 번들 Noto 효과 대조 |
| `cell-block-font-editing-issues8137-8146.test.mjs` | 상시 | active | #8137·#8139·#8140·#8146 실제 셀 블록 복사·보호 칸·언어별 글꼴·IME/모달 | 새 빈 문서 | 수동 | 실제 키와 CDP IME 조합 |
| `browser-local-program-layout-issues8143-8320.test.mjs` | 상시 | active | #8143·#8320 Canvas2D·CanvasKit 공통 원본 TrueType 전진 | `tests/fixtures/fonts/RHWPHostFixture-Regular.ttf` | 수동 | OS 설치 글꼴 없이 실제 900 HU 원본 전진을 검증 |
| `special-space-shortcuts.test.mjs` | 상시 | active | 한컴 호환 고정폭 빈칸(반띄움: Win/Linux Ctrl+Space · macOS Alt+Space · 보조 Alt+Shift+Space, IME 유령 입력 중복 방지) · 묶음 빈칸(Ctrl+Alt+Space / Ctrl+Shift+Space) 입력·조판 폭·선택 치환·Undo/Redo(본문·머리말·각주)·복사/붙여넣기 출처 승계·선택 보호·HWPX `<hp:fwSpace/>`/`<hp:nbSpace/>` 및 HWP 왕복 | 새 문서 | npm e2e:special-space-shortcuts | dev server 필요 — run-with-vite.mjs 경유 |
| `hangul-2022-shortcuts.test.mjs` | 상시 | active | 한컴 2022 단축키 번들(Alt+L/Ctrl+G,P 두벌식 오타 수정, Ctrl+K,E/M,K/M,F/M,T/M,E chord·IME·Escape 취소, Ctrl+F10, Alt+Shift+P/S, Ctrl+Shift+Insert, F5·표 개체 P, Ctrl+Shift+Delete 회귀 방지) | 새 문서 | npm e2e:hangul-2022-shortcuts | dev server 필요 — run-with-vite.mjs 경유 |
| `row-line-drag-content-floor.test.mjs` | 상시 | active | 표 안쪽 가로선 끌기 — 줄어드는 줄이 내용 높이에서 멈추고 표 높이가 보존되는지, 한 번에 되돌려지는지 검증(본문 표·표 안의 표) | — | 수동 | dev server 필요 — run-with-vite.mjs 경유 |
