# #7992 HTML 붙여넣기에서 기본 표 테두리 선택

기준 `2edbfad2c835dbf6c030ebbe1e11f17b02ae1e60` WASM에서 제보의 2×2 HTML을 붙여넣고 HWPX를 저장했다. 테두리 미지정 표는 NONE, `border="1"`은 기존 실선으로 저장되며 명시적인 `border:none`은 NONE으로 저장된다. 제보의 선택 기능은 현재 제공하지 않는다.

환경 설정의 파일 탭에 기본값이 꺼진 옵션을 추가한다. 외부 HTML 경로에서만 작동하며, 표와 자체 행·셀에 테두리 지정이 없는 경우 0.12mm 실선을 공급한다. 명시적으로 선을 숨긴 표와 기존 테두리 지정, 내부 문서 모델 붙여넣기를 보존한다. CSS 스타일시트에 테두리 지정이 있을 때는 원본의 의도가 불명확하므로 변경을 생략한다. 저장된 환경 설정의 기존 버전은 기본값 꺼짐으로 읽는다.

후보 Studio TypeScript 검사 종료 코드 0. 브라우저 실제 ClipboardEvent 경로에서 미지정 표의 옵션 꺼짐(NONE), 켜짐(모든 셀 SOLID 0.12mm), `border="0"`, 셀 `border:none`, `border="1"`의 다섯 조건 및 기존 내부/외부 클립보드 우선순위 회귀를 통과했다. 재현 명령은 `cd rhwp-studio && node e2e/run-with-vite.mjs -- node e2e/task-871-clipboard-priority.test.mjs --mode=headless`이다.
