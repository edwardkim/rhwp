# ttfs/opensource — 오픈소스 대체 폰트 (Git 추적)

`ttfs/` 루트·하위(`hwp/`, `windows/`)는 한컴/MS 저작권 폰트용으로 `.gitignore` 처리되나,
이 디렉터리는 **재배포 가능한 오픈소스(OFL) 폰트**만 담아 Git 으로 추적한다.

## 수록 폰트

| 파일 | 폰트 | 라이선스 | 용도 |
|------|------|---------|------|
| `NotoSansKR-Regular.ttf` | Noto Sans KR Regular (wght 400, 한글+라틴+글머리/도형 subset) | SIL OFL 1.1 (`NotoSansKR-OFL.txt`) | Task #2190 — CanvasKit 기본 typeface의 KS 기호/Box Drawing coverage |
| `NotoSansKR-ExtraLight.ttf` | Noto Sans KR ExtraLight (wght 200, 한글+라틴 서브셋) | SIL OFL 1.1 (`NotoSansKR-OFL.txt`) | Task #1224 — 한컴 돋움(Haansoft Dotum)·돋움·굴림 계열의 **획 두께 정합** 대체 |
| `RHWPOldHangul-Regular.otf` | RHWP Old Hangul subset | SIL OFL 1.1 (`../../assets/fonts/SourceHanSerifK-OFL.txt`) | Task #4969 — exact-source old Hangul·vertical shaping fixture |

### RHWP Old Hangul 수정본과 SFNT 재현

Adobe Source Han Serif K에서 추출된 서브셋이다. 수정본의 family·full name·PostScript 이름과
CFF 내부 face 이름을 `RHWP Old Hangul` 계열로 변경하고 원본 저작권·OFL 고지는 보존했다.
문서의 원래 요청 이름과 수정본 공급은 렌더러 대체 규칙으로 연결한다.
글리프 charstring 2,215개와 advance·cmap·GSUB·GPOS는 이름 변경 전후 동일하다.

이름 재지정과 웹·Native 출력은 다음 명령으로 재생성한다.

```bash
python3 scripts/rename-old-hangul-font.py --source assets/fonts/RHWPOldHangul-Regular.woff2
```

웹 WOFF2를 runtime에서 해제하지 않고 다음 명령으로도 OTF를 만들 수 있다.

```bash
fonttools ttLib.woff2 decompress \
  assets/fonts/RHWPOldHangul-Regular.woff2 \
  -o ttfs/opensource/RHWPOldHangul-Regular.otf
```

- input SHA-256: `1a45a61e9a320c1bc62ca1401f7b23ceffffe8133dc2a9650ad4e12524f8dcab`
- output SHA-256: `0a32ff354d11c955f819d84d91e695927d41aca0fd74b4a286b6235345101af4`
- output bytes: 456,660
- glyph order·2,215개 outline canonical digest:
  `1acbf3beaa5fc89482271c9653f709655a483a8124f2adcd070c323117b08bc8`

`head.checkSumAdjustment`를 제외한 실질 table과 glyph outline은 WOFF2 source와 동일하다. 이 OTF는 fixture와
exact-source shaping 입력이며 제품 WASM에 자동 embedding하지 않는다.

Studio의 찾기·바꾸기 입력란은 위 OTF에서 파생한 [RHWP Find Old Hangul](../../rhwp-studio/src/styles/RHWPFindOldHangul-Regular.woff2)을 쓴다.
[한양 PUA 변환표](../../src/renderer/pua_oldhangul.rs)의 자모열을 HarfBuzz로 조형한 뒤
각 PUA에 윤곽과 폭을 지정한다. 입력값을 바꾸지 않고 한 문자로 선택·복사할 수 있다.
글꼴의 패밀리와 PostScript 이름을 바꾸고 원본 저작권 고지와 [OFL 전문](../../assets/fonts/SourceHanSerifK-OFL.txt)을 보존했다.

재생성할 때만 Python 환경에 `fonttools==4.62.1`, `brotli==1.2.0`, `uharfbuzz==0.57.0`을 설치하고
저장소 루트에서 `python3 scripts/build-find-old-hangul-font.py`를 실행한다.
스크립트는 [입력란 CSS](../../rhwp-studio/src/styles/find-dialog.css)와 변환표의 문자 범위가 같은지 검사한다.

`NotoSansKR-Regular.ttf`와 대응 WOFF2는 Google Fonts `ofl/notosanskr` variable source를
`wght=400`으로 instance화한 뒤 `tools/subset_noto_sans_kr_regular.py`로 생성한다. 기존
Regular cmap에 `U+2500-257F`, `U+25A0-25FF`를 더해 CanvasKit에서 `■`·`▪` 글머리와
표 테두리 문자가 tofu로 보이지 않게 한다.

- 출처: Google Fonts `ofl/notosanskr` 가변폰트에서 `wght=200` 인스턴스화 후 한글+라틴 서브셋.
- 한컴 돋움 획 두께(페이지 밀도 0.265)에 근접(rsvg 페이지 밀도 0.277). 기존 폴백
  Noto Sans CJK KR Regular(0.378)는 +43% 두꺼워 PDF 대비 본문이 과도하게 굵게 보였다.
- **독립 family 명명**: family/typographic family 모두 `"Noto Sans KR ExtraLight"`, weight
  class 400. wght=200 글리프를 갖되 **"Noto Sans KR" 의 weight-variant 로 등록하지 않는다.**
  (typographic family 를 "Noto Sans KR" 로 두면 fontconfig 가 일반 `"Noto Sans KR"` 요청까지
  ExtraLight 로 가로채 시스템 전역에 부작용 — Task #1224 Stage 4 에서 교정.)

## 사용 경로

1. **SVG 폴백 체인**(`renderer/mod.rs::generic_fallback`): sans 체인에 `'Noto Sans KR
   ExtraLight'` 가 무거운 `'Noto Sans KR'` 직전에 위치. rsvg/브라우저가 이 폰트를 **폰트
   시스템에서 찾을 수 있을 때** 가볍게 렌더.
2. **임베딩**(`svg.rs::find_font_file` → `--embed-fonts`): 고딕 계열 문서폰트의 저작권
   파일 부재 시 이 폰트를 최후 후보로 서브셋. **단, 현 subsetter(typst)는 cmap 을
   제거하므로 브라우저 `<text>` 매핑엔 무효** — 실효 경로는 ① 폴백 체인이다.

## 네이티브 CLI(rsvg) 충실도 활성화

`rhwp export-svg` 의 SVG 를 rsvg 등으로 래스터할 때 ExtraLight 가 적용되려면 이 폰트가
**fontconfig 에 설치**되어 있어야 한다(외부 래스터라이저는 SVG 의 font-family 체인을
fontconfig 로 해석):

```sh
cp ttfs/opensource/NotoSansKR-ExtraLight.ttf ~/.fonts/ && fc-cache -f
```

웹 canonical source는 `assets/fonts/NotoSansKR-ExtraLight.woff2`다. rhwp-studio build는
`rhwp-studio/public/fonts` 링크를 통해 이를 runtime `fonts/`에 포함하고, `font-loader.ts`의
`@font-face` 등록으로 자동 적용한다(별도 설치 불요).
