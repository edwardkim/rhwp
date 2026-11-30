# PR #9674 검토 · 행 블록 분할과 후속 표 조각

**메인터너 보정 후 수용 가능**

[원 PR #9674](https://github.com/edwardkim/rhwp/pull/9674)의 head는
`bde931db3f5aa6a6cb6176a6df6a0ecf7d97ae7e`다. #9666의 조판·묶음 커밋 뒤
13개 커밋을 충돌 없이 적용했다. [체리픽 대응표](../assets/issue_9574/maintainer/source-commits.tsv)

상주시 장기요양기관 지정 심사 기준 별표를 독립 한/글 2020 Print 8쪽과 비교했다.
걸침 칸과 중첩 표가 있는 행 블록의 공간을 쪽 경계에서 소비하고, 시작 및 종료 조각에
배치된 행·칸 내용과 행 순서를 확인했다. 문단 번호, 어울림 표 위·왼쪽 여백, 가운데 정렬 관계도
같은 8쪽에서 확인했다.

기존 회귀 입력 `myeonjeok_wrap_10page.hwp`는 기여자 변경으로 1쪽 끝 행이 독립 Print와
일치했지만 5·6쪽 반복 머리행 뒤의 이어받기 상자가 최신 devel부터 짧았다. 메인터너 보정
`5c85ebaae9`에서 표의 바깥 위 여백을 조판 예산과 배치에 같이 반영하고, 같은 행의 실제
저장 재시작에 이어지는 상자가 이미 수용한 물리 공간을 한 번만 차감하게 했다.
5쪽과 6쪽의 주소 칸은 서로 다른 저장 줄 재시작을 사용한다.

[상주시 원 PR 전쪽 비교](../assets/issue_9574/maintainer/README.md) ·
[반복 머리행 검증](../assets/issue_8715/maintainer-repeated-header/README.md)

## Merge 후 contributor PR comment 계획

기여에 감사드리고 통합 PR과 병합 SHA를 확인해 안내한다. 상주시 별표 1·5~8쪽의 표현, 조각 순서와 여백을 설명하고 같은 쪽의 review 및 overlay를 연결한다. 메인터너 보정이 필요했던 반복 머리행의 5·6쪽 결과와 독립 Print·전쪽 TSV도 함께 안내한다. 병합 SHA로 고정한 raw 이미지 응답의 해시를 확인한 뒤 게시하고 원 PR을 닫는다.

[통합 PR #9682](https://github.com/edwardkim/rhwp/pull/9682) · [통합 검토 및 CI](pr_9682_review.md)
