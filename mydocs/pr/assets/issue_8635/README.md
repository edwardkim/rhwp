# #8635 보고서 부록 Native 한글 출력

[원본 HWP](../planet6897_20261106/pr8642/report-628-original.hwp)의 SHA-256은 `bde80abc635f46e8af68ff9a962229379d17f32bf7939398617774bb40635f66`이다. [195쪽 독립 Print](../../../../pdf/planet6897-20261106/pr8642/report-628-original-2020.pdf)는 한컴 2020 1-up 출력이며 SHA-256은 `34960349fb528ec433dfe0f616eaa275ea9331e15350823ba88f276cc0bd2255`이다. [인쇄 영수증](../planet6897_20261106/pr8642/report-628-print-reference.md)에 원본, 엔진 버전, 작업 ID가 있다. 이슈의 이전 Print는 Hwp 2022 12.0.0.4547 / Hancom PDF 1.3.0.547 출력이며 SHA-256이 `5c22ef4d94b03b91…`로 시작한다.

## 종전 측정

| 당시 조건 | 171–195쪽 Native 최저 | 174쪽 | 193쪽 |
| --- | ---: | ---: | ---: |
| 이슈 #8635의 [Native TSV](../issue_8468/followup/head/native/i628_silhouette.tsv), 광범위 한컴·Windows 글꼴 폴더 | 3.57% | 3.57% | 4.88% |
| #8468의 [앞선 Native TSV](../issue_8468/head/native/i628_silhouette.tsv), 문서별 face 폴더 우선 | 88.85% | 98.33% | 88.85% |
| #8856의 [최소 글꼴 환경 Native TSV](../issue8856/final-20261110/whole/native/report-628/silhouette.tsv), 위 새 Print 사용 | 98.25% | 100.00% | 98.25% |

같은 #8635 기록의 [fresh WASM TSV](../issue_8468/followup/head/wasm/i628_silhouette.tsv)에서 부록 최저는 193쪽 88.72%였다. 이슈는 앞부분의 Native·WASM 공통 미달 12쪽도 별도로 기록했다.

#8597에서 확인한 경로 글꼴 합계 64 MiB 제한 수정은 [통합 PR #8857](https://github.com/edwardkim/rhwp/pull/8857)에 반영됐다. 글꼴 폴더, 코드, 기준 Print가 모두 같은 실험으로 원인을 분리한 기록은 위 표에 없다.

## 기본 Native 출력 195쪽

`a4837e45c2`에 공개 글꼴 경로와 기본 웹폰트 공급을 적용했다. CLI의 글꼴 공급 영수증에는 ‘굴림체’ → D2Coding, ‘한양견고딕’ → NotoSansKR-Regular 대체가 기록됐다. 새 Print와 비교한 [전쪽 2px 실루엣 원점수](native.tsv)는 195쪽 모두 90% 이상이었다. 최저는 1쪽 93.51931%다. 171–195쪽은 99.44691%(194쪽)–99.99788%였고, 174쪽은 99.99619%, 193쪽은 99.85555%였다.

종전 Native·WASM 공통 미달 12쪽(16, 18, 25, 59, 120, 122–125, 136, 143, 155)은 이번 Native 출력에서 모두 97.14564% 이상이었다(16쪽 최저). WASM 측정치는 위의 종전 기록을 인용했다.

## 확인한 원인

`a4837e45c2`에서 ‘굴림체’의 고정폭 대체 사슬은 GulimChe, D2Coding, Noto Sans Mono를 우선한다. 그 사슬에 한글이 없으면 Native는 플랫폼에 문자별 글꼴을 요청한다. 플랫폼의 글꼴 관리자는 `--font-path`로 Skia에만 공급한 글꼴을 열거하지 못한다. 실제 원본에서 웹폰트 대체를 끄고 시스템 글꼴을 DejaVu Sans로 제한하면 독립 Print에 보이는 한글이 사라진다.

수정은 선언 후보와 플랫폼이 모두 놓친 현대 한글 음절(U+AC00–U+D7A3)을 대상으로 한다. 기존 한국어 대체 계열을 사용자 공급 카탈로그와 번들 카탈로그 순서로 조회하고, 실제 글리프가 있는 프로그램을 선택한다. 설치된 원래 서체나 D2Coding에서 한글을 그릴 수 있으면 기존 선택이 우선한다.

## 재현

저장소 루트에서 Native Skia 지원 CLI와 [CI에 고정한 Python 의존성](../../../../.github/workflows/ci.yml)을 사용한다. 아래 Linux 측정에서는 시스템 글꼴을 DejaVu Sans 한 벌로 격리하고, 원본 문서가 요청하는 대체 글꼴은 CLI의 기본 공급 경로로 준비했다. `$RHWP_BIN`은 빌드한 CLI의 경로다.

```sh
out=output/issue8635
mkdir -p "$out/fontconfig" "$out/font-cache"
ln -sf "$(fc-match -f '%{file}' 'DejaVu Sans')" "$PWD/$out/fontconfig/DejaVuSans.ttf"
cat > "$out/fonts.conf" <<EOF
<fontconfig>
  <dir>$PWD/$out/fontconfig</dir>
  <cachedir>$PWD/$out/font-cache</cachedir>
</fontconfig>
EOF
FONTCONFIG_FILE="$PWD/$out/fonts.conf" RHWP_FONT_PATH="$PWD/ttfs/opensource" \
  "$RHWP_BIN" export-png mydocs/pr/assets/planet6897_20261106/pr8642/report-628-original.hwp \
  --profile print --compat 2022 --dpi 96 --json -o "$PWD/$out/native" > "$out/export.json"
python3 scripts/visual_sweep_pdf.py --dpi 96 --prefix "$out/pdf/ref" \
  --pdf pdf/planet6897-20261106/pr8642/report-628-original-2020.pdf
python3 scripts/visual_sweep.py --silhouette-only --png-pair "$out/native" "$out/pdf" \
  --out "$out/metrics"
```

## 부록 한글 문자 영역

[25쪽 문자별 영역 집계](hangul-boxes.tsv)는 기본 글꼴 공급으로 출력한 `a4837e45c2`의 PNG와 새 한컴 Print를 비교한다. PDFium에서 U+AC00–U+D7A3 문자의 `get_charbox`를 읽고 96 dpi의 좌상단 좌표계로 변환해 양 끝을 바깥 픽셀로 내림·올림했다. 회색값 150 미만의 Print 잉크가 있는 영역 16,201개 모두에 Native 잉크가 있었다. 영역들의 합집합에서 Print 잉크 709,445픽셀 중 709,334픽셀(99.98%)은 좌우·상하 2픽셀 이내에 Native 잉크가 있었다. 이 집계는 같은 위치에 획이 있는지 측정하며 단어의 판독 여부는 아래 좁은 영역으로 별도 검사한다.

## 한글 본문 회귀 검사

[Native 회귀 검사](../../../../tests/cases/issue_8635_native_report_hangul.rs)는 같은 HWP를 열고 저장소의 공개 글꼴 폴더를 공급한다. Linux에서는 시스템 글꼴이 없는 전용 Fontconfig 설정으로 자식 프로세스를 실행한다. PDFium의 `page.render(scale=96/72)` 출력과 한컴 PDF의 텍스트 위치로 고른 다음 영역에는 한글 단어만 있다. 96 dpi 출력에서 R·G·B가 모두 150보다 작고 불투명한 픽셀을 센다. 각 단어마다 Print 잉크의 25% 이상을 요구해 숫자, 괄호, 표 선만 남은 회귀를 검출한다.

| 쪽 | 단어 | 좌상단–우하단(px, 우하단 제외) | 한컴 Print 잉크 | Native CLI 기본 글꼴 공급¹ |
| ---: | --- | --- | ---: | ---: |
| 171 | 보험계약자의 | (384,301)–(461,313) | 220 | 292 |
| 174 | 납입최고기간까지의 | (167,261)–(284,273) | 290 | 372 |
| 193 | 증액일시납보험료가 | (153,331)–(272,343) | 328 | 439 |
| 195 | 해약환급금으로 | (565,365)–(659,377) | 251 | 351 |

¹ 시스템 Fontconfig에는 DejaVu Sans만 등록하고 작업 폴더에 글꼴을 두지 않은 Linux에서 `export-png --profile print --compat 2022 --dpi 96`로 얻었다. CLI 영수증에 자동 공급한 공개 웹폰트 자원 7개가 기록됐다. 픽셀 수는 잉크 존재를 검사한다. 서로 다른 글꼴의 자형 일치율을 나타내지 않는다.

Python 재현 환경의 버전은 [시각 계약 CI 설정](../../../../.github/workflows/ci.yml)을 따른다. 배포판 FontTools 4.38.0은 저장소의 `assets/fonts/NotoSansKR-ExtraLight.woff2`를 변환하면서 렌더링 전에 실패했다. CI의 FontTools 4.64.0과 Brotli 1.1.0은 같은 파일을 변환했으며 CLI의 Rust 글꼴 준비 경로도 위 네 쪽을 출력했다.

174쪽 음성 대조군에서는 같은 바이너리·원본·DejaVu 전용 Fontconfig로 `{"id":"issue8635-controlled","substitutions":{}}`를 `--font-environment`에 지정해 자동 웹폰트 대체를 끄고, 공급 글꼴 경로를 비웠다. 영수증에는 ‘굴림체’를 DejaVu Sans로 대체했지만 해당 글리프가 없었다고 기록됐다. ‘납입최고기간까지의’ 영역에서 잉크 0픽셀, 174쪽 전체에서 2px 실루엣 원점수 4.26501%를 얻었다. 같은 조건에서 기본 웹폰트 공급을 켜면 372픽셀, 99.99619%다.

공급 경로만 남긴 부록 25쪽은 다음 명령으로 재현한다. 저장소 밖의 빈 작업 디렉터리에서 시작해 현재 디렉터리의 `ttfs/opensource` 자동 발견을 차단한다. CLI의 `-p`는 0부터 센다.

```bash
root=$PWD
out="$root/output/issue8635"
mkdir -p "$out/empty-cwd" "$out/empty-cache"
echo '{"id":"issue8635-controlled","substitutions":{}}' > "$out/empty-environment.json"
pages=()
for ((page=170; page<195; page++)); do pages+=(-p "$page"); done
(
  cd "$out/empty-cwd"
  export FONTCONFIG_FILE="$root/tests/fixtures/issue_8635/no-system-fonts.conf"
  export RHWP_WEBFONT_OFFLINE=1 RHWP_WEBFONT_CACHE="$out/empty-cache" RHWP_FONT_PATH=''
  "$RHWP_BIN" export-png "$root/mydocs/pr/assets/planet6897_20261106/pr8642/report-628-original.hwp" \
    --profile print --compat 2022 --dpi 96 --json --font-environment "$out/empty-environment.json" \
    --font-path "$root/ttfs/opensource" "${pages[@]}" -o "$out/offline" > "$out/offline.json"
)
python3 scripts/visual_sweep.py --silhouette-only --pages 171-195 \
  --png-pair "$out/offline" "$out/pdf" --out "$out/offline-metrics"
```

### 수정 후 오프라인 실측

Linux의 시스템 글꼴, 웹폰트 캐시 및 작업 디렉터리를 비운 뒤 원본 HWP를 같은 수정 바이너리로 두 가지 글꼴 조건에서 출력했다. 한쪽은 `--font-path`에 저장소의 공개 글꼴을, 다른 쪽은 DejaVu Sans 한 파일만 들어 있는 디렉터리를 넘겼다. 한글 글꼴을 공급한 실행의 영수증에는 ‘굴림체’ 일반 굵기에 Noto Sans KR ExtraLight, 굵게에 Noto Sans KR가 모두 `custom`으로 기록됐다.

| 쪽 | 단어 | 한컴 Print | 수정 전 공개 한글 글꼴 | 수정 후 공개 한글 글꼴 | 수정 후 라틴 글꼴만 |
| ---: | --- | ---: | ---: | ---: | ---: |
| 171 | 보험계약자의 | 220 | 0 | 178 | 0 |
| 174 | 납입최고기간까지의 | 290 | 0 | 235 | 0 |
| 193 | 증액일시납보험료가 | 328 | 0 | 250 | 0 |
| 195 | 해약환급금으로 | 251 | 0 | 169 | 0 |

각 수치는 고정된 단어 영역의 잉크 픽셀 수다. [단어별 실제 PNG 확대 비교](appendix-words.png)에서 한컴 Print, 라틴 글꼴 대조군, 공개 한글 글꼴 공급 결과를 확인할 수 있다. [부록 25쪽 TSV](offline.tsv)에는 같은 독립 PDF와 비교한 수정 전·후 실루엣 원점수도 수록했다. 수정 전 25쪽 점수는 0.60141–18.52849%였고 수정 후에는 24쪽이 90% 이상이었다. 나머지 195쪽은 한글 단어가 복원됐고 페이지 점수는 18.52849%에서 86.78724%가 됐다.
