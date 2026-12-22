# #10243 화면 SVG 수식의 원 face 부재 대체

## 재현

[공개 원본](../../../../../samples/issue7593/repro-equation-issue7593.hwpx), [한컴 2020 Print](../../../../../pdf/issue7593/repro-equation-issue7593-hwpx-2020.pdf).

최신 devel `2e6d839302f6eb1502a0c7c8dacbc25c6276256e`에서 기본 화면 SVG를 내보내면 `HyhwpEQ`의 U+E037 및 U+E036이 그대로 남는다. 같은 입력의 Print SVG는 두 숫자를 의미 문자로 표시했다. 앞서 #9455/#10139가 Canvas2D에 적용한 원 face coverage 기반 대체를 SVG의 Print 조건에서만 사용하고 있었다.

## 수정

화면·레이어·진단 SVG가 모두 같은 수식 배치 상자와 `render_equation_svg_with_fallback`의 실제 원 face coverage를 소비하도록 한다. 등록되거나 문서에 내장된 원 face를 유지한다. Native SVG에서 명시적으로 폰트 데이터를 임베딩할 때는 같은 실제 원 face의 이름과 cmap를 먼저 확인한다. CSS `local()` 참조만 있는 경우에는 배포 환경에서 원 face가 있다고 가정하지 않는다. 기존 Print 경로의 선택 조건을 유지한다.

회귀는 실제 공개 원본에서 숫자 4·3이 화면·레이어·진단/인쇄 SVG의 의미 문자로 남는지 검사한다. 기존 공개 coverage fixture는 원 face 공급의 분기만 검사하며 실제 한컴 윤곽은 독립 Print 대조에서 확인한다. 최종 실측은 후속 빌드에 기록한다.

## 전체 회귀에서 확인된 기존 화면 기대값

최종 제품으로 최소 글꼴 환경의 전체 nextest를 실행했다. 기존 테스트 3건은 `Screen`이 원 face 공급 여부와 무관하게 원 코드만 내보내야 한다는 과거 가정으로 전체 SVG 문자열을 비교했다. 이 가정이 #10243에서 해결하는 결함이었다. 공개 fixture 공급 전후 각각의 화면 SVG에도 기존 Print 검사의 문자, 원 face 선택, 기울임, 원점·기준선·크기 및 화살표 조각의 잉크 범위 검사를 적용했다. 기존 Print 검사는 모두 그대로 수행한다.

`issue_7873_eq_font_style_leading_space`의 문서 수식 이탤릭 개수도 원 PUA와 기울임 변환뿐 아니라 의미 문자 및 SVG 글꼴 스타일을 인식하도록 수정했다. 모든 라벨의 독립 한컴 Print 기대 개수는 유지했다. `issue_7642_native_command_literal_relations`의 원 글리프 U+E04D는 #10148의 실제 한컴 인쇄 결과에 따라 기존 의미 세로선과 같은 문자로 비교한다. 두 테스트와 위 3개 테스트는 최소 글꼴 환경에서 각각 재실행하여 모두 통과했다. 제품 코드는 변경하지 않았다.

최종 Native 99.67%, fresh WASM 99.45%를 확인했다. [Native TSV](final/native/svg-fallback/silhouette.tsv) · [WASM TSV](final/wasm/svg-fallback/silhouette.tsv).
