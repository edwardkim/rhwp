# #10166 오른쪽 정렬 어울림 OLE 차트 옆 차선 검증

- base `upstream/devel` 3e53eba9f0, 후보 `task/10166-square-ole-lane-alignment`
- 기준 PDF: MCP `hwp2024Convert` engine 2020, `Hwp 2020 11.0.0.9172` Hancom PDF Print
- 측정: `scripts/visual_sweep.py --silhouette-only`, 96 DPI, `silhouette_raw_match_percent`
  (색상 경계 보정 전 2px 내용 실루엣), Native release(native-skia)·fresh WASM
- 글꼴: `RHWP_FONT_PATH` = KoPub 디렉터리 + 사용자 글꼴 디렉터리, WASM 은 같은 두 경로를 `--font-path` 로 공급

## 입력

공공 통계 보도자료 「산업활동동향」(HWP, 82쪽) 6·7쪽을 `rhwp extract-pages` 로 발췌하고 한컴 2020 으로
다시 저장한 축소본이다. 6쪽 host 문단에 TAC 제목 표와 오른쪽 정렬 어울림 OLE 차트(문단 기준, 오프셋 542,
폭 25511, 왼쪽 여백 1417)가 함께 있고, 뒤 문단의 저장 줄은 cs=0, sw=20718 이다.

| 입력 | SHA-256 | 기준 PDF | PDF SHA-256 | 쪽수 |
|---|---|---|---|---|
| `samples/issue10166/square_ole_right_lane.hwp` | c5d02a27… | `pdf/issue10166/square_ole_right_lane-hancom2020.pdf` | d31d1d24… | 2/2 |
| 원본 82쪽(비커밋, rhwp-issue-docs#1252) | ef535607… | 한컴 2020 Print(비커밋) | f0d502dd… | 82/82 |

## 결과 (raw)

| 입력·쪽 | devel Native | 후보 Native | 후보 fresh WASM |
|---|---|---|---|
| 축소본 1쪽 | 72.61 | 99.35 | 99.39 |
| 축소본 2쪽 | 83.37 | 99.19 | 99.24 |
| 원본 5쪽 | 91.57 | 97.51 | 97.83 |
| 원본 6쪽 | 34.12 | 99.52 | 99.64 |
| 원본 7쪽 | 90.06 | 99.14 | 99.21 |

원본에서 98% 미만으로 남은 32·33·56~59·80쪽은 devel 과 후보가 같다(이 수정과 무관).
5쪽의 남은 차이는 OLE 차트 미리보기 자체의 그리기다.

TSV 원본: `native/`, `wasm/`, devel Native 는 `base/`. `*_review.png` 는 한컴(왼쪽)·rhwp(오른쪽),
`*_overlay.png` 는 한컴만 빨강·rhwp만 파랑(Native, 2배 확대).
