# #10078 HWP5 레코드 보존과 기술문서 정오

원 이슈의 1-(1) UTF-16 CFB 정렬은 #10236에서 해결되었다. 나머지는 최신 devel에서 다음 근거로 확인했다.

- 실제 `samples/issue6034/2912735_court_report_form.hwp`의 `tcmt` CTRL_HEADER level 3, LIST_HEADER level 4 / 데이터 `0100000000000000`, PARA_HEADER level 4이다. 기존 rhwp 재저장본 `samples/issue8302/followup8438/followup-8333-court-roundtrip.hwp`는 동일 컨트롤의 LIST_HEADER 6바이트·PARA_HEADER level 5를 생성했다. 현대 한컴의 8바이트 헤더와 동일 레벨로 재구성한다. 옛 저장본의 파서 호환은 유지된다.
- `samples/issue5169_viewtext_changetracking.hwp`의 ID_MAPPINGS offset 64..72는 `e500000004000000` (229, 4)이다. 기존 파서와 DIRTY 재생성에서 두 개수가 0이 되므로 모델과 원본 봉인에 포함한다. 과거 64/68바이트 레코드의 없는 값은 0이다.
- 현대 HWP의 유효한 취소선 저장 비트 1을 강제로 2로 바꾸지 않는다. #8423에서 독립 Print로 확인된 5.0.2.4 버전의 비트 1 예외, 기존 새 취소선 생성의 비트 2는 유지한다.
- 공식 `pdf/한글문서파일형식_5.0_revision1.3-hancom-official.pdf` 표 65는 6바이트 LIST_HEADER, 표 69는 instance ID 뒤 쪽나눔 방지 필드를 명시한다. 현대 한컴 저장본의 확장된 문단 수 슬롯과 기존 내부 분할 필드의 관계를 기술한다. EQ_EDIT은 실제 writer와 같은 CTRL_HEADER의 자식으로 기술한다.

집중 회귀 3건 모두 통과했다. 원본 변경 추적 DocInfo를 반복 재생성해도 229/4를 보존하며, 숨은 설명 헤더와 문단의 레벨을 두 번 왕복해 보존했고 현대 취소선 1의 재인코딩도 확인했다.
