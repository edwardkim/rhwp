# #9439 WMF 그림 전체 자르기 좌표의 HWP 저장

KAF 부록 `samples/issue9419/kaf_appendix_2020.hwpx`의 54쪽 인쇄를 원 제보와 같은 한컴 2020 Print로 대조했다. 39쪽과 52쪽의 WMF는 각각 18000×6660 및 28980×13200 HU의 전체 자연 창을 선택한다. `orgSz`와 표시 프레임은 41071×15203 및 45318×19896 HU이고 `curSz`는 0 센티널이다. HWP 저장에서 자연 창 좌표를 그대로 쓰면 한컴은 표시 프레임을 기준으로 해석하여 도식 하단을 자른다.

실제 MCP 인쇄 실험에서 imgDim 생략·0·프레임 지정만으로는 해결되지 않았다. 전체 crop을 표시 프레임 좌표로 바꾸면 두 그림의 독립 인쇄 bbox가 원본과 일치했다. 39쪽은 PDFium 픽셀까지 동일했다. HWPX 원본 전체 WMF 창의 경계가 증명되는 경우만 저장 투영에서 양 축을 변경하며 부분 자르기는 원래 경계를 유지한다. 기존 그림 extra·imgDim 처리는 유지한다. 회귀 검사는 54쪽, 해당 두 그림의 전체 crop 및 부분 crop 보존을 검사한다.

실험 로그 `output/pr-review/issues-oldest-batch10-20261220/logs/9439-pdfium-comparison.log`.

Mac 최소 글꼴 집중 검사 PASS (`current-focused-v2.log`).
