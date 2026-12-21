# #10077 한컴 수식의 다섯 가지 간격·전진 차이

작성자 측 2022 자료와 같은 스크립트 및 글꼴을 가진 합성 HWPX를 만들고 MCP 한컴 2020으로 인쇄했다. 독립 PDF 글리프 원점에서 `sin x`/백틱은 다음 x 원점이 +1.4392pt, `OVERLINE`/`BAR`는 장식과 모든 글리프 상대 좌표가 동일하다. CDOTS는 HYhwpEQ, LDOTS는 Haansoft Batang으로 인쇄되며 LDOTS 기준선은 변수보다 3.8358pt 아래이다. CAP/CUP은 HYhwpEQ의 같은 전진을 소비한다. HancomEQN `a b`/백틱은 다음 b 원점이 +1.4392pt, 10pt LEFT/RIGHT 수직선은 한컴 저장본의 1650HU 상자 소속이다.

설치 원본 HYHWPEQ.TTF UPM 1024에서 U+22EF·U+2229·U+222A의 전진 1024를, HBATANG.TTF UPM 1024에서 U+2026 전진 850을 확인했다. 문서 함수 뒤 공백, BAR와 동등한 OVERLINE, 점열의 명시적 글꼴 및 기하, HancomEQN의 Thin, 1000HU의 구분자 슬롯을 보정한다.


## 최종 직접 검증

제품 코드 `0002ca6849018a194b892136a215c3c28455ee46`, 기준 `f6b98eddf30265ef308cd05471065ca655442e9b`. 실제 데스크톱 한컴 Print PDF를 96 DPI raw 2px 실루엣으로 비교했다. 전쪽 비교 결과의 소수 두 자리 표시값 기준으로 98% 미달이 없다.

| 문서 | 출력 | 기준 최저 | 후보 최저 | 증적 |
| --- | --- | --- | --- | --- |
| 10077-equations | native | 92.55% | 100.00% | [TSV](final/native/10077-equations/silhouette.tsv) · [review](final/native/10077-equations/review-001.png) · [overlay](final/native/10077-equations/overlay-001.png) |
| 10077-equations | wasm | 92.91% | 100.00% | [TSV](final/wasm/10077-equations/silhouette.tsv) · [review](final/wasm/10077-equations/review-001.png) · [overlay](final/wasm/10077-equations/overlay-001.png) |

Studio 실제 로컬 글꼴 감지 시 HancomEQN이 없는 환경에서 CanvasKit 요청 4건이 Canvas2D로 전환됐고 해당 화면이 각각 Canvas2D와 일치했다. 검증 브라우저에 원본 HancomEQN을 한 개 추가 공급하자 screen/print의 Canvas2D·CanvasKit compat/default 6건이 실제 요청 백엔드로 출력되고 4개 백엔드 대조가 모두 통과했다. [브라우저 검증 기록](../intake/browser-consumer-validation.json) · [CanvasKit print](browser/canvaskit-default-print-software.png) · [Canvas2D print](browser/canvas2d-print.png).
