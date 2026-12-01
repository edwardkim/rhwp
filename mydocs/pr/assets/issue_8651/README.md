# #8651 시각 검증 증적

쪽보다 큰 쪽나눔 없음 비-TAC 자리차지 표를 호스트 글줄과 분리해 다음 쪽으로 이월하는
수정(`task/8651-oversized-table-next-page`)의 전쪽 실루엣 결과다.

## 입력과 기준

| 구분 | 경로 | SHA-256 |
|---|---|---|
| 원본 | `samples/issue8651/policy_research_review_application.hwp` (docs#817, 한컴오피스 2010 저장) | `e5d4a63e8294878c517da87df0a2bbff9f7380e615d86d76b24dde2e80c98128` |
| 기준 PDF | `pdf/issue8651/policy_research_review_application-hwp2024.pdf` | `1e7b3767e72683cd60c42edbc70bf867d361130008664395098c58dcfcaca147` |

- 기준 PDF는 hwp-convert-mcp-2024 client 0.10.0, `--engine 2024`로 다시 인쇄했다.
  Creator `Hwp 2024 13.0.0.4225`, Producer `Hancom PDF 1.3.0.550`, 2쪽(A4).
  docs#817에 있던 기준(Creator `Hwp 2022 12.0.0.4547`)은 인쇄 계약에 따라 기준으로 쓰지 않았다.
- 원본 저장 줄: 문단 0 「<서식1>」 호스트 줄 vpos 0(lh 1100, 줄 간격 660), 뒤 빈 문단 vpos
  1760·3680·5280. 표: 16×4, 쪽나눔 None, 자리차지, 문단 기준 세로 offset 1450HU, 선언 높이 71005HU.

## 실행

- source: `upstream/devel` `a85b3941fb`와 이 브랜치의 `deferred_float.rs` 변경
- Native: `target/pr-review/debug/rhwp.exe`(`--features native-skia`)
- fresh WASM: `scripts/wasm-pack-locked.cmd --target web --out-dir pkg` (같은 source, 빌드 전후 diff 해시 동일)
- 명령: `python scripts/visual_sweep.py --silhouette-only --hwp <원본> --pdf <기준 PDF> --key doc817
  --rhwp-bin target/pr-review/debug/rhwp.exe [--wasm-pkg pkg] --compat 2024 --dpi 96`
- 실루엣: `threshold_boundary_color_support_v1`, 96 DPI, 2px, PDF 래스터 pypdfium2 5.13.0(pdfium 153.0.7999.0)
- 수정 전 기준: 같은 명령, `rhwp.exe` release native-skia, source `a85b3941fb`
  (SHA-256 `E90F13C33C12EDD881A002C03FC764901E094483D873BB7DBDAEF1A9A4899D36`)

## 결과 (`silhouette_raw_match_percent`)

| 쪽 | 수정 전 Native | 수정 후 Native | 수정 후 fresh WASM |
|---|---:|---:|---:|
| 1 | 0.46 | 100.00 | 100.00 |
| 2 | 0.00 | 99.62 | 99.55 |

전체 쪽수: rhwp Native 2 · fresh WASM 2 · PDF 2 (`page_count_mismatch=false`).

2쪽 표 괘선(96 DPI 가로 잉크 행): 한/글 2024 Print 149~1003px, 수정 후 rhwp 149~1003px,
수정 전 rhwp는 1쪽 169~1023px(문단 기준 offset 19.3px만큼 아래)였다.

## TSV 바이트

Windows의 `visual_sweep.py`는 TSV를 CRLF로 기록한다. 저장소 규칙(`eol=lf`)으로 커밋본은 LF다.
스크립트 manifest의 `tsv_sha256`은 CRLF 원본 기준이다.

| 파일 | 원본(CRLF) SHA-256 앞 12자 | 커밋본(LF) SHA-256 앞 12자 |
|---|---|---|
| `native/…_silhouette.tsv` | `b8e17ee9882f` | `0d8a87eadaa5` |
| `wasm/…_silhouette.tsv` | `1ac842b31c2e` | `cc0f6dc3e82b` |
| `base-native/…_silhouette.tsv` | `82dd7b631dff` | `66085af591e0` |
