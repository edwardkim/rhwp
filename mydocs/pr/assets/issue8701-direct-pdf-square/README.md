# Direct PDF 사각형 그라디언트 대조

`hwp3-sample11-hwpx.hwpx`의 물리 140쪽에는 사각형 9개와 타원 3개의 사각형
그라디언트가 있다. Direct PDF 사전 검사는 이 쪽을 통과했고 Native CLI가 동일한 쪽을
한 쪽짜리 PDF로 내보냈다. 독립 비교 입력은 한컴 오피스 2018에서 저장한 HWPX를
한컴 2020 Print로 출력한 151쪽 PDF다. [원본 HWPX](../../../../samples/hwp3-sample11-hwpx.hwpx) ·
[인쇄 영수증](print-reference.json)

```sh
rhwp export-pdf samples/hwp3-sample11-hwpx.hwpx --page 139 --backend direct --profile print --preflight --json
rhwp export-pdf samples/hwp3-sample11-hwpx.hwpx --page 139 --backend direct --profile print -o output/square-page140.pdf
```

두 PDF를 PDFium 5.13.0으로 96 DPI에서 래스터화했다. 비교 PNG의 왼쪽은 Direct PDF,
오른쪽은 한컴 Print다. 색상 경계 보정 전 2px 실루엣은 두 도형 영역에서 각각 100.00%이며,
전체 쪽은 96.67%다. Trace에서 두 영역은 양쪽 PDF 모두 벡터 경로로 그려진다.
저해상도에서 보이는 띠 경계 차이는 한컴 Print의 개별 링 경로와 Direct PDF의 겹친
경로가 안티앨리어싱되는 방식에서 발생한다. [모니터](direct-print-screens.png) ·
[원통형 디스크](direct-print-disk.png) · [전체 쪽 TSV](silhouette.tsv)
