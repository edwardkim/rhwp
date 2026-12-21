# [PR #9598](https://github.com/edwardkim/rhwp/pull/9598) macOS AppKit 참조 편집기 검토

2026-12-21 · 기여자 seo-rii · 검토자 edwardkim · [수용 PR #10615](https://github.com/edwardkim/rhwp/pull/10615)

## 메인테이너 보정 후 수용

검토한 소스는 `seo-rii/rhwp:task/8701-appkit-editor-reference`의 `5e83c3e42d7c8d7619efbbadcf4ffd5cdde51a48`이다. 원 PR은 재개 시점의 devel과 15개 경로에서 충돌했다. 원본을 덮어쓰지 않고 개발자용 예제를 분리해 [#10615의 최종 검사와 병합](pr_10615_review.md)을 마쳤다.

- [AppKit 변경 28개](../assets/pr9598-appkit/appkit-commits.tsv)는 작성자와 원 커밋 정보를 유지해 이관했다. 각 커밋에서 원본과 이관본의 `apps/AppKit` 트리가 일치했다.
- [공통 변경 13개](../assets/pr9598-appkit/common-commits.tsv)는 #9780·#10104의 반영 이력과 대조했다. `exact_diff`는 원 커밋과 당시 통합 커밋의 diff가 같은지를 나타낸다. 최신 공용 구현을 유지했다.
- 나머지 11개는 부모 두 개를 가진 병합 커밋이다. 각 커밋의 `git show --cc --name-only`에서 두 부모와 모두 다른 파일은 없었다.
- [로드맵](../../../ROADMAP.md#네이티브-앱-개발자를-위한-참조-구현)과 [Swift 바인딩 안내](../../../bindings/swift/README.md)에 소스 예제를 연결했다. 설치 패키지·배포 서명·공증·업데이트를 rhwp의 배포 채널에 추가하지 않았다.

## 변경과 실행 확인

| 보완 | 확인 결과 |
| --- | --- |
| `725c3eb2fa`·`668e06fd88`·`5936aab95c` | 개발용 로컬 번들, 선택형 Quick Look 확장, Linux 검사 글꼴과 시작 안내를 정리했다. 한글과 공백이 있는 다른 경로에서도 앱과 예제 문서를 열었다. |
| `dcba015ad6` | macOS 경고음 API와 그림 속성 창의 MainActor 호출을 보완했다. 실제 Mac에서 빌드했다. |
| `aff1ca842e` | Metal 초기화 중 함수 포인터 크기 불일치가 발생해 `dladdr`에 전달하는 함수의 C 호출 규약을 명시했다. 실제 Metal 타일을 확인했다. |
| `fe761f6264` | Apple 링커가 문자열 표 정렬 오류를 보고했다. 앱 예제용 Native FFI를 빌드할 때만 `-C strip=none`을 적용했다. |
| [이슈 #10605](https://github.com/edwardkim/rhwp/issues/10605) | 글자를 넣은 새 표에서 지정한 높이가 저장 후 사라졌다. 공통 경로를 [#10614](https://github.com/edwardkim/rhwp/pull/10614)에서 수정했다. [두 형식의 저장과 인쇄](../../report/task_m100_10605_report.md)를 다시 대조하고 Swift 예제에서도 3,284가 유지됨을 확인했다. |
| `4e3ccb8e1c` | 관련 경로를 바꾸는 devel PR에서 macOS 검사를 수행한다. 60분 상한과 읽기 권한을 두고 필수 집계에 연결했다. |

## Merge 후 contributor PR comment 계획

원 PR을 닫기 전에 원 커밋과 미응답 리뷰 요청을 다시 확인한다. 종료 리뷰에 기여자 감사, AppKit 28개 변경과 선행 통합 13개의 구분, 메인테이너가 보완한 이유와 커밋, [예제 안내](../../../apps/AppKit/README.md), #10614와 #10615, macOS 연동 결과와 미확인 범위를 담는다. 이 PR의 검토 대상은 참조 앱과 바인딩 사용법이다. 새 표의 실루엣 검증은 별도 [#10614 검토](pr_10614_review.md)에서 다뤘다. 기존 리뷰와 기여자 브랜치는 보존한다.
