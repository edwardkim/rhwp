# PR #9676 검토 · fontconfig 없는 Windows의 설치 글꼴

**승인**

[원 PR #9676](https://github.com/edwardkim/rhwp/pull/9676)의 검토 head는
`c076b08c53ca7b568faa85796700cd518fc7ce4f`이다. `devel`
`623fdeafe9986864a235f12deed7b4c52d908314` 위에
`d48364cfd3e8bcaf4d7910a065c8f9bdd1fdd2a6`으로 충돌 없이 적용했다.
대상 Python 파일 세 개의 stable patch ID는 양쪽 모두 `d4c98532aaeccd103d11e390f047fa2c02baf455`다.

`win10-ted`의 Windows 10 SSH PowerShell에서 `fc-list`가 없는 상태를 확인했다.
같은 Native 실행 파일과 동일한 Arial 재현본으로 비교했다. 기준에서 Arial, Times New Roman,
맑은 고딕, Batang, 바탕, 휴먼명조를 설치 이름으로 찾지 못했다. 후보에서 여섯 이름을 모두 찾았다.
기준은 Arial을 Noto Sans KR로 치환했다. 후보의 실제 PNG는 `arial.ttf`를 직접 공급한 PNG와
SHA-256이 같았다.

Windows 집중 테스트는 기준 16건, 후보 17건이 모두 통과했다. Windows 전체 Visual Sweep
테스트에서 기준과 후보에 공통으로 남은 10건은 Windows 경로 구분자와 정본의 POSIX 경로 문자열을
비교하는 기존 오류다. 기준에만 별도 worker 테스트 오류 1건이 더 있었다. macOS 전체 Visual Sweep
Python 테스트는 272건이 통과했다. [Windows A/B 실행 근거](../assets/issue_9675/validation.json)

검토 범위는 설치 글꼴 탐지와 Native 웹폰트 치환 판정이다. 해결 이슈는 #9675다.

## Merge 후 contributor PR comment 계획

기여에 감사드리고 통합 PR과 병합 SHA를 확인해 안내한다. Windows 10에서 설치 Arial 출력과 파일 직접 공급 출력의 SHA-256 일치, 집중 17건 결과를 증거에 연결한다. 병합 SHA로 고정한 raw 이미지 응답의 해시를 확인한 뒤 게시하고 원 PR을 닫는다.

[통합 PR #9682](https://github.com/edwardkim/rhwp/pull/9682) · [통합 검토 및 CI](pr_9682_review.md)
