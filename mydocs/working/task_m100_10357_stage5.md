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
기록한다. 이 검사는 모양의 방향을 판정한다. 한컴 출력과의 픽셀 일치나
실제 서체를 판정할 때는 별도의 인쇄 기준이 필요하다.
