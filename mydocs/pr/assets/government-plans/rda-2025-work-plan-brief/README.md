# 농촌진흥청 2025년 주요 업무 추진계획 보도자료

농촌진흥청 기획조정관실이 2025년 1월 22일에 공개한 문서다. 공공누리 제1유형(출처표시)에 따라 원본 HWPX를 그대로 수록했고, 비교용 PDF는 같은 파일을 한컴에서 인쇄했다. [농촌진흥청 게시물](https://www.rda.go.kr/board/board.do?dataNo=100000800684&mode=view&prgId=day_farmprmninfoEntry), [HWPX 내려받기](https://www.rda.go.kr/fileDownLoadDw.do?boardId=farmprmninfo&dataNo=100000800684&sortNo=0), [공공누리 제1유형](https://www.kogl.or.kr/info/licenseType1.do)

- [원본 HWPX](../../../../../samples/hwpx/government-plans/rda-2025-work-plan-brief.hwpx)는 병합 셀이 포함된 표 8개와 소제목·목록이 있는 6쪽 문서다. 저장 제품은 한컴 2022(`12.0.0.535`)다.
- [한컴 기준 PDF](../../../../../pdf/hwpx/government-plans/rda-2025-work-plan-brief-hwpx-2020.pdf)는 한컴 2020 `11.0.0.9172`의 Hancom PDF 1-up 인쇄본이다. 입력·출력 해시와 쪽수는 [Print 영수증](print-receipt.json)에 기록했다.
- `27201dc202fbed61656203ebe584a71ba8c250bf`에서 2022 호환 인쇄 프로필, 96 DPI로 6쪽을 대조했다. 보정 전 2px 내용 실루엣 일치율 최저값은 양쪽 모두 4쪽이며 Native 98.91%, WASM 98.90%였다. [Native 전쪽 TSV](native.tsv), [WASM 전쪽 TSV](wasm.tsv)
- [한컴 기준 쪽수 원장](../../../../../tests/fixtures/oracle_page_count_baseline.tsv)에 6쪽을 등록했다.

`scripts/visual_sweep.py`로 비교를 재현할 수 있다. WASM 비교에는 같은 소스에서 빌드한 패키지 경로를 `--wasm-pkg`로 추가한다.

```sh
python3 scripts/visual_sweep.py \
  --file-target rda-2025-brief samples/hwpx/government-plans/rda-2025-work-plan-brief.hwpx \
  pdf/hwpx/government-plans/rda-2025-work-plan-brief-hwpx-2020.pdf \
  --rhwp-bin "$RHWP_BIN" --compat 2022 --dpi 96 --silhouette-only \
  --out output/government-plans/rda-2025-work-plan-brief
```
