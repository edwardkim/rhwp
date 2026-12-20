# Issue #9833 정식 회귀 fixture

- `agri_vocational_education_report.hwp`
  - 원본: `prism_downloads/농림축산식품부/1543000-201500047_D0150004-1-001_★농업직업교육체계개편방안연구_최.hwp`
  - 형식: HWP5, 609쪽(한/글 2020 Print 기준)
  - 기준 PDF: `pdf/issue9833/agri_vocational_education_report-2020.pdf`
  - 용도: 종이 기준 표 띠 아래 빈 host 줄, 칸 안 여러 줄 host 의 중첩 표, 칸을 채우는 그림 묶음, 전체 쪽수.
- `employment_status_0254.hwp` — PR #9900 이 넣은 fixture(같은 원본 바이트를 공유)
  - 원본: `korea_downloads/고용노동부/156400357_7.9 고용형태현황공시결과(첨부 일자리정책평가과).hwp`
  - 형식: HWP5, 32쪽(한/글 2020 Print 기준)
  - 기준 PDF: `pdf/issue9833/employment_status_0254-2020.pdf`
  - 이 PR 의 용도: 쪽 맨 위 TAC 표의 저장 위 간격, 칸 안 쪽 기준 그림, 음수 줄간격 TAC 표 줄 상자 보존 검사.

두 원본 모두 공개 공공 문서이며 내용을 수정하지 않았다. 시험은 이 저장소의 fixture 만 읽고
비밀·사용자별 경로·환경변수에 의존하지 않는다.
