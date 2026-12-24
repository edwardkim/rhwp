# #10749 macOS 입력란의 Ctrl+F·P·O 보존

원 PR `72c67569399a88cb00975881bf40d7b07491677d`는 편집기 바깥에서 찾기·인쇄·열기를 Studio 명령으로 전달한다. PR 본문이 지적한 macOS 물리 Ctrl 조합을 검토했다. 실제 Mac의 Chromium에서 글자 크기 입력란과 찾기 입력란에 각각 Ctrl+F·P·O를 보냈을 때 6건 모두 `defaultPrevented=true`이고 Studio 찾기·인쇄·열기가 한 번 실행됐다. 이 위치의 Ctrl 조합은 macOS의 입력란 편집 동작에 쓰인다.

전역 capture·bubble 경로가 같은 `matchPageShortcut` 판정을 쓰게 했다. macOS에서 물리 Ctrl을 누른 일반 입력란은 원래 키 동작을 유지한다. 편집기 textarea의 한컴 호환 단축키, 기존 Ctrl+S 저장, macOS Command 조합, 다른 플랫폼의 Ctrl 조합은 각각 기존 계약을 적용한다.

`npm run e2e:page-shortcut`에서 보정 전 78건 통과·6건 실패, 보정 후 84건 통과·0건 실패를 확인했다. 기본 입력 위치·한글 및 조합 중 키·모달·반복·그리기 모드의 75건, macOS Ctrl 입력란 6건 및 Command 명령 3건을 포함한다. 인쇄·열기는 실제 브라우저의 키 전달과 기본 동작 차단을 확인하고 명령 호출을 기록했다.
