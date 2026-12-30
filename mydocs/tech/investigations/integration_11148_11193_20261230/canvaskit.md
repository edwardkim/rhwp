# CanvasKit 요청이 Canvas2D로 바뀐 원인

## 재현

기준판 `b0540a9e58e4`에서 Chrome 로컬 글꼴 접근을 허용하고 Studio에서 다시 감지했다.
102개 입력을 기본 모드와 호환 모드로 한 번씩 열었다. 204회 중 18회가
`canvaskitResourcePreparationFailed`였다. 같은 문서가 두 모드에서 전환된 9쌍이다.
한 쪽을 캡처해도 자원 준비는 문서 전체를 검사하므로 요청 쪽과 실패 쪽을 구분한다.

| 원 PR | 입력 | 원인 |
|---|---|---|
| #11164 | graduate-employment-press-release | 9쪽의 WMF 차트 3개에 각각 RGBA PNG 2개가 있다. |
| #11176 | listed-reits-press-release | 4쪽 요청 시 1쪽의 빈 문자열 1개가 `#신문견명`을 요구했다. |
| #11180 | title-table-under-raised-float | 1쪽의 빈 문자열 2개가 `#신문견고`를 요구했다. |
| #11180 | object-band-before-spacing, ole-in-group, overlay-on-blank-line | 각각 HY궁서B, New Gulim, 휴먼둥근헤드라인으로 그릴 문자가 있다. |
| #11181, #11193 | gstp-concession-effect-report, legacy-hy-commands, legacy-hy-slots | 구형 수식에 숫자 외 연산자와 기호가 있다. |

## 보정 범위

- 이전 변경 `29f7ee0197`은 WMF의 8×8 RGB 무늬만 허용했다. 새 사례는 35×98에서
  370×117까지의 RGBA 비트맵을 품은 차트다. Rust와 Studio 양쪽에서 WMF 변환기의 내부
  클립 참조, 속성 형식, PNG 서명과 IHDR, 선언 크기, 단일 IDAT 및 IEND를 확인한다.
  한 SVG에 최대 8개, 축마다 512픽셀, 개별 Base64 길이 524,288자 이하다.
  외부 URL, 재귀 SVG, 추가 속성, 크기 불일치, 추가 청크는 허용하지 않는다.
- Studio는 겹침 글자를 처리한 뒤 표시 문자열이 비어 있으면 글꼴을 조회하기 전에 반환한다.
  Rust의 준비 목록도 이 조건을 따른다. 공백과 대체 표시 문자열, 실제 본문에서 쓰는 같은
  패밀리는 계속 검사한다. 신문체 두 파일에 대한 별칭을 추가하거나 이름의 #을 지우지 않는다.
- `193339e693`이 허용한 구형 수식 숫자와 달리 전용 기호를 임의의 같은 코드값으로 그리면
  모양을 보장할 수 없다. 구형 수식 원본이나 실제 글자가 있는 본문 서체를 공급하지 못하면
  기존 대체 경로를 보존한다. 이 경우 CanvasKit 직접 재생 성공으로 집계하지 않는다.
