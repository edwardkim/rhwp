# #10461 3단계 · 같은 세대의 편람 전쪽 검증

## 재현 절차

Linux x86-64, Rust 1.93.1, Python 3.11, Poppler 22.12.0,
Pillow 12.3.0, pypdfium2 5.13.0과 PDFium 153.0.7999.0을 사용했다.
Fontconfig 검색과 `RHWP_FONT_PATH`를 같은 `ttfs/opensource` 디렉터리로
제한하고 `RHWP_WEBFONT_OFFLINE=1`로 기존 웹폰트 캐시를 사용했다.
같은 조건에서 출력한 원 PR의 2022 PDF는 #10361 제출 당시 보관본과 바이트까지 일치했다.
다른 시스템에서 재현할 때는 `export.json`의 글꼴 공급 정보도 대조해야 한다.

[1단계](task_m100_10461_stage1.md)의 원 PR과 devel을 각각 독립된 worktree에서
다음 명령으로 빌드했다. `BIN`은 해당 빌드의 실행 파일이고 `OUT`은 빌드별 새 출력 경로다.

```bash
cargo build --locked --profile release-test --features native-skia --bin rhwp -p rhwp
book='2025 행정업무운영 편람(최종)'
for mode in 2022 2024; do
  "$BIN" export-pdf "samples/$book.hwp" --profile print --backend direct \
    --compat "$mode" -o "$OUT/$mode.pdf"
  pdftotext -layout "$OUT/$mode.pdf" "$OUT/$mode.txt"
done
```

[도구 사용법](../tech/direct_pdf_preflight.md#direct-pdf와-한컴-print-전쪽-대조)의
명령으로 2024 인쇄본에 맞추어 devel을 다시 실행했다. 비교를 위해
위에서 직접 생성한 PDF도 양쪽 모두 `scripts/visual_sweep_pdf.py --dpi 96`으로
변환하고 `scripts/visual_sweep.py --silhouette-only --png-pair`로 전쪽을 집계했다.
Poppler는 `pdftoppm -r 96`의 RGB로 같은
`subpixel_tolerant_content_match_details` 함수를 호출했다.
한 쪽도 제외하지 않았다. 비교기는 각 열에서 고정했다.

| 독립 실행과 새 도구에서 일치한 파일 | SHA-256 |
| --- | --- |
| devel의 2024 Direct PDF | `4f7ab8e1cc4969ccc0aa0d96ee503fef5d999ac0b1513f7a944377dc015fc03a` |
| 추출 텍스트 | `69fc78c61eddc2e12c9d89fe843109a5b99645da95af0ae774885c495800f9f8` |
| PDFium 실루엣 TSV | `a1d2677b70363bb10cd21b92a74d566569d9509f9c3bacca4f88126e7854adbe` |

## 픽셀과 텍스트

[편람 전쪽](../report/task_m100_10461/pages.tsv)의 `pr`은 원 PR,
`devel`은 통합 뒤의 기준판이다. 점수는 인쇄본에 대한 2px raw 백분율이다.
Poppler는 소수 다섯째 자리, PDFium은 기존 TSV의 소수 둘째 자리를 보존했다.
상승과 하락은 두 자리 표시값으로 집계한다. `same_rgb`는 두 버전의 Poppler
RGB 해시가 같으면 1이다. `same_text`는 추출문을 폼 피드에서 잘라
쪽별 바이트가 같으면 1이다.

2024에서 Poppler RGB와 PDFium PNG는 각 도구 안에서 원 PR과 devel의
383쪽 모두 일치했다. PDFium에서 두 버전 모두 미대응 0인 쪽은 289쪽이다.
최저인 228쪽은 표가 있는 본문으로, 두 버전 모두 97.11%였다.
2022에서는 두 도구 모두 286쪽의 출력 픽셀이 달라졌다.

각 버전 안에서 2022와 2024의 추출 텍스트는 같다. 원 PR에서 devel로 넘어오면
64쪽의 추출문이 달라진다. 쪽마다 공백을 제거하면 이전 글자가 모두 같은 순서로
남고 총 1,475자가 더 추출된다. 두 버전 사이에는 #10362의 합성 굵기 글자층
보정(`4befc1d01b8`)도 있다. 검토 당시의 통합판과 이후 devel을 구분해야 한다.

## 작은 용지 교차 확인

공개 입력 `samples/issue8480/prism-1351000-202000035.hwp`의 용지는
56693×76535 HU다. 대응하는 `pdf/issue8480/prism-1351000-202000035-2024.pdf`는
566×765pt로 출력됐다. #8480 커밋에 적힌 595×841pt 인쇄본은 이 공개 쌍으로
재현할 수 없어 그 결과를 인용으로만 구분했다.

[123쪽 PDFium 결과](../report/task_m100_10461/small.tsv)에서 2024 모드
20·27·120쪽은 각각 97.58%, 99.76%, 98.86%로 두 버전이 같다.
다음은 이 문서의 별도 검토 사항이다.

- 17쪽은 두 버전의 2024 PNG가 같고 87.61%다. 2,824개 미대응 중 2,815개가
  본문에 있다. 인쇄본은 Haansoft Batang, 이 환경의 Direct PDF는 HCRBatang과
  NotoSansKR-Regular를 쓴다. 글꼴만으로 차이가 설명되는지는 확인되지 않았다.
- 2024 모드에서 14쪽 상승, 3쪽 하락, 106쪽 유지다. 87·88·97쪽은
  99.94→90.45%, 99.97→97.64%, 99.94→97.62%다. 87쪽에서
  ‘하여 작동되는’의 ‘하여’가 앞줄로 이동했다. 나머지 두 쪽도 줄 끝이 달라졌다.
  2022 모드에서는 56쪽이 상승하고 67쪽이 유지됐다.
- 원 PR의 17·64·82·83·84·86·103쪽과 devel의 17쪽이 90% 미만이다.
  두 세대 모두 보조 대조는 재검토 상태로 종료했다. 인쇄 그림의 매체 선택과
  글꼴·줄 배치 차이를 분리해 조사해야 한다.
