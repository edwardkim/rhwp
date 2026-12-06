# PR #9612 검토 · 글자처럼 취급한 표와 첫 줄 문단 앞 간격

**승인**

[원 PR #9612](https://github.com/edwardkim/rhwp/pull/9612)의 head는
`a85bd0b2f5b1dbcf53adf3942646149d6bf9bdec`다.
`devel` `623fdeafe9986864a235f12deed7b4c52d908314` 위에 첫 번째로
6개 커밋을 충돌 없이 적용했다. [체리픽 대응표](../assets/issue_9574/maintainer/source-commits.tsv)

문단 첫 줄의 인라인 표 뒤에 본문 줄이 이어질 때 조판에 예약하는 앞 간격이
그리기에서 사용하는 원점과 일치하는지 확인했다. 독립 한/글 2020 Print와
같이 로고와 해당 본문을 다음 쪽으로 넘기며, 마지막 문단과 내용 순서를 보존했다.
같은 입력과 PDF에서 최신 devel은 3쪽, 원 PR과 통합 후보는 4쪽이었다.

96 DPI, 경계 보정 전 2px 실루엣의 두 자리 표시값을 비교했다. 원 PR 제출 수치보다 낮았던
쪽은 원 head와 후보에서 동일한 글꼴 및 렌더 조건으로 재출력했다. 아래 표는 그 비교 근거다.

[전쪽 비교와 대표 이미지](../assets/issue_9574/maintainer/README.md)

## Merge 후 contributor PR comment 계획

기여에 감사드리고 통합 PR과 병합 SHA를 확인해 안내한다. 글자처럼 취급한 표 뒤의 본문과 로고가 다음 쪽으로 넘어가는 결과를 설명한다. 최종 후보의 보도자료 2·3쪽 review 및 overlay를 연결한다. 병합 SHA로 고정한 raw 이미지 응답의 해시를 확인한 뒤 게시하고 원 PR을 닫는다.

[통합 PR #9682](https://github.com/edwardkim/rhwp/pull/9682) · [통합 검토 및 CI](pr_9682_review.md)
