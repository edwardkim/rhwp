# #11359 렌더링과 클릭 판정 측정

기준 `a06cdbfc602546244bd1a4e0ffec4aac9ba91a6e`과 변경본 `c078ed67428d41c330fe106a682c8d7e185d4b1e`을 비교했다. 문서·측정 자료 추가 커밋은 코드에 영향을 주지 않는다.

## 네이티브 재현 순서

1. 빈 측정 디렉터리의 절대 경로를 환경 변수 `D`로 지정한다. [sizes.json](sizes.json)과 [inputs.json](inputs.json)을 두고, 이 디렉터리의 측정기 파일은 맨 뒤의 `.txt`만 떼어 복사한다. 공개 문서 6종과 글꼴의 SHA-256을 inputs.json과 대조한다. sizes의 각 항목은 파일명, 측정할 쪽수, 표본 선정용 참고값으로 구성한다. 측정기는 앞의 두 필드만 사용한다.
2. 동일 Rust 1.93.1 환경에서 기준과 변경본을 각각 빌드한다. 셸의 `CARGO_TARGET_DIR`에는 전용 빌드 디렉터리를 지정한다. Ubuntu에서는 `cargo build --locked --profile release-test --features native-skia -p rhwp-cli --bin rhwp`, macOS·Windows에서는 `cargo build --locked --profile release-test --features native-skia -p rhwp --lib`를 사용했다. [Linux 빌드 해시](linux-builds.tsv)에 실행 파일과 라이브러리를 구분했다.
3. 매 빌드 직후 `release-test/deps/librhwp.rlib`를 각각 측정 디렉터리의 `base-tools`, `head-tools`에 보관한다. Ubuntu는 [runner.sh](runner.sh.txt)를 base, head 인수로 각각 실행해 [paired.rs](paired.rs.txt)를 시간용과 할당 계수용으로 따로 빌드한다. macOS에서는 Xcode clang 리소스의 lib/darwin, Windows에서는 skia.lib가 있는 디렉터리를 네이티브 링크 검색 경로에 포함한다.
4. 변경본의 저장소 루트에서 `python3 "$D/measure-final.py"`를 실행한다. [측정기](measure-final.py.txt)는 43쪽에 대해 SVG, RGBA, 클릭 좌표와 판정 결과를 파일 단위로 비교한다. Linux에서 CPU 6에 측정 프로세스를 고정했다. 각 쪽의 가로 글자 묶음을 균등한 순번으로 32회 선택한다. 중심점은 시간 측정에도 사용하고, 왼쪽 위·오른쪽 아래·왼쪽 아래 외곽은 정확성만 대조한다. 결과는 OS별 내부 비교에 한정한다.
5. [회차별 합계](native.tsv)에서 run의 단위는 ns이고 count는 Rust의 할당·재할당 호출 수다. 각 모드에서 각각 3회 예열 후 20쌍과 3쌍을 기록한다. [요약](native-summary.tsv)의 감소율은 기준과 후보의 중앙값으로 계산한다. p25·p50·p75는 회차별 감소율의 사분위수다. [파일 해시](native-files.tsv)의 이름은 0부터 시작하는 문서 순번과 쪽 순번을 사용한다.

## WASM과 브라우저

Ubuntu에서 두 커밋 각각에 `python3 scripts/measure_render_diff_wasm.py --source-dir . --profile release --build-mode standard --output "$D/$key-tools/wasm" --package-dir "$D/$key-tools/pkg"`를 실행했다. key는 base 또는 head다. wasm-opt를 적용한 패키지로 비교했다.

- `taskset -c 6 node "$D/compare.mjs"`로 [Node.js 측정기](compare.mjs.txt)를 실행했다. 쪽별로 2회 예열 후 10회씩 실행한 [회차별 시간](web-time.tsv)은 ms 단위다. 네이티브의 검사 좌표 외에 쪽마다 두 고정점을 추가했다.
- [Canvas2D 검사기](browser.cjs.txt)는 환경 변수 `R`에 rhwp-studio/node_modules가 준비된 저장소의 절대 경로를 지정한 뒤 `node "$D/browser.cjs"`로 실행했다. [쪽별 해시](web.tsv)는 두 빌드의 결과가 같은지 확인한 뒤 기록했다.
- [보호 문서 인덱스](files.tsv)에는 문서·Print PDF·TSV의 경로와 해시 및 최저점을 기록했다. 기준과 결과가 바이트 단위로 같은 파일은 저장소의 기존 TSV를 공유한다. [공통 검사](common/hashes.tsv)에는 별도로 실행한 네 문서의 양쪽 TSV와 대표 이미지 해시가 있다.

## 출력 범위에 따른 글꼴 차이

성능 측정 뒤 WASM Visual Sweep의 쪽 선택 문제를 `d58ef64fc9a47f61a5cc644c91e64bae2d4780f8`에서 수정했다. Rust·측정기·WASM 바이너리는 그대로다. 브라우저에 공급할 파일은 작업자 단위로 한 번만 준비하고, WASM Print에는 각 쪽에서 요청한 글꼴 후보만 순서대로 등록한다.

- `VISUAL_SWEEP_CHROME=/snap/bin/chromium node --test --test-concurrency=1 scripts/tests/visual-sweep-{page-fonts,metafile-font-selection,font-environment,font-registration-browser,png-font-supply,observed-fonts,ink-probe}.test.mjs`로 확인했다.
- [쪽 선택별 해시](range.tsv)는 농업직업교육 보고서(agri-vocational) 77·499쪽을 각각 단독, 함께, 역순, 14쪽 발췌, 연속 범위에서 대조한다. 단독·함께·역순은 작업자 1개, 나머지는 2개를 사용했다. 역순의 수정 전 열은 측정하지 않아 비워 두었다. 발췌 쪽은 4, 5, 6, 14, 46, 77, 79, 120, 198, 211, 219, 456, 499, 535다.
- `scripts/visual_sweep.py`에 `--file-target KEY INPUT PRINT_PDF --compat GENERATION --dpi 96 --page-workers 2 --rhwp-bin CLI --silhouette-only --out OUTPUT`을 지정했다. WASM은 `--wasm-pkg PKG`를 추가했다. [등록된 공급 조건](../../../verification/protected-font-supply/README.md)에 따라 문서별 `--font-environment` 및 필요한 `--font-path`와 `--embed-fonts=full`을 적용했다. sample10 WASM에는 samples의 oracle.gif, rdb02.gif, s1.jpg를 `--linked-image`로 각각 지정했다. 일부 쪽은 `--pages`로 고른다.
- [등록된 PDF 정보](print.tsv)는 기존 정본 파일의 pdfinfo 결과다. Creator와 조판 세대는 별개다. 정본 보호 검사는 등록된 SHA로만 비교했으며, 기존 출력의 메타데이터를 근거로 새 기준 PDF를 승인하지 않았다.
- [기존 표시값 대조](comparison.tsv)는 Rust 변경 전후 같은 Linux 환경에서 확인한 쪽들이다. official은 정본, previous는 기존 전쪽 자료, linux_base와 linux_head는 출력 도구를 수정하기 전의 값이다. 발췌 결과가 연속 출력과 달랐던 77·499쪽은 동일 구간으로 다시 확인했다. [66–129쪽](visual/wasm/agri-vocational-p0066-0129.tsv)과 [450–513쪽](visual/wasm/agri-vocational-p0450-0513.tsv)을 별도 보관했다.
- [발췌 처리만 수정해 PNG가 바뀐 쪽](isolation.tsv)은 같은 Rust 변경본에 출력 도구 수정 전후를 적용한 결과다. 각 구간의 기존 canvas-options.json과 font-catalog.json으로 `scripts/export-wasm-png-for-sweep.mjs`를 다시 실행했다. 쪽수·글꼴 환경·PNG 해시를 확인하고 PNG가 모두 같은 문서는 기존 TSV를 재사용했다. 그 외에는 같은 PDF 래스터의 SHA를 대조하고 `visual_sweep.py`의 `write_silhouette_tsv`로 전쪽을 다시 계산했다. [최종 인덱스](files.tsv)의 값이 최종 판정에 사용한 값이다.

## 흐름도 기호 공급

최종 소스 `01d0ad31ff65303c0e63aa5665f7194110ffefad`에서 공통 Wingdings 아래쪽 화살표 변환과 WASM 검증 도구의 공개 글꼴 공급을 추가했다. 성능 표는 앞에서 명시한 성능 변경만 비교한다. 최종 Native와 WASM은 보호 문서 24종을 새 빌드로 다시 출력했다. [변경 쪽](final-changes.tsv)은 출력 도구와 기호 변경을 모두 반영한 값이며, [쪽별 등록 단계](isolation.tsv)는 기호 변경 전 WASM의 차이다. [선택 범위 대조](range.tsv)는 기존 방식, 쪽별 등록, 기호 수정까지 차례로 구분한다.

- 한컴 2020 Print의 77쪽과 211쪽에 쓰인 Wingdings-Regular의 CID 8은 891/1000, CID 9는 1067/1000의 폭이다. 원문 U+F0EA와 U+F0E7을 보존하고 표시용 U+1F87B와 U+1F878을 각각 제공한다.
- Native Skia와 Studio가 사용하는 Noto Sans Symbols2를 검증 도구에서도 공급한다. 문서 내장이나 명시 공급이 있으면 우선하며 해당 글꼴을 요청한 쪽에서만 등록한다. 저장소 파일 assets/fonts/NotoSansSymbols2-Regular.ttf의 SHA-256은 `876598db5f1e3bef2bc77c4d94c5b0d5d2c1620be4878a06f18fb5434e331688`이다. OS에 새 글꼴을 설치하지 않았다.
- [macOS Chrome 확인](mac-arrows.tsv)의 integration은 별도 작업 중이던 `9afecd42360abf4d4e521209cd0685632979aa40`의 관찰값으로 성능 PR의 비교 기준과 구분한다. perf는 성능 커밋의 기존 WASM과 기존 도구, font는 같은 바이너리에 최종 출력 도구만 적용한 값, fixed는 최종 도구와 최종 WASM의 결과다. 77쪽은 단독 및 77·211쪽 동시 출력의 최종 PNG가 일치했다. [77쪽 수정 전](mac-077-before.png) · [77쪽 수정 후](mac-077-after.png) · [211쪽 수정 후](mac-211-after.png).
- 브라우저 측정은 Visual Sweep의 Print Canvas2D에 한정한다. OS의 기본 프린터와 Studio의 전체 인쇄 대화상자는 이번 실험에 포함하지 않았다.

## 최종 채점 재사용 조건

최종 빌드로 5,264쪽 모두 새로 출력했습니다. 등록 PDF와 변환기·해상도가 같은 기준 이미지를 사용했습니다. 출력·기준 PNG의 SHA-256, 채점 코드와 디코더, 채점 방식, 제외 조건이 모두 같은 5,260쪽은 채점 결과를 재사용했고 나머지 4쪽은 다시 채점했습니다. [문서별 재사용 내역](reuse.tsv)

Ubuntu에서 빌드와 Rust 검사를 마친 뒤 두 출력 경로를 병행했다. 이번 작업 전용 래퍼로 Visual Sweep의 PDF 변환과 쪽별 채점 단계에서만 기존 결과를 읽었다. 문서 및 PDF 해시, 호환 설정, PDF 래스터 변환기와 DPI를 확인했다. 같은 문서·경로·쪽의 기존 silhouette-metrics 체크포인트와 새 출력의 identity가 일치해야 재사용하며, 최종 집계 전 각 체크포인트의 세부 값도 대조했다. 원본 검증 도구만으로 재현할 때는 캐시 없이 전체를 채점하면 된다. [선택별 해시](range.tsv)의 마지막 행 유형은 연속 출력이다. 처음 두 열의 구간과 최종 빌드의 구간을 구분해 기재했다.
