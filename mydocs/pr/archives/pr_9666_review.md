# PR #9666 검토 · 같은 줄의 인라인 표와 회전 중첩 묶음 원점

**메인터너 보정 후 수용 가능**

[원 PR #9666](https://github.com/edwardkim/rhwp/pull/9666)의 head는
`52fd8d9b0cd7195c5b69cdbdfd9da624bdcd8041`다. #9625 뒤 기여자의
조판·렌더러 커밋 두 개를 충돌 없이 적용했다. [체리픽 대응표](../assets/issue_9574/maintainer/source-commits.tsv)

글 뒤로 장식 표 두 개가 있어도 같은 저장 줄의 인라인 표 두 개가 나란히 놓여야 한다.
문단 시작을 원점으로 삼아 장식 표를 배치할 때 다음 문단을 밀지 않는지 확인했다.
회전 성분이 있는 중첩 묶음의 자식은 최상위 묶음의 원점을 물려받고 묶음 안에 그린다.

원 기여에 사용한 감사 서식의 제공 페이지에는 공공누리 제4유형이 표시돼 있다.
발췌·문자 변경한 HWP, 변환 PDF·PNG를 포함한 두 커밋 대신 직접 만든 HWPX 재현본 두 건과
한/글 2020 Print, 관계 회귀 두 건을 `63fd2416d3`에 추가했다. 원 제출 자료와 변경 없는
원본 21쪽은 로컬 비교에 사용했다. [교육청 공개 원문](https://www.jbe.go.kr/board/view.jbe?boardId=BBS_0000086&dataSid=208144&menuCd=DOM_000000106002003000&paging=ok&searchOperation=AND&startPage=80) · [공공누리 제4유형](https://www.kogl.or.kr/info/licenseType4.do)

편집하지 않은 감사 서식은 같은 한/글 2024 Print와 두 출력 경로로 비교했다.
최신 devel은 22쪽, 통합 후보와 독립 Print는 21쪽이었다. 21쪽 raw 일치율은 Native
35.35%에서 98.21%, fresh WASM 35.53%에서 98.78%로 개선됐다. 같은 글꼴을 공급한
각 경로에서 1~20쪽의 표시값은 기준과 후보가 같았다.

[독립 재현본의 전쪽 TSV와 비교 이미지](../assets/issue_9628/maintainer/README.md)

## Merge 후 contributor PR comment 계획

기여에 감사드리고 통합 PR과 병합 SHA를 확인해 안내한다. 장식 표 옆 인라인 표와 회전 중첩 묶음의 두 변경을 각각 설명한다. 공공누리 제4유형 감사 서식에서 독립 재현본으로 교체한 근거와 두 HWPX의 각 1쪽 review 및 overlay를 연결한다. 병합 SHA로 고정한 raw 이미지 응답의 해시를 확인한 뒤 게시하고 원 PR을 닫는다.

[통합 PR #9682](https://github.com/edwardkim/rhwp/pull/9682) · [통합 검토 및 CI](pr_9682_review.md)
