---
kind: guide
status: active
canonical: mydocs/manual/cli_commands.md
last_verified: 2026-10-14
---

# rhwp export-png 명령 매뉴얼

## 개요

HWP 문서를 PNG 이미지로 내보내는 native Skia raster backend 도구. PR #599 에서 도입된 `PageLayerTree` 기반 raster output. SVG 와 달리 픽셀 단위 결정적 raster 출력으로 인쇄용/이미지 검증용/공공 자산 파이프라인에서 사용.

## 사전 조건

- **`native-skia` feature 빌드 필수** (기본 빌드에는 미포함)
- 빌드: `cargo build --locked --target-dir target/pr-review -j 8 --features native-skia --bin rhwp`

## 사용법

```bash
rhwp export-png <파일.hwp> [옵션]
```

### 옵션

| 옵션 | 단축 | 설명 |
|------|------|------|
| `--output <폴더>` | `-o` | 출력 폴더 (기본: `output/`) |
| `--page <번호>` | `-p` | 선택 쪽 (0부터 시작, 여러 번 지정 가능, 중복·범위 밖 번호는 실패) |
| `--json` | | stdout에 전체 쪽수·실제 산출물 경로·bytes JSON만 출력 |
| `--metadata-only` | | PNG 없이 전체 쪽수 JSON만 출력 |
| `--render-tree-output <폴더>` | | 같은 문서의 선택 쪽 render tree를 함께 저장 |
| `--profile <프로필>` | | screen(기본)/print/high-quality/fast-preview |
| `--compat 2022\|2024` | | 목표 한글 조판 세대 (기본 2022) |
| `--font-environment <JSON>` | | 명시적인 조판·출력 글꼴 환경 |
| `--font-path <경로>` | | 폰트 파일 탐색 경로 (여러 번 지정 가능) |
| `--scale <배율>` | | 렌더링 배율 (기본: 1.0) |
| `--max-dimension <픽셀>` | | 한 변 최대 픽셀 (longest edge). 자동 scale 계산 |
| `--vlm-target <프리셋>` | | VLM (Vision-Language Model) 입력 프리셋 |
| `--dpi <값>` | | DPI 메타데이터 (PNG `pHYs` chunk). 인쇄 워크플로우 크기 힌트 |

### JSON의 실제 대체 글꼴 관측

Native PNG를 실제로 그리는 동안 고른 대체 face는
`nativeFontSupply.localFallbacks`에 기록한다.

- `records`: 요청한 `requested`, 선택한 `resolved`, 공급 출처 `source`
  (`custom`·`system`·`bundled`·`legacy`)와 요청 스타일 `bold`·`italic`.
- `missingRequests`: 준비된 후보 중 해당 문자의 glyph를 찾지 못한 요청 글꼴 이름.
  본문 문자 자체는 보고서에 담지 않는다.
- `state`: 관측을 완료하면 `complete`, 상한 초과 또는 일부 페이지 실패면 `partial`,
  `--metadata-only`로 실제 출력하지 않았으면 `notRendered`.
- `scope`: `nativeTextTypefaceSelection`. 이미지 내부 SVG·메타파일의 별도 글꼴 선택까지
  관측했다는 의미는 아니다.
- 상한은 항목 256개·요청/해결 이름 합계 64 KiB다. 초과한 관측은
  `droppedObservations`에 집계하며 완전한 결과로 표시하지 않는다.

관측 범위는 이번 명령에서 실제로 출력한 쪽이다. `--page`를 사용했다면 선택하지 않은 쪽의
글꼴 선택까지 포함하지 않는다. `requested`는 렌더러에 전달된 요청 이름이며, 출력 전 치환이
있으면 원본 이름과의 연결은 `mappings`에서 확인한다.

실제로 일반 대체를 선택한 요청 이름은 `genericFallbacks`에도 합친다.
원래 글꼴이나 명시 공급 face를 정상 선택한 것은 일반 대체로 세지 않는다.
`mappings`·`resources`는 출력 전 공급·치환 준비 기록이며 실제 선택 관측과 구분한다.
다운로드 실패가 `unavailable`에 있어도 설치된 대체 face로 그릴 수 있다.
자동 검수는 `state`와 `missingRequests`를 함께 확인한다. 관측이 `complete`라는 사실만으로
원본과 같은 조판이나 모든 문자의 정상 표시를 보장하지 않는다.

```bash
rhwp export-png 문서.hwpx --json -o output/png > output/png-report.json
jq '.nativeFontSupply.localFallbacks | {state, scope, records, missingRequests}' output/png-report.json
```

### VLM 프리셋

AI 파이프라인 + VLM 연동 사용 사례. `--vlm-target` 으로 입력 사양 자동 조정.

| 프리셋 | 한 변 최대 | 픽셀 한도 | 비고 |
|---|---|---|---|
| `claude` | 1568 px | 1.15 MP | Claude Vision (Anthropic) |
| `gpt4v-low` | 512 px | 262K px | GPT-4V low detail (OpenAI) |
| `gpt4v-high` | 2000 px | 1.54 MP | GPT-4V high detail (별칭: `gpt4v`) |
| `gemini` | 3072 px | 9.44 MP | Google Gemini |
| `qwen-vl` | 2240 px | 5.02 MP | Qwen-VL 28×28 patch (별칭: `qwen`) |
| `llava` | 672 px | 452K px | LLaVA / OSS CLIP backbone |

프리셋 이름은 하이픈/밑줄 모두 허용 (`gpt4v-low` = `gpt4v_low`). 대소문자 무시.

### 옵션 우선순위

scale 결정 순서 (실제 픽셀 수 영역 영역 결정):

1. **`--scale <배율>`** — 명시 지정 시 최우선
2. **`--max-dimension` / `--vlm-target`** — 명시 시 한도 안에 들어가도록 자동 scale 계산 (가장 작은 결과 선택)
3. **`--dpi <값>`** — 위 모두 미지정 시 `scale = dpi / 96.0` 자동 계산 (#614)
4. (옵션 없음) — 기본 scale 1.0

`--dpi` 영역 영역 메타데이터 영역 영역 위 결정 영역 영역 무관 영역 영역 항상 적용 — 실제 픽셀 수 영역 영역 영향 부재 (`pHYs` chunk 만 삽입).

`--vlm-target` + `--dpi` 동시 사용 가능 — 픽셀 한도 (`--vlm-target`) + 메타데이터 (`--dpi`) 영역 영역 독립 동작.

### DPI 메타데이터 (`--dpi`)

PNG `pHYs` chunk 에 DPI 메타데이터를 삽입하여 인쇄 시점 크기 힌트로 사용한다. **메타데이터 전용** — 실제 래스터 픽셀 수에 영향 부재.

- `--dpi 96` — 1.0× 동등 메타데이터 (기본 SVG 출력과 정합)
- `--dpi 300` — 인쇄 표준 DPI (`--scale` 미지정 시 `scale=3.125` 자동)
- `--scale 2 --dpi 150` — `--scale` 명시 + DPI 메타데이터만 별도 (auto-scale 미적용)
- `--vlm-target gpt4v --dpi 200` — VLM 픽셀 한도 + DPI 메타데이터 동시 적용

**`--dpi` 미지정 시** `pHYs` chunk 미삽입 (opt-in, 기본 PNG 동작 100% 보존).

`pHYs` chunk 의 PPM (pixels per meter) 변환: `ppm = round(dpi / 0.0254)`. PNG spec §11.3.5.3 정합.

### 사용 예시

```bash
# 전체 페이지 PNG 내보내기 (기본)
rhwp export-png samples/exam_kor.hwp

# 특정 페이지 (page 17 = index 16) 만 내보내기
rhwp export-png samples/exam_kor.hwp -p 16

# 출력 폴더 지정
rhwp export-png samples/exam_kor.hwp -o my_output/

# 한컴 전용 폰트 (HY견명조 등) 가 시스템에 없을 때 ttfs 디렉토리 지정
rhwp export-png samples/exam_kor.hwp --font-path ./local-fonts

# 여러 폰트 디렉토리 지정
rhwp export-png samples/exam_kor.hwp \
  --font-path ./local-fonts \
  --font-path /usr/share/fonts/truetype/nanum

# 고해상도 (2배 배율, 인쇄용)
rhwp export-png samples/exam_kor.hwp --scale 2.0

# 한 변 1024 픽셀 한도 (LLaVA-style)
rhwp export-png samples/exam_kor.hwp --max-dimension 1024

# Claude Vision 입력 (1568 px / 1.15 MP 자동 조정)
rhwp export-png samples/exam_kor.hwp --vlm-target claude

# Google Gemini 입력 (3072 px / 9.44 MP 한도)
rhwp export-png samples/exam_kor.hwp --vlm-target gemini

# GPT-4V high detail (별칭 gpt4v 도 동등)
rhwp export-png samples/exam_kor.hwp --vlm-target gpt4v-high
rhwp export-png samples/exam_kor.hwp --vlm-target gpt4v

# Qwen-VL (별칭 qwen 도 동등)
rhwp export-png samples/exam_kor.hwp --vlm-target qwen

# LLaVA / OSS CLIP (672 px 한도)
rhwp export-png samples/exam_kor.hwp --vlm-target llava

# AI 파이프라인 통합 (Claude + 한컴 폰트)
rhwp export-png samples/exam_kor.hwp \
  --vlm-target claude \
  --font-path ./local-fonts \
  -o output/claude_input/

# 인쇄용 300 DPI (auto-scale 3.125)
rhwp export-png samples/exam_kor.hwp --dpi 300

# scale 명시 + DPI 메타데이터만 별도 (auto-scale 미적용)
rhwp export-png samples/exam_kor.hwp --scale 2 --dpi 150

# VLM 픽셀 한도 + DPI 메타데이터 동시 적용
rhwp export-png samples/exam_kor.hwp --vlm-target gpt4v --dpi 200
```

### 출력 dimension 예시 (exam_kor page 17 기준, native 1123 × 1588)

| 옵션 | 출력 dimension | pixel count |
|---|---|---|
| (기본) | 1123 × 1588 | 1.78 MP |
| `--scale 2.0` | 2246 × 3175 | 7.13 MP |
| `--scale 0.5` | 562 × 794 | 0.45 MP |
| `--max-dimension 1024` | 725 × 1024 | 0.74 MP |
| `--vlm-target claude` | 898 × 1269 | 1.14 MP (≤1.15 MP) |
| `--vlm-target gpt4v-low` | 362 × 512 | 0.19 MP (≤512 px / 262K) |
| `--vlm-target gpt4v-high` | 1414 × 2000 | 2.83 MP → 한도 cap (≤1.54 MP) |
| `--vlm-target gemini` | 2173 × 3072 | 6.68 MP (≤3072 px / 9.44 MP) |
| `--vlm-target qwen-vl` | 1583 × 2240 | 3.55 MP (≤2240 px / 5.02 MP) |
| `--vlm-target llava` | 475 × 672 | 0.32 MP (≤672 px / 452K) |
| `--dpi 300` (auto-scale 3.125) | 3509 × 4961 | 17.4 MP |

VLM 프리셋 영역 영역 dimension 영역 영역 페이지 native 비율 + 한 변/픽셀 한도 영역 영역 의 가장 작은 결과 영역 영역.

## 출력 파일명 규칙

- 단일 페이지 (`-p` 지정): `{파일명}.png`
- 전체 페이지: `{파일명}_001.png`, `{파일명}_002.png`, ...

페이지 번호는 1부터 시작 (사용자 친화), 내부 인덱스는 0부터 시작 (`-p` 옵션).

## 폰트 fallback 동작

본 도구는 다음 순서로 폰트를 검색:

### 1. 사용자 지정 (`--font-path`) — 최우선

`--font-path`로 TTF·OTF·TTC 파일이나 해당 파일이 있는 디렉터리를 순서대로 공급한다. 같은 글꼴 계열을 여러 경로에서 공급하면 첫 경로의 글꼴들로 스타일을 고른다. 그 경로에 요청한 문자가 없으면 뒤 경로에서 같은 스타일의 글꼴을 찾는다. 예를 들어 같은 Regular의 영문·한글 파일이 나뉘어 있으면 두 경로에서 각 문자를 그릴 수 있다.

예시 경로 `./local-fonts`는 사용자가 합법적으로 보유한 로컬 폰트 디렉터리로 바꾼다. 폰트 파일의
라이선스와 재배포 가능 여부는 별도로 확인한다.

### 2. 시스템 FontMgr — 한글 fallback chain

CharShape.font_family 가 시스템에 없는 경우 다음 순서로 fallback:

```
[CharShape.font_family,]
Noto Sans KR,
Noto Serif KR,
Noto Sans CJK KR,
Noto Serif CJK KR,
Nanum Gothic,
Nanum Myeongjo,
Malgun Gothic,
맑은 고딕,
Batang,
바탕,
Apple SD Gothic Neo,
AppleMyungjo,
DejaVu Sans,
Arial,
sans-serif
```

### 3. Skia legacy typeface — 마지막 fallback

위 모두 실패 시 Skia 의 `legacy_make_typeface` 호출. 시스템에 한글 글리프 보유 폰트가 전혀 없는 경우 사각형(豆腐) 표시.

## 한컴 전용 폰트 지원

한컴 워드프로세서가 사용하는 한컴 전용 폰트 (HY견명조, HY헤드라인M, HY견고딕 등) 는 시스템 fontconfig 에 자동 등록되지 않을 수 있다. 이 경우 PNG 에서 정확한 한컴 시각을 재현하려면:

```bash
rhwp export-png input.hwp --font-path /path/to/ttfs
```

ttfs 디렉토리에 한컴 전용 폰트가 있는 경우 자동 매칭.

## 출력 형식

각 PNG 는:
- **포맷**: PNG (RGBA, 8-bit)
- **DPI**: `--dpi` 옵션 지정 시에만 메타데이터 영향 (미지정 시 `pHYs` chunk 부재 — 디코더는 96 DPI 가정)
- **렌더링**: native Skia (skia-safe 0.x)
- **크기**: 페이지 크기 × scale (기본 1.0)
- **메타데이터** (`--dpi` 지정 시): `pHYs` chunk (4-byte X ppm + 4-byte Y ppm + 1-byte unit=meter)

## 빌드 가이드

```bash
# 디버그 빌드
cargo build --features native-skia

# 릴리즈 빌드 (권장)
cargo build --release --features native-skia

# native-skia 테스트
cargo test --features native-skia --lib

# 동시성을 조정해야 할 때만 test harness 인자로 전달한다.
cargo test --features native-skia --lib -- --test-threads <현재_환경에_맞는_값>
```

`native-skia`만 Cargo feature다. `skia`를 feature 뒤에 쓰면 이름 filter가 되어 전체 lib 회귀 대신
`skia`가 포함된 테스트만 실행한다.

## 비목표 (현재 단계)

다음은 현재 단계에서 미지원 — 향후 task 후보:

- 복잡한 텍스트 shaping (kerning / GSUB / GPOS)
- 완전한 수식 (Equation) native replay (현재 placeholder/fallback)
- ~~raw-svg native replay~~ (PR #720, P6 단계 완료)
- ~~다른 VLM 프리셋 (GPT-4V / Gemini / Qwen-VL / LLaVA)~~ (PR #735, Task #613 완료)
- form object native replay (현재 placeholder)
- CanvasKit (browser/WASM) PNG export
- Skia visual regression fixture pipeline
- PNG 비-pHYs 메타데이터 chunks (gAMA, sRGB, iCCP 등)

## 단위 환산 참고

| 변환 | 공식 |
|------|------|
| HWPUNIT → mm | `hu × 25.4 / 7200` |
| HWPUNIT → px (96DPI) | `hu × 96 / 7200` |

## 트러블슈팅

### 한글이 사각형(豆腐)으로 보임

시스템에 한글 폰트가 없거나 CharShape.font_family 가 시스템 fontconfig 에 등록 안 됨.

**해결:**
1. `--font-path` 로 한글 폰트 디렉토리 지정 (권장)
2. 시스템에 Noto Sans KR / Nanum / Apple SD Gothic Neo 등 한글 폰트 설치
3. `fc-list :lang=ko` 로 시스템 한글 폰트 확인

### export-png 명령이 인식 안 됨

```
오류: export-png 명령은 native-skia feature 가 활성화되어야 합니다.
```

**해결:** `cargo build --release --features native-skia` 로 재빌드.

### LAYOUT_OVERFLOW 경고

```
LAYOUT_OVERFLOW: page=N, col=M, para=K, ...
```

페이지 본문 영역 초과 경고. PNG 출력 자체에는 영향 없으나 레이아웃 정합 검증용 표시. 본 환경 baseline 영역 (현재 환경의 알려진 영역) 인 경우 무시 가능.

## 관련 명령

- `rhwp export-svg` — SVG 출력 (CSS font chain, 시스템 폰트 fallback)
- `rhwp dump` — 조판부호 구조 덤프
- `rhwp dump-pages` — 페이지네이션 결과 덤프

## 참고

- 본 도구의 본질 영역: PR #599 (refs #536 — 멀티 렌더러 지원 트래킹 이슈)
- 후속 진전: PR #626 (P5 equation replay) → PR #720 (P6 raw SVG replay) → PR #734 (DPI 메타데이터, Task #614) → PR #735 (VLM 프리셋 6종 확장, Task #613)
- DTP 엔진 정체성 (`project_dtp_identity`) — 다층 레이어 / WebGPU / 마스터 페이지 인프라 토대
- `feedback_image_renderer_paths_separate` — SVG (`svg.rs`) / Canvas (`web_canvas.rs`) / Skia (`skia/renderer.rs`) 별도 image 함수, 시각 결함 정정 시 모든 경로 점검
