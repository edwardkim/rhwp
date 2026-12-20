# PR #10568 검토 — 대형 표 행 경계 및 자동 간격

## 최종 판정

**메인터너 보정 후 수용 가능 — 대형 표·자동 간격·저장 경계의 로컬 검증 완료.** 원 PR과 다른 이슈의 기능을 함께 보존하도록 두 충돌을 조정했으며 모든 직접 검증과 정본 보호 비교를 통과했다.

## 접수 정보

[원 PR #10568](https://github.com/edwardkim/rhwp/pull/10568), 작성자 `planet6897`, 리뷰어 `jangster77`.
원본 head `5c516b1e72973d49a6d8c7761eb30d356408aefd`, 검토 기준 devel `a9d15578607feb54139c52fb5f0808f01454e95c`.
#10564 두 커밋 다음에 원본 13개 커밋을 순서대로 적용하고 이슈 수정과 조정 커밋을 이어서 적용했다.
[원본과 통합 커밋 대응](../assets/issues-oldest-batch11-20261220/pr10568-integration.json) 및 [충돌 분석](../assets/issues-oldest-batch11-20261220/pr10568-rebase.md).

## 변경과 조판 원칙 검토

관세율표(문서 저장소 이슈 1094)의 병합 칸과 저장 행 경계 검사에서 필요한 후보만 먼저 찾아 반복 순회를 줄인다. `stored_span_opening_rows`는 같은 행의 두 독립 열에 저장 재시작이 있는 경우를 수집하고 실제 프레임 판단에서 저장 유효성과 편집 상태를 다시 검사한다. `ending_span_candidate`는 닫히는 행을 먼저 확인해 이전 행 높이 합산을 줄인다. 표의 저장 줄에서 외톨이 줄 보호, 첫 조각의 저장 경계, 이어받는 조각의 완결 여부 및 공백 줄과 안 여백을 보존한다.

`ResolvedParaStyle::automatic_gap`은 문단 `attr2`의 bit 4와 bit 5를 별개로 소비한다. 실제로 붙어 있는 한글-영문·숫자 경계는 원문 위치를 변경하지 않고 한글 글줄 크기의 1/4을 전진한다. 같은 메서드를 줄 채우기, 폭 측정 및 배치에서 사용하며 명시적 공백·개행·제어 경계는 제외한다. 공유 가로선은 우선한 획의 물리 열 좌표를 보존한다. 편람의 대체 글꼴 처리에서는 다시 만나는 저장 경계 사이에서만 실제 변경이 있는 구간의 줄 시작과 공백 메트릭을 함께 갱신한다.

통합 시 다른 이슈의 기능과 충돌한 두 지점을 조정했다. `resolved.rs`의 storage 복사에서 자동 간격 두 필드와 #9656 체크 글머리표 상태를 함께 유지했다. `stored_word_tail.rs`는 원 PR의 공통 경계 구간과 #9707의 누락 TTF 번호 문단 자연 줄 재조판 경로를 유지했다. 독립적인 실제 출력과 관계형 검사를 함께 확인한다.

## 검증 입력과 원 PR의 기록

원 PR 제출 표에 기록된 입력·독립 PDF·TSV 등 72개 파일의 크기와 SHA-256을 대조하여 모두 일치했다. 관세율표는 `Hwp 2020 11.0.0.9172`, `Hancom PDF 1.3.0.550`, 918쪽이다. 73498·82846도 동일 데스크톱 Print 경로다. 편람은 등록된 공식 2024 Print, 공통 제어 문서는 등록된 기존 보호 기준 PDF를 사용한다. 기존 보호본 중 Hwp 2022 메타데이터가 있는 세 제어 문서는 이미 승인된 동일 SHA 보호 기준을 비교한다.

원 PR은 Native와 WASM에서 각각 18개 조건, 1,977쪽을 제출했다. 관세율표 918쪽 최저는 Native 99.10%, WASM 99.11%다. 73498은 56쪽 최저 99.12%/99.15%, 82846은 20쪽 최저 98.80%/98.80%, 편람 기본은 383쪽 최저 99.97%/99.96%, 편람 대체 조건은 383쪽 최저 99.97%/99.95%다. HACCP 72쪽은 98.44%/98.19%다. 원 PR은 Linux에서 기준 920쪽에서 후보 918쪽, `info` 341.97→121.27초, `export-svg` 1226.86→449.78초, `layout-anomaly` 433.69→196.48초라고 보고했다. 이 수치는 원 작성자의 실측이며 Mac 통합 후보의 실측과 구별한다.

Gulim은 원 PR과 파일 해시가 다른 이 Mac의 설치본으로도 PDF 내장 원본의 95개 글리프 outline·끝점·곡선 플래그·전진폭이 모두 일치함을 확인했다. KoPub 6종과 HCR Batang 공개 공급 프로그램의 SHA는 원 PR 설정과 일치한다. [글리프 대조](../assets/issues-oldest-batch11-20261220/pr10568-gulim-pdf-comparison.json).

## 통합 후보 직접 검증

최종 통합 Native·fresh WASM은 각각 18조건 1,977쪽을 검사했다. 13개 직접 조건은 각각 1,590쪽이며 나머지 공통 보호 5조건 387쪽을 같은 후보의 정본 검증에서 확인했다. 후보 최저 Native 98.43%, fresh WASM 98.44%다. 관세율표 918쪽 최저는 Native 99.03%, fresh WASM 99.01%다. 모든 조건은 표시값 98% 이상이다. [Native 전쪽 제출값 대조](../assets/issues-oldest-batch11-20261220/pr10568/native-submitted-comparison.json) · [WASM 전쪽 제출값 대조](../assets/issues-oldest-batch11-20261220/pr10568/wasm-submitted-comparison.json).

원 PR 제출값과 차이가 나는 Native 72쪽·WASM 82쪽을 포함해 원 head를 같은 Mac 글꼴·PDF·호환·DPI 조건으로 직접 빌드해 비교했다. Native 1,196쪽 및 fresh WASM 1,579쪽 중 각 1,194쪽·1,577쪽 PNG가 동일했고, 하락은 0쪽이다. 자영업 보고서 81쪽은 제10차 잔여 #9566의 U+22C5 전진 보정으로 Native 99.65%→100.00%, WASM 99.64%→100.00%로 상승했다. 다른 한 쪽의 로마 숫자 표시 차이는 99.98%를 유지했다. [원 head 빌드 기록](../assets/issues-oldest-batch11-20261220/pr10568/original-head-build-receipt.json) · [Native 동일 환경 비교](../assets/issues-oldest-batch11-20261220/pr10568/original-head-native-comparison.json) · [WASM 동일 환경 비교](../assets/issues-oldest-batch11-20261220/pr10568/original-head-wasm-comparison.json).

#10570·#10571·#10572 추가 후 동일 조건의 최신 Native·fresh WASM 직접 1,590쪽씩 모두 초기 검토 후보 PNG 및 TSV를 보존했다. [Native 재대조](../assets/issues-oldest-batch11-20261220/pr10568/post-10572-native-revalidation.json) · [WASM 재대조](../assets/issues-oldest-batch11-20261220/pr10568/post-10572-wasm-revalidation.json). 34105 관세율표 918쪽도 두 출력에서 모두 동일했다.

정본 보호문서의 #10568 및 #10570 검토 당시 Native·fresh WASM 각 24조건 2,632쪽은 공식값 하락·누락·실패 0건이다. 초기 #10568에서 이전 출력과 SHA가 달라진 각 8쪽은 이전 출력 대비 raw 100.00%였고 #10570 추가 후 전체 PNG가 동일했다. 최신 후보 역시 Native·fresh WASM 각각 2,632쪽 PNG와 TSV를 보존했다. 공통 보호 5조건 387쪽도 원 PR 대비 하락 0건이다. [최신 Native 보호 검증](../assets/issues-oldest-batch11-20261220/protected/native-revalidation-10572.json) · [최신 WASM 보호 검증](../assets/issues-oldest-batch11-20261220/protected/wasm-revalidation-10572.json).

최소 글꼴 전체 회귀 15,696건, Native Skia 라이브러리 4,037건 및 지정 모듈 220건, Native·WASM Clippy와 workspace 빌드·Clippy, 실제 Studio E2E 및 편집·저장 테스트가 통과했다. [최신 Rust 및 fresh WASM 편집·Studio](../assets/issues-oldest-batch11-20261220/pr10572-rust-wasm-studio-validation.json).

## 최종 통합 및 후속 처리

병합 이후 원 PR의 종료 코멘트에 병합 SHA와 고정 raw 증적을 표시한다. 별도 문서 저장소에서 원본이 미확보된 범위는 완료로 주장하지 않는다.
