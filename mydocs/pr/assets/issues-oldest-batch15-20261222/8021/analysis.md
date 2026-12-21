# #8021 색인 표시 삽입·조회·삭제 API

최신 `devel` `2edbfad2c835dbf6c030ebbe1e11f17b02ae1e60`의 Native 소스와 생성 WASM 선언을 확인했다. 모델 `IndexMark`와 HWP/HWPX 양쪽 읽기·저장은 이미 구현돼 있지만 삽입·조회·삭제 API는 없다. 제안한 `insertIndexMark`, `insertIndexMarkByPath`, `getIndexMarks`, `removeIndexMark`와 경로 기반 삭제를 제공한다.

기존 점 책갈피(`bokm`)와 동일한 8유닛 제어 슬롯 삽입·삭제, 원시 스트림 무효화, 경로별 활성 필드 인덱스 조정을 재사용한다. 색인 표시(`idxm`)의 첫째·둘째 키는 CTRL_HEADER에 직렬화되고 CTRL_DATA를 추가하지 않는다. 조회는 본문 및 중첩 문단의 논리 오프셋을 반환하며 page는 0 기반 실제 캐럿 쪽이다. 반복되는 머리말·바탕쪽 등 유일한 쪽을 결정할 수 없는 주소의 page는 null이다. 같은 위치에 여러 표식이 있는 경우 삭제는 문서 순서의 첫 표시를 대상으로 한다. HWP/HWPX 저장·재열기와 기존 책갈피 보존을 확인한다.

전체 회귀의 #2724 저장 무효화 분류 검사에서 신규 색인 공개 함수 4개의 위임 분류가 누락됐다. 경로 없는 공개 함수는 경로 공통 함수로 위임하고, 두 경로 공통 함수는 `bookmark_edited`에서 대상 구역 raw_stream을 비우고 재조판한다. 위임 대상에 실제 무효화가 도달하는 기존 분류 검사로 등록했다.
