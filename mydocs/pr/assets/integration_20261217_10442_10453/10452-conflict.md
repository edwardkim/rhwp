# #10452 통합 충돌 해결 근거

원 PR의 기준은 #10446의 `f8abb69172d2cbee99b843f5800c2121225c9b4f`이고, 적용 대상은 #10442~#10451의 검토 통합판 `04078194f54bf459e4d23783a18892256f86d274`입니다.
`src/renderer/layout.rs`에서 #10451의 `picture_vertical_caption_hu`와 #10452의 `stored_own_band_first_line_origin_hu`가 기존 `stored_pushed_anchor_line_offset_hu` 바로 뒤에 각각 삽입되면서 병합 충돌이 발생했습니다. 두 함수는 캡션 높이 계산과 캡션 없는 자리차지 개체의 첫 줄 저장 원점 복원이라는 독립 책임을 수행합니다. 각각 함수 본문과 닫는 중괄호를 보존하고 연속 배치했습니다. 다른 자동 병합 파일의 양쪽 변경은 유지했습니다.
