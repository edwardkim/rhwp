# PR #9710 검토 — 변경 원본의 독립 Print 준비 분류

**승인.** 검토 대상은 `devel ea16e1ee` 기준 코드 head `d4dedc7dc43ac9179d30157a0832409ea6d88a27`입니다. 두 고정 커밋의 원본 감지 결과를 새 커밋의 색인과 조합합니다. 파일 경로와 원본·PDF SHA-256, 독립 Print 조건이 모두 맞는 쌍은 재사용으로 판정합니다. 새 원본, 누락 PDF, 복수 기준, 동일 경로의 바이트 변경과 체크아웃 중 변경을 별도로 시험했습니다.

- 공개 oracle 테스트 61건을 통과했습니다. `2f4f60fb`부터 `ea16e1ee`까지의 실제 475경로를 두 번 분류해 JSON 바이트 일치를 확인했습니다. 색인에서 현재 원본의 영수증을 찾지 못한 444경로, 기존 기록을 추가 확인해야 하는 31경로입니다.
- [코드 head의 CI](https://github.com/edwardkim/rhwp/actions/runs/46670471657) 및 [Print 색인 검사](https://github.com/edwardkim/rhwp/actions/runs/46670471498)가 통과했습니다. 최종 문서 head의 필수 검사도 통과한 뒤 병합합니다.
