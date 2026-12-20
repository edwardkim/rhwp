# #9870 재현 및 원인

최신 devel `69604b1408`에서 원 신고의 `repeat_and_fill_paragraph_block` 요청은 HWPX 재열기 뒤 `unvalidated field parameters`로 거부됐다. HWP와 HWPX 저장의 Command 표현 차이를 이미 인정하는 직렬화 계약과 하이퍼링크의 엄격한 단일 Command 검사에 근거해 누름틀도 같은 검사를 사용한다. 이름·값·XML의 일치 검사를 보존한다. 회귀는 편집 전, HWP 및 HWPX 재열기 뒤 미리보기와 실제 실행값, 두 복사본의 문장을 비교한다.

첫 수정판의 Native Skia 최소 글꼴 집중 재검증에서 해당 회귀는 통과했다. 전체 42건 중 41건 통과였으며, 별도 #9858의 적분 AST 기대형 오류 1건은 후속 검증 대상이다. 전체 회귀 및 시각 보호 검증은 최종 통합판에서 수행한다.
