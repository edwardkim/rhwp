# #10356 4단계 · 리소스 복원

`LayerResourceStore`의 이미지 복원에서 Uint8Array.fromBase64를 지원하면 바로
디코드한다. 기존 브라우저에서는 atob와 단순 반복문으로 옮긴다. 바이트 배열은
값과 길이를 검사하면서 복사한다. Buffer의 slice와 외부 뷰가 원본을 공유하지 않게
하고, 이미 보관한 내용 키는 새로 복사해 보관하지 않는다. 두 표의 검사가 모두 끝난
뒤에만 변경한 키와 LRU 순서를 반영한다. 이미지·SVG의 기존 크기와 총량 제한은
유지한다. 같은 응답 안에서 뒤늦게 등장한 키는 사전에 제공한 힌트가 아니다.

```sh
cd rhwp-studio
node --test tests/issue-10356-layer-resources.test.ts tests/canvaskit-layer-transport.test.ts
```

Node 24에서 11건 통과했다. 같은 8,191바이트를 base64, number 배열, Uint8Array로
제공하는 회귀에서 바이트별 변환 콜백은 16,382회에서 0회로, 결과와 보관본을 위한
이미지 버퍼는 6개에서 4개로 줄었다. 지원 브라우저의 디코더 분기는 대역으로
검사했다. 잘못된 바이트, 누락된 키, 힌트의 누적 크기, 캐시 투입 후 원본 변형도
검사했다.
