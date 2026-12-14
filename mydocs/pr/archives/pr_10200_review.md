# PR #10200 재검토 — 글 뒤 그림, 표의 범례 이월과 Canvas 회색조

## 최종 판정

**승인**. 기존 보완 요청을 해결했습니다. HACCP 39쪽 끝 칸은 비어 있고 40쪽에만 범례가 있습니다. 원본 72쪽은 두 렌더러 모두 98% 이상입니다. 로고 문서의 글머리 기호 폭은 글꼴 차이로 남습니다. 대조군과 보호 문서에서 새 하락은 없었습니다.

[일반 병합 커밋](https://github.com/edwardkim/rhwp/commit/254a65f9fc23014649662f8975a36d3dffbf92cc)은 `254a65f9fc23014649662f8975a36d3dffbf92cc`입니다. [실행 시간 자료 게시](https://github.com/edwardkim/rhwp/actions/runs/49320841631/job/151763366583)에서 `sourceMergeSha`가 병합 SHA와 일치하며 `published=true`, 자료 커밋 `0d2f4e3dabe117522b3ab0a9feeb980d2dcc8f90`임을 확인했습니다. [세 이슈 자동 종료](https://github.com/edwardkim/rhwp/actions/runs/49320841634)와 각 이슈의 완료 상태도 확인했습니다.

## 접수 정보

[planet6897 님의 #10200](https://github.com/edwardkim/rhwp/pull/10200)은 `devel` 대상 일반 PR입니다. 재검토 담당은 `edwardkim`입니다.
[12월 11일 보완 요청](https://github.com/edwardkim/rhwp/pull/10200#issuecomment-7614687590) 당시 `1185dd815e`에서는 HACCP 39쪽 끝 칸에 다음 쪽 범례가 먼저 나왔고, 7·32·36·40·42·45·71쪽이 양쪽 모두 90% 미만이었습니다.
[12월 14일 답변](https://github.com/edwardkim/rhwp/pull/10200#issuecomment-7685221085)과 제출 커밋 `5a694b569f3b9849de701202fd4290c9d3d6917f`을 대조했습니다.
기여자의 `423b9995ed`가 저장된 표 조각과 병합 셀의 줄 이월을, `9d32627ecd`가 꼬리말 로고의 기준 위치를 수정했습니다. 메인테이너의 제품 보정 없이 원 기여를 검토했습니다.

## 변경과 검토 범위

### 조판 원칙 준수 검토

- [#10170](https://github.com/edwardkim/rhwp/issues/10170)에서 문단의 저장 줄이 차지한 높이와 글 뒤로 배치한 그림의 원점을 구분했습니다. 글 뒤 그림을 배치해도 이미 전진한 본문 커서가 문단 시작으로 돌아가지 않습니다. 빈 문단을 기준으로 위아래에 글을 두는 표의 바깥 위 여백도 확인했습니다. 발췌본의 첫 줄 높이 1,200과 줄 간격 360에 이어 다음 줄의 저장 위치는 1,560 HWPUNIT입니다. 제목과 본문, 뒤 표의 세로 위치를 인쇄본과 대조했습니다.
- [#10185](https://github.com/edwardkim/rhwp/issues/10185)에서 한컴이 저장한 표의 첫 조각 높이, 다음 문단의 첫 줄 위치와 표의 바깥 여백을 대조했습니다. 이어진 조각으로 넘어온 그림은 원래 줄의 세로 오프셋을 다시 더하지 않습니다. 앞 조각의 빈 칸이 차지한 공간과 실제 그림을 그리는 쪽을 구분합니다. `stored_span_content.rs`의 병합 셀 줄 경계를 `scan/runner/row_step.rs`에서 수용 높이와 대조하고 `continuation/fragment/{budget,emit}.rs`에서 행 점유와 이월량을 계산합니다. `table_layout.rs`와 `table_partial.rs`에서 남은 줄의 위치와 그림을 확인했습니다. 저장 줄이 유효한 경로만 대상으로 합니다.
- 32쪽의 마지막 행 이월, 35~36쪽의 빈 상자, 39~40쪽 범례, 42·45쪽의 그림, 70~71쪽의 병합 셀 마지막 줄을 확대 판독했습니다. 39쪽 도면 두 장과 아래 빈 칸이 유지되고 40쪽 첫 표에만 범례가 나옵니다. 뒤 제목·도면은 원래 순서입니다. 70쪽에 들어가지 않은 마지막 줄이 71쪽으로 이어지고 뒤 문단이 겹치지 않습니다. `header_footer_carried_hosts_with_storage`가 적용 시작 쪽을 계산하며 `stored_picture_band_line`이 문단 기준 그림의 원점과 그 아래 글줄을 구분합니다. 첫 쪽 로고와 새마을 보고서 95쪽의 꼬리말을 확인했습니다. 문서 이름이나 특정 쪽 번호에 의존하는 제품 분기는 발견하지 못했습니다.
- [#10188](https://github.com/edwardkim/rhwp/issues/10188)에서 Canvas의 두 경로가 `effect_baked_picture_bytes`로 회색조·흑백 래스터를 처리합니다. SVG·Skia와 같은 RGB 가중치 0.299·0.587·0.114를 적용합니다. 발췌본 2쪽에서 PDF가 지정한 두 이미지 영역을 96dpi로 환산해 평균 밝기(0~255)를 확인했습니다. 첫 도면은 한컴 197.58, WASM 204.28 → 198.39이고 둘째 도면은 한컴 215.81, WASM 220.12 → 216.66입니다. [이미지별 수치와 영역](../assets/pr10200/grayscale.tsv)을 남겼습니다.

## 검증 입력과 결과

고정한 `devel`은 `edd4b3a3fa313b072bc893a4bf6c58dd09747cef`, 그 위에 원 head를 합친 로컬 검증 커밋은 `7226d898dd0105ba5020d3935fedc9740ee7ed79`, 트리는 `89f33e9a73abba624c546207a925a9d1062a7ea3`입니다.
병합 직전 `devel`은 `4abdaf32069a96b6942ab1a6d130f99f2935d611`입니다. 검증 뒤 추가된 변경은 운영 문서뿐입니다. 새 병합 트리 `124f8b87eba175cc5c15f9f49b4834df3c296287`는 검증한 트리와 오늘할일·검토 기록 이외의 모든 파일이 일치합니다.
Linux에서 `scripts/review_base_tools.py --profile release-test`로 비교용 Native Skia와 최적화 web WASM을 각각 빌드했습니다. [실행 파일과 패키지 해시](../assets/pr10200/tools.tsv)를 보존했습니다.

- 최소 글꼴 환경에서 `cargo nextest run --offline --locked --cargo-profile release-test -p rhwp`로 해당 통합 모듈을 선택해 36건이 통과했습니다. 신규 18건과 기존 18건이며, 저장 줄이 없는 그림·공백 문단·표 겹침·배너·연속 문단도 포함합니다. [실행한 검사](../assets/pr10200/tests.tsv)를 확인할 수 있습니다. 전체 회귀와 Native Skia 전체 실행은 변경하지 않은 원 head의 [Full CI](https://github.com/edwardkim/rhwp/actions/runs/49196210902) 결과를 사용했습니다.
- 테스트 목록을 준비한 뒤 검사를 통과했습니다. 변경 Markdown 링크 검사와 `git diff --check`도 통과했습니다. 저장 형식이나 편집 API의 변경은 없습니다.
- [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/49196210902/job/151355400169), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/49196210861), [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/49196210792), [Adapter](https://github.com/edwardkim/rhwp/actions/runs/49196210948), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/49196210872), [인쇄 영수증](https://github.com/edwardkim/rhwp/actions/runs/49196210935)을 확인했습니다. 보조 `pull_request_target` 실행 두 건은 시작 실패 이력이 있습니다. 최종 [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/49200117513) 상태와 필수 검사 결과는 성공입니다. CodeQL 분석 작업은 성공했고 별도 GitHub 코드 스캐닝 집계는 neutral입니다.

## 시각 증적과 남은 차이

[기여자의 인쇄 검증 자료](../assets/issue_10185/README.md)와 같은 공개 HWP와 한컴 2020 Print PDF를 사용했습니다. [입력·기준 PDF·쪽수](../assets/pr10200/inputs.tsv)와 [실행별 TSV 해시](../assets/pr10200/outputs.tsv)를 기록했습니다. `scripts/visual_sweep.py --silhouette-only --rasterizer png --dpi 96`에 Native는 `--rhwp-bin`, 브라우저는 `--wasm-pkg`를 지정했습니다. 모든 수치는 색상 경계 보정 전 2px 내용 실루엣 일치율(%)입니다. 출력이 같은지 판정할 때는 PNG의 SHA-256도 대조했습니다.

| 표본 | Native | fresh WASM |
|---|---|---|
| HACCP 72쪽 최저 | 4.42 → 98.44 | 4.44 → 98.19 |
| 원본 39쪽 | 96.18 → 99.99 | 91.59 → 99.99 |
| 원본 40쪽 | 18.25 → 98.44 | 18.33 → 98.19 |
| 그림 두 쪽 발췌본 최저 | 98.55 → 99.99 | 93.75 → 99.99 |
| 로고 한 쪽, 한컴 글꼴 추가 공급 | 80.88 → 97.68 | 80.97 → 97.77 |

[주요 세 문서와 대조군의 전쪽 수치](../assets/pr10200/controls.tsv)의 `submitted`는 기여자 환경의 제출값이며, 변경 전후는 같은 로컬 환경에서 측정했습니다. HACCP 첫 쪽에 HY헤드라인M을 공급한 결과는 Native 99.81%, WASM 99.81%입니다.
[글꼴을 달리한 로고 대조](../assets/pr10200/logo.tsv)에서는 본문 위치를 고친 뒤에도 연락처 세 줄의 글머리 기호와 주소 글자 폭 차이가 남습니다. 한양신명조 계열 공급본에서 U+2022를 찾지 못했습니다. 한컴바탕으로 기호를 대체한 별도 진단에서 글머리 뒤의 약 8px 차이가 줄었습니다. 원본의 쪽수와 줄바꿈, 문단·표 위치는 한컴과 일치합니다. [기여자의 글꼴 증거](../assets/issue_10185/logo_font_exception.json)를 함께 검토했고 대체 진단값으로 본 측정치를 바꾸지 않았습니다.

추가 대조군 9종 246쪽은 각 렌더러에서 기준과 후보의 점수·PNG가 전부 같습니다. 새마을 보고서 95쪽의 꼬리말은 Native 99.62%, 브라우저 99.61%로 유지됩니다. 이 보고서 159·163쪽과 서비스 설계 문서 2·18쪽에서 이미 있던 98% 미만 차이도 바뀌지 않았습니다. 기여자 별도 표본의 결과는 로컬에서 직접 검증한 12개 공개 입력에 합산하지 않았습니다. [공급 글꼴](../assets/pr10200/target-fonts.tsv)에서 로고 추가 공급분을 구분했습니다.

대표 12쪽씩을 상세 검증했습니다. 양쪽 모두 자동 검토 후보는 0/12쪽입니다. 상세 비교의 픽셀 일치율과 내용 픽셀 중심 자동 일치율은 사람의 판독을 보조하며 실루엣 수치와 구분합니다.

[공식 보호표](../assets/visual-protected-baseline/final.tsv)의 SHA-256은 `e9996c777f1d21726fa80a527968aa73d630ed4dcf877f034e9193463ec1d9e2`입니다. [문서별 공급 규칙](../../verification/protected-font-supply/manifest.json)에 따라 24종을 Native와 fresh WASM에서 각각 2,632쪽씩 검사했습니다. 96dpi에서 입력·PDF·조판 세대·페이지를 일대일로 맞췄습니다. `sample10`에는 지정된 연결 그림 세 장도 공급했습니다. [보호 5,264행](../assets/pr10200/protected.tsv) 모두 점수가 기준과 후보에서 같습니다. PNG도 5,235행이 일치합니다. [편람의 회색조 차이](../assets/pr10200/pixel-differences.tsv)는 HWP와 HWPX의 브라우저 출력 29·53·128·146·166·185·193·204·211·212·213·215·239·245쪽, 총 28행에서 확인했습니다. 각 쪽은 저장한 렌더 트리가 같고 실루엣이 100.00%입니다. 변한 픽셀은 전부 회색이며 해당 영역의 RGB 채널별 절대 차이 평균은 각 쪽에서 한컴 인쇄본과 Native 양쪽에 더 가까워졌습니다. HWPX 원본에서 밝기·대비가 0이고 효과가 `GRAY_SCALE`인 그림을 확인했습니다.

나머지 한 쪽인 화학물질 표시 기준 34쪽의 하단 표는 회색조 그림과 무관합니다. [Chrome 실행 조건](../assets/pr10200/chrome.json)을 확인하고 GPU를 끈 전쪽 재실행과 34쪽 단독 실행에서 각 빌드의 PNG를 재현했습니다. 렌더 트리의 표시값이 같아 Canvas 호출도 대조했습니다. [원점 이동 285회](../assets/pr10200/chemical-canvas.tsv)의 x는 같고 y는 1/150px 위로 이동했습니다. 387픽셀이 달랐고 본문 내용·줄 소속·표 위치에 보이는 변화가 없었습니다. 실루엣은 양쪽 모두 100.00%입니다.

공식 표시값보다 낮은 Native 430행과 WASM 210행은 [같은 글꼴 환경에서의 리뷰 하한](../../manual/verification/visual_verification_governance.md)에 따라 이 환경의 고정 devel 실측값을 적용했습니다. 공식값은 그대로 두었습니다.

[글꼴 공급](../assets/pr10200/supply.tsv) 1,784개 항목은 지정 해시 1,717개, 허용 쌍 65개, 별도 대조 2개입니다. 농업직업교육 보고서에서는 `MG.TTF`(`7a91c5c5…`)를 확보하지 못해 `MunhwaGothicStd-Regular.otf`(`2a21cc8f…`)를 두 빌드에 똑같이 공급했습니다. 이 문서의 609쪽은 두 렌더러 모두 쪽별로 일치합니다. 해당 파일을 정본의 허용 쌍으로 등록하지 않았습니다.

[대표 쪽 관측](../assets/pr10200/font-probe.tsv)과 [실제 비교 실행](../assets/pr10200/font-compare.tsv)의 입력·공급 목록·브라우저 등록 face·선택 기록을 양쪽에서 대조했습니다. 보호 문서의 관측 기록은 두 빌드가 같습니다. 개선 대상인 HACCP에서는 브라우저의 66~72쪽 묶음 중 67·70쪽 담당 워커만 기존에 요청하던 바탕 두 이름을 요청하지 않았습니다. 같은 파일 목록과 face 집합을 공급했고, 두 쪽 모두 99.93%에서 100.00%로 개선됐습니다. Native 자동 웹 글꼴 환경 차이, 실제 대체 글리프나 Canvas 글자 요청이 관측되지 않은 경우, 농업 보고서의 대체 공급 때문에 대표 쪽 사전 도구의 공식 영수증이 일부만 생성됐습니다. `observations`가 0인 행에서 특정 글리프에 해당 파일이 쓰였다고 단정하지 않았습니다.

## Merge 후 contributor PR comment 계획

병합 커밋과 CI, [Visual Sweep 가이드](https://github.com/edwardkim/rhwp/blob/devel/mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment), [상세 비교](../assets/pr10200/detail.tsv)를 연결합니다. 원본의 39·40쪽, 표 발췌본 2쪽과 로고 1쪽의 review·overlay를 해당 병합 SHA로 고정합니다. 제출 그림과 같은 쪽의 로컬 측정값을 구분하고 글머리 차이를 명시합니다. 게시 전 이미지 해시를 확인하고 `--body-file`로 게시한 뒤 본문과 이미지 표시를 확인합니다.
