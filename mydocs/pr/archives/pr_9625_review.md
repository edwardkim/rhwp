# PR #9625 검토 · 빈 자리차지 표 앵커와 다음 인라인 표

**승인**

[원 PR #9625](https://github.com/edwardkim/rhwp/pull/9625)의 head는
`e1ca1a05cbc2f4eea57c1ed8d32f41233b28d80e`다.
#9612 뒤 4개 커밋을 충돌 없이 적용했다. [체리픽 대응표](../assets/issue_9574/maintainer/source-commits.tsv)

조판은 다음 빈 앵커도 자리차지 표일 때 문단 앞 간격을 표 위에 둔다.
다음 개체가 글자처럼 취급한 표이면 그리기와 같은 원점에서 앞 표를 잰다.
독립 한/글 2020 Print에서 일정표 마지막 행은 3쪽에, 다음 붙임 제목은 4쪽에 놓였다.
최신 devel은 5쪽이었고 원 PR과 통합 후보는 4쪽이 됐다. 정상 자리차지 앵커 스택의 간격도
집중 회귀로 확인했다.

[전쪽 비교와 대표 이미지](../assets/issue_9574/maintainer/README.md)

## Merge 후 contributor PR comment 계획

기여에 감사드리고 통합 PR과 병합 SHA를 확인해 안내한다. 3쪽의 일정표 마지막 행과 4쪽 붙임 제목을 들어 두 앵커의 배치를 설명한다. 같은 문서 3·4쪽의 review 및 overlay를 연결한다. 병합 SHA로 고정한 raw 이미지 응답의 해시를 확인한 뒤 게시하고 원 PR을 닫는다.

[통합 PR #9682](https://github.com/edwardkim/rhwp/pull/9682) · [통합 검토 및 CI](pr_9682_review.md)
