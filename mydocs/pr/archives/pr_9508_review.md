# PR #9508 누적 검토

## 판정

**해당 범위 수용 가능.** 통합 후보의 전체 필수 검사와 최종 GitHub CI 결과를 확인한 뒤 병합한다. [원 PR #9508](https://github.com/edwardkim/rhwp/pull/9508) · [검토 계획](../seo_rii_20261129_first30_review_plan.md)

## 적용과 의존성

원 head는 `4983541a89bb984e73e75ad024c5ba828d8d97a8`이다. `edwardkim`의 리뷰 요청을 확인했다. 30건 중 23번째로 `b76b4dcaaaad6c0dd8f8128064f58f8a43f01fba`에서 원 이력을 보존해 반영했다. 현재 기준 `80d3dc3d3a` 및 누적 적용에서 충돌은 없었다. 포함된 선행 원 PR은 #9482·#9483·#9484·#9489·#9490·#9492·#9493·#9494·#9497·#9498·#9502이다.

## 검증 결과

WinUI 프로젝트가 저장소의 기존 아이콘을 Windows 실행 파일의 ApplicationIcon으로 사용한다. 창도 같은 아이콘을 요청하며, Windows 빌드와 실행 파일의 시작을 확인했다.

단일 게시 EXE의 PE 리소스를 읽어 16·24·32·48·64·128·256px 일곱 이미지의 내용을 원본 ICO와 바이트 단위로 대조했다. 일곱 이미지 모두 일치했다.

## Merge 후 contributor PR comment 계획

통합 PR 병합 커밋 13529aac69cecdff2c52cfd37ba53cde19266e3a에 원 head 4983541a89bb984e73e75ad024c5ba828d8d97a8가 포함됐다. GitHub에서 확인한 원 PR 상태는 MERGED이다. 원 기여 감사, 통합 사실과 아래 검증 결과를 원 PR 댓글에 남긴다.

Windows 단일 게시 EXE의 PE 아이콘 일곱 크기를 읽어 저장소의 원본 ICO와 바이트 단위로 일치함을 확인했습니다. [통합 PR](https://github.com/edwardkim/rhwp/pull/9577) · [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46197253288) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46200108589)
