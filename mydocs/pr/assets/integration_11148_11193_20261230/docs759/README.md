# #11181 문서 #759의 두 가지 글꼴 공급 대조

[원본 HWP](../../../../../samples/docs759/gstp-concession-effect-report.hwp)와 [한글 2020 인쇄본](../../../../../pdf/docs759/gstp-concession-effect-report-2020.pdf),
[기여자가 제출한 글꼴 설정](../../issue_759_font_space/font-environment.json)을 고정했다.
쪽 번호는 파일의 물리적 순서다. 35쪽의 지면 번호는 28이다.
기준 `b0540a9e58`, 원 PR `045019807a`, 통합 `bfdf013f1f`의 fresh WASM Canvas를 96dpi, compat 2022에서 측정했다.
[두 환경의 전쪽 점수와 이미지 해시](comparisons.tsv)는 81쪽씩 모두 포함한다.

| 공급 목록 | 기준 35쪽 | 원 PR 35쪽 | 통합 35쪽 | 원 PR 대비 81쪽 |
|---|---:|---:|---:|---|
| [TTF·TTC와 OTF 함께 공급](controlled.json) | 97.13% | [99.56%](controlled/source11181/review_035.png) | [99.54%](controlled/grid/review_035.png) | 80쪽 동일, 35쪽 0.02%p 하락 |
| [TTF·TTC 공급](759-office.json) | 97.16% | [99.54%](759-office/source11181/review_035.png) | [99.57%](759-office/grid/review_035.png) | 80쪽 동일, 35쪽 0.03%p 상승 |

제출 TSV의 35쪽 값은 99.68%다. 원 PR을 다시 빌드해도 같은 값은 나오지 않았다.
원 PR의 비교 이미지에서 독립 PDF 부분은 이 환경의 PDF 래스터와 픽셀 단위로 일치했다.
현재 검증에 사용한 두 환경 모두 원 PR에서 지정한 Gulim, Batang, HYHeadLine-Medium,
휴먼명조와 한양신명조 영문 슬롯의 굴림 대체를 유지한다. 한꺼번에 등록한 환경에서는
HY Sinmyeongjo, HCI Poppy, Myeongjo, Sinmyeong Gyeonmyeongjo도 준비됐다.
검증용 목록을 정하지 않고 이 Mac의 전체 폰트를 공급하면 WASM 윤곽 글꼴 용량을 넘는다.
이 문서의 본 비교는 [글꼴 선택 순서](../../../../manual/verification/visual_sweep_guide.md#시각-검증의-글꼴-선택-순서)에 따라
선언한 TrueType 계열을 공급한 29개 파일로 전쪽을 측정했다. 두 환경 모두 같은 조건 안에서만 원 PR과 후보를 비교했다.

## 혼합 공급에서 점수와 위치가 다르게 움직인 이유

[원 PR](controlled/source11181/overlay_035.png)과 [통합](controlled/grid/overlay_035.png)의
위쪽 수식 윤곽은 동일했다. 표 다음 실제 공백 줄을 따로 배치하면서 그 아래 본문 시작 좌표가
587.9px에서 586.4px로 이동했다. 첫 줄의 잉크가 차지하는 세로 범위는 589~602px에서
한컴 인쇄와 같은 587~601px가 됐다. 본문 11줄 중 9줄의 위아래 경계가 인쇄본과 같았고 나머지 두 줄의 차이는 1px 이내였다.
채널 최솟값 160 미만인 픽셀이 셋 이상인 가로줄을 잉크 경계 확인에만 사용했다.

2px 이웃 밖의 불일치가 220개에서 195개로 감소했지만 본문 겹침이 늘면서 양쪽 내용 픽셀의
합집합도 50,029개에서 42,151개로 줄었다. 그 결과 `100 × (1 − 불일치 / 합집합)`은
99.56%에서 99.54%로 떨어졌다. 위치 허용을 적용하지 않은 두 실루엣의 차이는 30,591개에서
14,864개로 감소했다. 채점식과 좌표를 이 문서에 맞춰 조정하지 않았다.
[TrueType 공급 원 PR](759-office/source11181/overlay_035.png)과 [통합](759-office/grid/overlay_035.png)에서도
표 아래 문단의 위치를 대조했다.
