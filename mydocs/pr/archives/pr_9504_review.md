# PR #9504 누적 검토

## 판정

**메인터너 보정 후 수용 가능.** 통합 후보의 전체 필수 검사와 최종 GitHub CI 결과를 확인한 뒤 병합한다. [원 PR #9504](https://github.com/edwardkim/rhwp/pull/9504) · [검토 계획](../seo_rii_20261129_first30_review_plan.md)

## 적용과 의존성

원 head는 `6489939e707db66b7fffa9560f0a453e7884a2f4`이다. `edwardkim`의 리뷰 요청을 확인했다. 30건 중 20번째로 `8d24dcb5b845aa814488aa2bda05431cf8e6e7c1`에서 원 이력을 보존해 반영했다. 현재 기준 `80d3dc3d3a` 및 누적 적용에서 충돌은 없었다. 포함된 선행 원 PR은 #9482·#9483·#9484·#9489·#9490·#9492·#9493·#9494·#9497·#9498이다.

## 검증 결과

분리 전 SDK로 되돌린 대조본도 게시 직후 종료됐다. 같은 빌드의 XAML·PRI를 함께 배치하자 HWP·HWPX가 열렸다. 8b8f40aa07에서 SDK 게시 리소스 생성을 켠 뒤 새 소스 폴더에서 기본 자체 포함 게시를 다시 실행했다. 앱 리소스 Rhwp.WinUI.pri, Native DLL, 실제 HWP·HWPX 열기를 확인했다. Windows ML과 WebView2 런타임 파일은 게시 폴더에 없었다.

같은 게시 옵션과 동일한 Native DLL로 비교하면 단일 EXE는 303,929,819바이트에서 237,923,284바이트로 줄었다. 두 실행 파일은 공개 HWP·HWPX를 각각 세 번 열었다. 첫 쪽 렌더링 뒤 작업 집합의 중앙값은 HWP 1,688.98→1,728.64MiB, HWPX 713.55→730.90MiB였다. private bytes 중앙값은 각각 1,233.75→1,269.56MiB와 283.88→295.75MiB였다. 패키지에서 리소스를 실제로 추출해 Microsoft.ML.OnnxRuntime.dll과 DirectML.dll이 분리 후 빠졌음을 확인했다. [Windows App SDK 이슈 #6720](https://github.com/microsoft/WindowsAppSDK/issues/6720)

개발 빌드와 게시를 같은 소스 폴더에서 번갈아 실행하면 개발용 PRI가 게시에 재사용되는 것도 재현했다. 최종 보정에서 게시용 중간 경로를 분리했다. 빈 중간 경로부터 개발 빌드, 자체 포함 폴더 게시, 단일 EXE 게시, 개발 재빌드 순으로 실행해 두 문서의 열기와 UI Automation 본문을 네 단계 모두 확인했다.

## Merge 후 contributor PR comment 계획

통합 PR 병합 커밋 13529aac69cecdff2c52cfd37ba53cde19266e3a에 원 head 6489939e707db66b7fffa9560f0a453e7884a2f4가 포함됐다. GitHub에서 확인한 원 PR 상태는 MERGED이다. 원 기여 감사, 통합 사실과 아래 검증 결과를 원 PR 댓글에 남긴다.

SDK 구성 요소 분리와 같은 게시 조건으로 단일 EXE가 약 63MiB 줄었습니다. 문서를 연 뒤의 메모리는 소폭 늘었습니다. 게시에서 필요한 PRI가 누락되거나 다른 빌드의 PRI가 재사용되는 문제를 보정했고 개발 빌드·폴더 게시·단일 EXE 게시·재빌드에서 모두 HWP와 HWPX를 열었습니다. [통합 PR](https://github.com/edwardkim/rhwp/pull/9577) · [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46197253288) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46200108589)
