# PR #9582 Swift 바인딩 Linux 검토

[통합 PR #9582](https://github.com/edwardkim/rhwp/pull/9582)에 #9579의 SwiftUI 조건부 컴파일과 SwiftPM 테스트 입력 경로 수정을 반영했습니다. [원 PR 검토](pr_9579_review.md)

- Ubuntu 26.04 x86_64와 Swift 6.3.3에서 원 PR 기준의 SwiftPM 빌드가 `no such module 'SwiftUI'`로 실패하는 것을 확인했습니다. 수정 후 잠금 버전으로 빌드한 Native Skia 라이브러리에 연결해 첫 쪽 텍스트 읽기와 텍스트 내보내기를 포함한 테스트 4건이 통과했습니다.
- #9581과 합친 코드 `51a559ecbc78f3b2508914e11e1404c2308ce11f`에서도 Native Skia 라이브러리를 다시 빌드하여 같은 테스트 4건이 통과했습니다. 최신 `devel` `d0b82fc26fed66fe1a431b072afa0fc08c62aa41`와 제출 head의 병합 트리는 시험한 통합 트리와 비교해 `mydocs/` 밖에서 차이가 없었습니다. 라이브러리 SHA-256은 `8471aef7a46486be656d6a9fef140b3526a7aee1a5a864c36f75540d7406f98d`입니다.
- 제출 head `236debd973513fe41efeb7baed1e4e48bedc8d3b`에서 필수 Build & Test와 변경 범위에 해당하는 검사가 성공했습니다. [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46222836877/job/141228299382) · [CI Impact Policy Controller](https://github.com/edwardkim/rhwp/actions/runs/46222836364) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/46222836760) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/46222836717) · [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/46222836723)
