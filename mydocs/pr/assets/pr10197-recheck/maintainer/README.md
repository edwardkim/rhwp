# #10197 메인테이너 보완 검증

2026-12-15 KST. [재검토](../../../archives/pr_10197_review.md) · [보완 계획과 추가로 발견한 두 경계](../../../archives/pr_10197_review_impl.md)

## 검증할 소스

- planet6897의 [원 PR](https://github.com/edwardkim/rhwp/pull/10197) `1a824f28f039595d6b6c4d0e713d397164c706b4`를 부모 이력에 보존했다. `d28e005642`에서 `layout.rs` 충돌을 풀 때 기존 이체자 선택자 함수 3개와 원 기여의 공급 함수 2개를 남겼다.
- `0c7393b343`에서 `devel`의 `bb7d231c186acba178ac3467ab24dc684861ddb8`까지 반영했다. 메인테이너 보완을 마친 제품 소스는 `eb91a4367b1f131f585110ae9b259472dd8ddfed`다. 기준과 병합을 시뮬레이션한 트리가 이 소스의 트리 `d523e78e5d1f070866c966615773c7c6f42be199`와 일치했다.
- [빌드 SHA-256](builds.tsv)의 `latest`는 기준, `corrected`는 첫 보완, `stored-row-guard`는 저장 줄 보존까지, `paint`가 최종 검증본이다. Native Skia는 `release-test`, 웹은 `wasm-pack` 배포 빌드와 `wasm-opt`를 거친 표준 패키지로 Chrome Canvas2D에서 측정했다.

## 제목 줄바꿈과 괄호

[공개 원본과 독립 PDF 해시](../inputs.sha256)에 있는 신구조문 대비표의 한/글 7.5 저장 HWP와 한/글 2024 인쇄본을 사용했다. `scripts/visual_sweep.py --compat 2024 --dpi 96 --silhouette-only`의 색상 경계 보정 전 2px 실루엣 표시값이다. 최신 기준은 두 출력 모두 41쪽이라 인쇄본 39쪽과 같은 쪽끼리 대응시키지 않았다. 아래의 보완 전 수치는 원 기여를 포함해 충돌을 해소한 `d28e005642`에서 얻었다.

| 조건 | Native 보완 전 최저 → 최종 최저 | 브라우저 보완 전 최저 → 최종 최저 | 전체 39쪽 원본 |
| --- | --- | --- | --- |
| 휴먼명조 TTF 명시 | 91.90 → 98.21% | 92.03 → 98.23% | [Native](native/ttf.tsv) · [WASM](wasm/ttf.tsv) |
| 같은 순서에서 OTF로 교체 | 98.24 → 98.30% | 98.26 → 98.31% | [Native](native/otf.tsv) · [WASM](wasm/otf.tsv) |
| 휴먼명조만 미지정 | 98.23 → 98.28% | 98.25 → 98.30% | [Native](native/unspecified.tsv) · [WASM](wasm/unspecified.tsv) |

[글꼴별 파일명과 순서](target-fonts.tsv)는 공급 조건별로 보완 전후의 해시가 일치했다. [전쪽 대조표](target.tsv)의 234행에서 같은 공급 조건의 `before_raw`보다 `final_raw`가 낮아진 쪽은 없다. 기여자의 `submitted_raw`는 원 PR에 들어 있는 한 벌을 세 조건에 공통으로 병기했다. 제출 환경과의 동일성은 확인되지 않았다. TTF 명시 결과 중 제출값보다 낮은 곳은 Native 39쪽 1건과 WASM 22건이다. [39쪽 하단 괘선](pps-39.png)은 Native 제출 98.23%, 같은 조건의 로컬 보완 전 98.15%, 최종 98.21%다. 최대 차이인 [7쪽 제목](pps-7.png)은 WASM 제출 99.97%, 보완 전 99.77%, 최종 99.80%다. 두 그림은 왼쪽부터 인쇄본, 최종 Native, 최종 WASM이다.

1. `baacd7e665`에서 원본 메트릭 이름이 비었을 때 `stored_bold_advance_program_changed`가 글꼴 목록의 첫 이름을 비교하도록 수정했다. TrueType을 선택하면 뒤따르는 보조 글꼴 이름 때문에 굵은 휴먼명조를 놓치던 경로다. 실제 TTF로 제7조는 ‘다음 각’, 제17조는 ‘장은 본’까지 첫 줄에 들어갔다. [5쪽](native/review_005.png)은 Native 95.73→99.99%, [브라우저](wasm/review_005.png) 95.71→99.90%다. [14쪽](native/review_014.png)은 Native 91.90→99.99%, [브라우저](wasm/review_014.png) 92.03→99.94%다. 글꼴 파일 없이 TrueType을 명시하는 회귀 검사에서도 수정 전 제17조가 실패하고 수정 후 통과했다.
2. `cdae05532b`에서 저장 당시의 제품 버전이 2024보다 앞선 여러 줄 문단에만 이 전진 차이에 의한 재분할을 적용했다. 첫 보완에서는 한컴 2024가 저장한 sample16 HWP·HWPX의 8쪽 공백이 2개와 3개에서 3개와 2개로 바뀌어 ‘포함’이 8px 왼쪽으로 이동했다. 두 형식의 회귀를 확인하고 [해당 줄](generation-control.png)을 복원했다. 두 출력의 8쪽이 99.68%에서 100.00%로 돌아왔다. 두 형식 각 64쪽을 두 렌더러에서 비교한 [256행](generation.tsv)의 최종 PNG가 전부 기준과 같다.
3. `eb91a4367b`까지의 글리프 공급 보완으로 `char_width_decision`이 선택한 낱글자 글꼴을 Native와 Canvas가 소비한다. Canvas에서는 CSS 설정과 굵기 합성 등 윤곽을 그리는 경로가 같은 스타일을 받는다. 줄 배치에 사용하는 원본 스타일은 유지한다. 설정 문자열만 바꾼 중간본에서는 Canvas가 원래 글꼴로 다시 그렸다. [7쪽의 제목 12곳](brackets.png)은 왼쪽부터 인쇄본, 보완 전 Native, 최종 Native, 최종 WASM이다. [괄호 앞쪽 5×16px 영역](bracket-pixels.tsv)에서 회색조 232 미만 픽셀은 보완 전 두 출력 모두 12곳 전부 0개, 보완 후 Native 44~57개, WASM 36~48개다. 여는 괄호와 ‘별’이 분리되는 것을 확대해 확인했다.

## 병합 칸 안의 중첩 표

[양 열의 시작과 본문 하단](continuation.tsv) · [표 경계](continuation.png) · [산식·제목·마지막 괘선](print-native-wasm.png)

- 15~27쪽의 두 열에서 인쇄본과 렌더 트리의 첫 일곱 한글·영숫자가 두 출력의 52행 모두 일치했다. PDF 추출에서 일반 글자보다 더 세어진 문자는 수식 상자에서 확인했다. 이는 열의 시작 위치와 점유를 검증한 결과이며 전체 추출 문자열이 동일하다는 뜻은 아니다.
- 양쪽 열에 ‘붙임 평가항목별’이 이어지는 [23쪽 Native](native/review_023.png) 99.99%, [WASM](wasm/review_023.png) 99.96%다. [27쪽 Native](native/review_027.png)와 [WASM](wasm/review_027.png)은 모두 99.99%다. 마지막 글자 하단 702.4px와 689.7px가 본문 하단 718.1px 안에 들어왔다. [39쪽 Native](native/review_039.png)와 [WASM](wasm/review_039.png)에서 서명란 뒤에 불필요한 쪽이 없다.

## 최신 기준과의 비교

한컴 2020 인쇄본 대조군은 `--compat 2022`로 측정했다. 새로 반영한 이체자 선택자, 그림·표 후속 조각, 글머리표와 본문 위치를 기존 기능의 보존 대상으로 확인했다. [Native](control-native.tsv) · [브라우저](control-wasm.tsv)의 각 202쪽은 기준과 점수가 전부 같다.

| 대조군 | 쪽수 | Native 최저 | WASM 최저 | 확인 결과 |
| --- | ---: | ---: | ---: | --- |
| 이체자 선택자 | 5 | 99.37% | 99.38% | 두 출력의 전쪽 PNG 일치 |
| HACCP | 72 | 98.44% | 98.19% | WASM 69·71쪽의 `․` 38·12픽셀만 변경, 두 쪽 모두 100.00% |
| #10330 [정책 연구 1쪽](policy-1.png) | 5 | 97.55% | 97.49% | 인쇄본과 제목 글꼴이 다르다. 기존 기준과 두 출력 전쪽 PNG 일치 |
| #10298 [NQF 1쪽](nqf-1.png) | 120 | 91.86% | 91.89% | 표제의 글자 폭과 굵기에 차이가 있다. 기존 기준과 두 출력 전쪽 PNG 일치 |

### 정본 24종

- [요약](protected-summary.tsv) · [Native 2,632쪽](protected-native.tsv) · [브라우저 2,632쪽](protected-wasm.tsv). 5,264행의 측정값이 모두 같은 환경에서 새로 빌드한 기준과 같다. 누락과 새 점수 하락은 0건이다. 편람 HWP와 HWPX는 각각 383쪽 전부 하한을 충족했다. 각 형식의 최저는 Native 99.97%, WASM 99.96%다.
- 공식 하한보다 낮은 쪽은 Native 430쪽, WASM 210쪽이다. 두 소스 모두 낮고 PNG까지 같은 639행과, PNG가 달라진 농업직업교육 보고서 WASM 247쪽 1행을 구분한다. 해당 쪽은 공식 100.00%에 두 빌드가 모두 99.95%다. `․` 두 곳에서 각각 5·6픽셀이 달라졌다. 자동으로 수용한 행은 없다.
- Native는 2,632쪽 모두 PNG까지 동일하다. WASM은 2,618쪽이 동일하고 14쪽에서 총 187픽셀이 바뀌었다. 이 14쪽과 위 HACCP 2쪽의 렌더 트리가 기준과 동일하다. 달라진 픽셀은 모두 한점 리더 `․` 또는 하이픈 점 `‧`의 글자 상자 주변 2px 안에 있다. [쪽별 차이](wasm-changed.tsv) · [위치별 차이](ink-details.tsv) · [인쇄본, Native, 기준 WASM, 보완 WASM 순으로 확대한 그림](ink-detail.png).
- 이 187픽셀에서 채널별 절대 차의 합은 Native 대비 22,236→11,688, PDF 대비 24,066→30,474다. 글자 윤곽을 실제 측정한 글꼴로 그리면서 달라진 부분이다. 실루엣 점수가 같은 것만으로 한컴과 농담까지 같아졌다고 판정하지 않았다.

### 글꼴과 재현 한계

[문서별 공급 목록](requested-fonts.tsv)은 등록 순서 1,784행 중 해시 일치 1,704행, 기존 허용 쌍 78행, 지정 파일 미확보 2행이다. 농업직업교육 보고서의 `MG.TTF`(`7a91c5c5…`)를 확보하지 못해 Native는 `mg.ttf`(`d84a02bf…`), WASM은 `MunhwaGothicStd-Regular.otf`(`2a21cc8f…`)로 각 609쪽을 대조했다. 지정 파일과 동등한 것으로 처리하지 않았다. 글꼴 파일은 포함하지 않았다.

[Native 실제 공급](supply-native.tsv)과 [WASM 실제 공급](supply-wasm.tsv)의 분할 실행 각 74개에서 두 빌드의 파일 해시 순서와 유효 환경이 일치했다. `same_supply`는 이 두 소스 사이의 비교다. 정본 생산 환경과 자동 추가된 웹 글꼴 또는 실제 공급 목록이 달랐던 Native 11종과, 대체 파일을 사용한 농업직업교육 보고서의 Native·WASM은 요약에 `effective-diagnostic`으로 구분했다. 정본 하한과 허용 글꼴은 변경하지 않았다.

## 로컬 검증

- Ubuntu 24.04 x86_64에서 저장소의 최소 글꼴 5개만 노출했다. `bwrap`에서 시스템 글꼴 디렉터리를 비우고 `FONTCONFIG_FILE`을 지정해 `fc-list`로 확인했다. Native Skia 라이브러리 58건과 통합 모듈 21개 220건이 모두 통과했다. 모듈별 실행은 [검사 기록](checks.tsv)에 남겼다.
- `scripts/rust-test-suite-manifest.mjs` 생성·기준 SHA 대조와 Node 검사 24건, `scripts/rust-unit-test-tiers.mjs`의 4,092개 단위 테스트 분류를 확인했다. [집중 128건](focus.tsv)에는 #10187 한 건과 #10189 열네 건이 포함된다. Canvas 스타일 검사도 따로 실행했다. `scripts/review_nextest.py`로 실행한 `--locked --cargo-profile release-test --tests --no-fail-fast`의 전체 회귀는 15,215건 통과, 46건 건너뜀이다. 집중·전체 결과는 합산하지 않는다. 로컬 nextest 0.9.137은 권장 버전 0.9.140보다 낮아 별도 CI 시간 관찰 프로필의 JUnit 건너뜀 보고 설정을 인식하지 못했다. 실행은 기본 프로필에서 완료했다.
- 원본 `samples/issue10187/pps_design_eval_guideline_comparison.hwp` 한 건을 `RHWP_SECURITY_SWEEP_SAMPLES_JSON`에 지정해 `security_corpus_regression`을 추가로 실행해 6건이 통과했다. 기존 다섯 전수 검사와 쪽수 원장은 전체 회귀에서 확인했다. `tools/oracle_page_count/regenerate.py`의 원본 선택 함수는 이 HWP의 저장 제품을 확인하지 못해 기본 2020년으로 처리하며, 새 2024 PDF를 선택하지 않는다. 자동 쪽수 원장의 판정 범위에 이 문서를 포함하지 않았다. #10187 전용 회귀와 2024 인쇄본 39쪽 대조로 직접 확인했다.
- 잘림은 `tools/detect_table_clipping.py`의 `check_file`로 이 원본의 SVG 전쪽을 확인했다. 1px 허용 조건에서 기준 41쪽, 후보 39쪽 모두 본문 하단 초과가 없었다. 별도의 `render_page_controlset.tsv`는 이 원본을 포함하지 않는다. 저장소 밖의 92개 문서가 없어 두 소스 모두 측정 0건, 누락 92건으로 끝났으며 통과로 집계하지 않았다.
- 동일 소스에서 `cargo fmt --all -- --check`, 루트와 WASM32 라이브러리 Clippy, `cargo build --locked --workspace`, workspace 전체 대상 Clippy를 확인했다. Clippy는 경고를 오류로 처리했다. 원격 CI와 구분한다.

## 병합 후 대표 쪽 대조

[수용 PR #10352](https://github.com/edwardkim/rhwp/pull/10352)의 병합 커밋은 [4f68f1cc8d5d9cd2daad69520623e3b793751025](https://github.com/edwardkim/rhwp/commit/4f68f1cc8d5d9cd2daad69520623e3b793751025)이다. 최종 제품 소스의 휴먼명조 TTF 출력과 기준 PDF를 다시 대조했다. 원 PR에 실린 1·14·23·35·39쪽, 쪽 이월의 기준이 되는 2·3쪽, 보완한 5·15·27쪽을 확인했다.

| 쪽 | 확인한 부분 | Native | WASM |
| ---: | --- | --- | --- |
| 1 | 현행·개정안·사유의 시작 | [99.97%](native/review_001.png) · [겹침](native/overlay_001.png) | [99.92%](wasm/review_001.png) · [겹침](wasm/overlay_001.png) |
| 2 | 일반 문단의 마지막 줄 | [99.99%](native/review_002.png) · [겹침](native/overlay_002.png) | [99.91%](wasm/review_002.png) · [겹침](wasm/overlay_002.png) |
| 3 | 글자 겹침이 있는 문단의 마지막 줄 | [99.99%](native/review_003.png) · [겹침](native/overlay_003.png) | [99.96%](wasm/review_003.png) · [겹침](wasm/overlay_003.png) |
| 5 | 제7조 제목과 본문 | [99.99%](native/review_005.png) · [겹침](native/overlay_005.png) | [99.90%](wasm/review_005.png) · [겹침](wasm/overlay_005.png) |
| 14 | 제17조 제목과 본문 | [99.99%](native/review_014.png) · [겹침](native/overlay_014.png) | [99.94%](wasm/review_014.png) · [겹침](wasm/overlay_014.png) |
| 15 | 부칙과 별표 사이의 경계 | [99.99%](native/review_015.png) · [겹침](native/overlay_015.png) | [99.82%](wasm/review_015.png) · [겹침](wasm/overlay_015.png) |
| 23 | 두 열의 붙임 시작 | [99.99%](native/review_023.png) · [겹침](native/overlay_023.png) | [99.96%](wasm/review_023.png) · [겹침](wasm/overlay_023.png) |
| 27 | 마지막 조각과 본문 하단 | [99.99%](native/review_027.png) · [겹침](native/overlay_027.png) | [99.99%](wasm/review_027.png) · [겹침](wasm/overlay_027.png) |
| 35 | 양쪽 서식과 강조 영역 | [99.96%](native/review_035.png) · [겹침](native/overlay_035.png) | [99.98%](wasm/review_035.png) · [겹침](wasm/overlay_035.png) |
| 39 | 검토서 서명란과 표 종료 | [98.21%](native/review_039.png) · [겹침](native/overlay_039.png) | [98.23%](wasm/review_039.png) · [겹침](wasm/overlay_039.png) |

표의 값은 96dpi에서 색상 경계를 보정하기 전 2px 실루엣 일치율이다. [대표 쪽의 측정값과 이미지 해시](review-pages.tsv)에 전체 픽셀 일치율과 내용 픽셀 중심 보조값도 기록했다. 같은 렌더 트리와 그림에 Visual Sweep의 쪽별 분석을 적용했을 때 자동 검토 후보는 Native 0/10쪽, WASM 0/10쪽이었다. 이 후보 수는 대표 10쪽에만 해당한다. 글자 윤곽과 색 차이가 남아 있으므로 픽셀 일치율을 쪽 배치 판정과 구분했다.
