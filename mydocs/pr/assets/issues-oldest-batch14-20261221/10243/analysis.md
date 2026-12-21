# #10243 화면 SVG 수식의 원 face 부재 대체

## 재현

[공개 원본](../../../../../samples/issue7593/repro-equation-issue7593.hwpx), [한컴 2020 Print](../../../../../pdf/issue7593/repro-equation-issue7593-hwpx-2020.pdf).

최신 devel `2e6d839302f6eb1502a0c7c8dacbc25c6276256e`에서 기본 화면 SVG를 내보내면 `HyhwpEQ`의 U+E037 및 U+E036이 그대로 남는다. 같은 입력의 Print SVG는 두 숫자를 의미 문자로 표시했다. 앞서 #9455/#10139가 Canvas2D에 적용한 원 face coverage 기반 대체를 SVG의 Print 조건에서만 사용하고 있었다.

## 수정

화면·레이어·진단 SVG가 모두 같은 수식 배치 상자와 `render_equation_svg_with_fallback`의 실제 원 face coverage를 소비하도록 한다. 등록되거나 문서에 내장된 원 face를 유지한다. Native SVG에서 명시적으로 폰트 데이터를 임베딩할 때는 같은 실제 원 face의 이름과 cmap를 먼저 확인한다. CSS `local()` 참조만 있는 경우에는 배포 환경에서 원 face가 있다고 가정하지 않는다. 기존 Print 경로의 선택 조건을 유지한다.

회귀는 실제 공개 원본에서 숫자 4·3이 화면·레이어·진단/인쇄 SVG의 의미 문자로 남는지 검사한다. 기존 공개 coverage fixture는 원 face 공급의 분기만 검사하며 실제 한컴 윤곽은 독립 Print 대조에서 확인한다. 최종 실측은 후속 빌드에 기록한다.
