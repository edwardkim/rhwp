# #10357 5단계 · 수식 입력과 판정 방법

`tests/fixtures/issue10357/`의 4개 문서는 부모 커밋 b80736852fc의
web 패키지에서 빈 문서를 만들고 다음과 같이 각각 한 명령을 넣어 내보냈다.
본문 글꼴 모양과 독립적으로 장식 위치를 읽기 위해 96pt를 사용했다.

```js
const doc = HwpDocument.createEmpty()
doc.createBlankDocument()
const result = JSON.parse(doc.insertEquation(0, 0, 0, script, 9600, 0))
if (!result.ok) throw new Error(script)
const bytes = doc.exportHwpx()
doc.free()
```

| 파일 | script | 기존 Canvas 장식 잉크의 세로 중심 (왼쪽, 가운데, 오른쪽, px) |
| --- | --- | --- |
| check.hwpx | check x | 1.60, 1.60, 1.60 |
| acute.hwpx | acute x | 1.60, 1.60, 1.60 |
| grave.hwpx | grave x | 1.60, 1.60, 1.60 |
| arch.hwpx | arch {AB} | 1.60, 1.60, 1.60 |

WASM SHA-256 `80577e8b73aa573145c500f2de6ac2b97e00daaaf135d89735e367f6b8e238c6`.
Chromium에서 내보낸 문서를 다시 열고 1배로 그린 결과다. 첫 24행에서
잉크가 있는 열을 3등분한다. 기존 빌드는 Check에서 새 방향 검사에 실패했다.
Check·Acute·Grave는 본체도 같아서 기존 쪽 PNG가 바이트 단위로 일치했다.

```sh
VISUAL_SWEEP_CHROME="$chromium" node scripts/check-canvas-accents.mjs pkg output/accents
```

Studio의 잠금 파일에 맞춘 puppeteer-core가 필요하다. 각 입력의 PNG를
기록한다. 이 검사는 모양의 방향을 판정한다.

## 한컴 Print 비교

같은 HWPX를 한컴 2020(11.0.0.9172)의 인쇄 기능으로 출력했다.
한컴 PDF 드라이버 1.3.0.550을 사용했다. 입력 옆에 `*-hwpx-2020.pdf`를,
[`receipts`](../report/task_m100_10357/receipts/)에 원본과 출력의 해시를 두었다.
한컴 수식 글꼴을 설치하지 않은 Linux에서 96dpi, 2px 내용 실루엣의
색상 경계 보정 전 값을 읽었다. 각 파일은 1쪽이다.

| 명령 | 기준판 6562ddba4ab7 Native | 기준판 fresh WASM |
| --- | ---: | ---: |
| check x | 49.76% | 51.34% |
| acute x | 53.55% | 54.56% |
| grave x | 55.13% | 56.16% |
| arch {AB} | 82.71% | 82.74% |

보정한 Native 개발 빌드의 앞 세 입력은 100.00%, 마지막 입력은 99.98%였다.
호의 끝이 인쇄본보다 각지고 본체의 세부 획이 조금 다르다. Direct PDF의
`pdftotext` 결과는 기준판과 같았다. 제출 SHA의 양쪽 전쪽 결과와 PNG는
PR에 따로 기록한다.

보정 커밋 `e4980b42eef3`에서 새로 빌드한 dev WASM도 같은 네 입력에서
100.00%, 100.00%, 100.00%, 99.98%였다. 새 방향 검사에서는 Check의 왼쪽·
가운데·오른쪽 잉크 중심이 각각 4.35, 9.89, 4.04px이다. 큰 개발 빌드를
DevTools의 응답 메시지에 넣었을 때 Chromium 연결이 닫혀, 검사 스크립트가
루프백 임시 포트로 세 정적 리소스만 전송하게 했다. 같은 WASM으로 검증했다.
일반 SVG와 인쇄 SVG의 원 수식 문자 선택은 기존 방식을 유지한다.
