# 원 PR #10579 TSV 줄 끝 정규화

통합 순서대로 원 PR의 세 TSV를 적용한 뒤 `git diff --check`는 CRLF 줄 끝을 trailing whitespace로 보고했다. 세 TSV에 대해 줄 끝만 LF로 바꾸고 각 줄의 원문 바이트(줄 끝 제외)가 전후 동일함을 검사했다. 판정 수치와 행, 비교 기준, 원 PR의 증적 자료는 원본 그대로 유지한다.
