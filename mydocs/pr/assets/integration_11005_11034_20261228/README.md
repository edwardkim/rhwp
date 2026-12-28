# 표와 수식의 배치, 편집 후 줄 나눔, 의존성 갱신 검토

기여자 PR 6건과 Dependabot 8건을 [22개 커밋](picked.tsv)으로 적용했다. [원 PR별 검사와 검토 SHA](source-ci.tsv), [충돌 해소와 줄 끝 보정](integration.md)을 따로 기록했다. 런타임 코드에 별도 보정은 없었다.

## 쪽별 판정

[검증한 입력과 인쇄본](documents.tsv) 18종 모두 한컴 인쇄본과 쪽수가 맞았다. [전체 비교표](matched.tsv)는 같은 문서·출력 경로·쪽 단위로 읽는다. 요약표 마지막 열의 하이픈은 해당 값이 없다는 뜻이다. 판정값은 96 DPI, 2px 이웃을 사용한 raw 실루엣의 소수 둘째 자리 표시값이다. [비교판과 오버레이](images.md)에서 본문 내용과 줄 위치를 확인할 수 있다.

| 원 PR과 검토 | 주요 확인 범위 | 쪽수 | Native 최저 | WASM 최저 |
|---|---|---:|---:|---:|
| [#11005](../../archives/pr_11005_review.md) | 분수와 인라인 표·그림, 도시생태계 지침 45쪽 | 82 | 99.74% | 99.75% |
| [#11008](../../archives/pr_11008_review.md) | 청원 의결서와 정렬 변형, 기존 중첩 표 대조 | 11 | 98.84% | 98.81% |
| [#11010](../../archives/pr_11010_review.md) | 표의 배치 속성·여백을 바꾼 뒤 줄 나눔 | 1 | 100.00% | 100.00% |
| [#11011](../../archives/pr_11011_review.md) | 순서도와 새 쪽의 표 | 77 | 98.44% | 98.95% |
| [#11014](../../archives/pr_11014_review.md) | 빈 행과 차례, 구형 수식 | 165 | 98.60% | 98.55% |
| [#11017](../../archives/pr_11017_review.md) | 쪽 경계의 그림과 표, 저장 줄 위치 | 32 | 98.78% | 98.77% |

- Native 368쪽 중 276쪽이 100.00%이고 최저는 안전진단 42쪽이다. WASM 368쪽 중 266쪽이 100.00%이고 최저는 이주민 주거 보고서 2쪽이다. 같은 쪽을 대조할 수 있던 342쪽에서 Native 44쪽, WASM 43쪽의 점수가 올랐고 내려간 쪽은 없다.
- #11017의 다섯 문서는 쪽수가 바뀌어 기준판에 대응하는 값 26개씩을 비웠다. [쪽수와 이상 징후](anomalies.tsv)에서 한 칸 표, 첫 조각 높이, 그림 줄 등을 전후로 비교했다. 저장 줄 이탈·넘침·겹침 등 신호의 증가 여부와 내용이 다음 쪽에 이어지는지를 함께 살폈다.
- [이전 편집 결과 대조군](controls.tsv) 두 파일은 수정 전 잘못된 배치를 저장한 원 PR의 재현 자료다. 이 파일을 다시 열기만 하면 잘못 저장된 줄이 남는다. 제품에서 새로 편집한 결과는 [별도 검사](edit.json)했다. 표 속성 7가지와 표 높이 3가지 모두 HWP와 HWPX로 저장·재열기를 두 번씩 거쳐 기대 줄과 기준선을 유지했다.
- 제출 TSV가 없는 추가 대조 문서는 submitted 열이 비어 있다. 제출값보다 낮은 43건은 해당 원 PR을 직접 빌드해 같은 환경에서 문서 전체를 재측정했다. source_head가 있는 468건에서 후보 하락은 없었다. [43건의 픽셀 대조](rgb.tsv) 중 42건은 PNG 바이트까지 같았다. 나머지 한 건인 #11008 대조 문서 5쪽 WASM은 2,652픽셀이 달랐고 판정은 양쪽 99.91%다. 점수 일치를 이미지 동일로 간주하지 않았다. 해당 문서 3쪽의 차례 번호와 #11014의 83쪽 끝 공백 정렬에는 차이가 남는다.

## 재현 조건

기준판은 `9e96b23e110c27bf0a0144466a42d674bc3a4d63`, Rust 렌더러는 `962c8ac5e836d0c861c86da88bd7237a07850a41`이다. 이후 `4b695271dc672f1a18ec324d66a184d952b2e223`까지 의존성·워크플로를 반영했고 `eaf0918ef4`에서 증적의 줄 끝을 정리했다. [실행별 파일 해시](reproduction.tsv)의 mode는 base, candidate, 원 PR 번호로 구분한다. Native는 실행 파일, WASM은 rhwp_bg.wasm 해시다.

한컴 2024 인쇄본은 2024 호환 모드, 2020 인쇄본은 2022 호환 모드를 사용했다. #11011의 저장 정보 Hwp 2018 11.0.0.1623은 [한글 세대 판정](../../../manual/verification/hangul_version_oracle.md)을 따랐다. [글꼴 30개](claim-fonts.tsv)를 양쪽에 명시하고 #11014에는 [원 PR 환경](../issue_861_table_page_top/font-environment.json)도 적용했다. Native가 번들 Noto Sans KR Regular 또는 ExtraLight를 추가한 경우 그 리소스까지 비교해 공급 파일 해시가 같은지 확인했다.

```sh
cargo build --locked -p rhwp-cli --profile release-test --features native-skia --bin rhwp
CARGO_TARGET_DIR=target/pr-review scripts/wasm-pack-locked.sh --target web --out-dir pkg --no-opt
venv/bin/python scripts/visual_sweep.py --rhwp-bin "$bin" --file-target "$name" "$input" "$pdf" --compat "$compat" --dpi 96 --page-workers 4 --embed-fonts=full "${font_args[@]}" "${backend_args[@]}" --out "$out"
```

font_args에는 파일마다 --font-path, 해당 시 --font-environment를 넣었다. backend_args에는 WASM에서 --wasm-pkg과 빌드 경로를 넣었다. 전쪽 수치만 얻을 때는 --silhouette-only를 붙였다. 짧은 문서의 비교판 실행에서는 각 쪽 overlay_metrics의 같은 열을 TSV로 옮겼다. Mac의 새 WASM은 로컬 대체 빌드다. Docker 최적화 빌드는 로컬에서 실행하지 않았다.

## 보호 문서와 실제 Studio

[보호 24종](protected.json)의 [5,264개 판정값](protected.tsv)은 정본과 모두 같았다. Native와 WASM 각 2,632쪽이며 최저는 98.81%, 98.82%다. 두 편람은 각 383쪽을 포함해 검사했다. 보호값을 바꾸지 않았다.

- issue7905는 두 경로에 27개, sample10은 Native 80개와 WASM 66개를 공급했다. 첫 자동 선택에서 빠진 Courier New를 포함했다. sample10 WASM은 oracle.gif, rdb02.gif, s1.jpg를 연결했다.
- spec13 Native는 고정 환경 파일이 없는 항목이다. 실행기가 자동으로 만든 Hancom Sans SemiBold → 한컴바탕 매핑의 해시는 두 버전 모두 `eb53fd4923abf54cf80f9c02d25770eae190127116d64787fc5c2c650a152597`이다. 71쪽의 TSV도 같았다.
- [Chrome에서 실행한 Studio](studio.tsv)에서는 8종 12쪽을 확인했다. 로컬 글꼴 허용 시 1,635개가 열거됐고 1,393개가 감지됐다. CanvasKit 요청 중 5쪽은 CanvasKit, 7쪽은 Canvas2D로 그렸다. 정책검토의 #견고딕, 안전진단의 불완전한 요구 목록, 이주민 주거 보고서의 RHWP Hancom Legacy Equation 때문에 전환됐다. 차단 시 1쪽만 CanvasKit으로 그렸다. 전환은 양쪽에서 같았다. SVG 내보내기와 Studio의 실제 렌더러를 구분했고, 전쪽 WASM 점수는 Canvas2D 기준이다.

## 회귀와 의존성

Mac에서 사용자 글꼴을 차단해 CoreText 사전 검사를 통과한 뒤 Rust 회귀를 실행했다. 초기 격리 규칙이 번들 글꼴 디렉터리까지 차단해 PDF 검사에 실패했다. 공개 번들과 상위 디렉터리 정보만 허용하고 전체를 다시 실행했다.

- `node scripts/with-test-cli.mjs cargo nextest run --locked --cargo-profile release-test --tests --no-fail-fast`에서 관련 37건과 전체 16,409건이 통과했다. 전체에서 43건을 건너뛰었다.
- CI의 Native Skia 라이브러리와 지정 대상 21개에서 4,260건 통과, 11건 무시. doc test는 8건 통과, 3건 무시.
- fmt, native·WASM32·workspace all-targets Clippy, Rust 테스트 목록과 등급 검사, 워크플로 Python 382건과 Node 233건을 확인했다.
- Studio와 Chrome 확장에 각각 npm ci를 적용하고 빌드했다. Studio 3,112건 통과와 2건 건너뜀, 확장 6건 통과를 확인했다. GitHub Actions 14개 파일의 변경은 40곳의 버전 고정이다. [의존성 충돌 처리](integration.md)를 참조한다.
