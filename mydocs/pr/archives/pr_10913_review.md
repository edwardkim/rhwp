# PR #10913 검토 — 쪽 나눔과 중첩 표, 그림 출력, 편집·접근성·PWA

## 최종 판정

**메인터너 보정 후 수용 가능.** jangster77이 제출한 [통합 PR #10913](https://github.com/edwardkim/rhwp/pull/10913)에서 12건의 기여를 검토했다. 여섯 건은 그대로 승인하고 여섯 건은 반례를 보정했다. [원 PR의 27개 커밋과 통합 트리](../assets/integration_10879_10902_20261227/picks.tsv) · [구현과 검토 근거](pr_10913_review_impl.md)

| 원 PR 검토 | 기여자 | 판정 | 결과 |
| --- | --- | --- | --- |
| [#10879](pr_10879_review.md) | planet6897 | 메인터너 보정 후 수용 가능 | 각 구역의 시작 쪽을 앞 구역에서 이어진 번호로 판정합니다. 참조를 남기고 넘친 각주 줄을 다음 쪽에 배치하며 독일 자료에서 WMF 그림이 잘리던 문제도 해결했습니다. |
| [#10882](pr_10882_review.md) | planet6897 | 승인 | 메모 삭제 전의 컨트롤 위치를 사용합니다. 뒤 각주와 본문이 삭제 직후와 저장·재열기 뒤에도 같은 위치에 남습니다. |
| [#10884](pr_10884_review.md) | dicebattle | 승인 | PDF 내보내기에서 반복된 그림과 마스크의 검증·압축 결과를 재사용합니다. 반복 그림, 편람, 장문에서 각 PDF의 바이트가 유지됐습니다. |
| [#10885](pr_10885_review.md) | planet6897 | 승인 | 문단에 본표와 띠 표가 함께 있을 때 한 줄 높이를 두 번 소비하지 않습니다. 단독 표의 줄 전진도 확인했습니다. |
| [#10888](pr_10888_review.md) | planet6897 | 메인터너 보정 후 수용 가능 | 한 칸 표 안에서 나뉘는 표의 캡션과 안 여백, 다음 문단 간격을 보정했습니다. 첫 쪽 닫는 선과 일치하는 경계를 보존해 다음 쪽 병합 행이 늘어나지 않습니다. |
| [#10895](pr_10895_review.md) | seo-rii | 승인 | 분할된 셀의 실제 글줄과 같은 쪽·단에 캐럿을 표시하고 글을 고친 뒤 다시 계산합니다. |
| [#10896](pr_10896_review.md) | planet6897 | 승인 | 바탕쪽을 보존할 수 없는 HML 저장을 거절하고 이유를 알려 줍니다. 다른 형식과 바탕쪽 제거 후의 저장도 확인했습니다. |
| [#10897](pr_10897_review.md) | seo-rii | 메인터너 보정 후 수용 가능 | Native에서 한컴 PDF의 외곽선 글자와 열기 방식 선택을 지원합니다. 인쇄 배율의 반올림 때문에 선 폭의 허용 경계가 거절되던 문제를 보정했습니다. |
| [#10898](pr_10898_review.md) | seo-rii | 메인터너 보정 후 수용 가능 | 쪽별 본문과 표 셀을 화면 읽기에 제공하고 Qt 조회 오류를 해결했습니다. 읽기 응답의 실제 할당 용량을 한도에 반영했습니다. |
| [#10899](pr_10899_review.md) | planet6897 | 메인터너 보정 후 수용 가능 | 하위 경로에 설치한 PWA가 해당 경로에서 시작합니다. 빌드 시 파일 처리기 주소도 함께 보존합니다. |
| [#10900](pr_10900_review.md) | planet6897 | 메인터너 보정 후 수용 가능 | WMF의 굵은 글자와 그림의 잘린 영역, 장치 펜 너비, 고정폭 글꼴 지정을 함께 보정했습니다. |
| [#10902](pr_10902_review.md) | planet6897 | 승인 | 구역 마지막의 어울림 그림을 담은 줄이 단 너비를 차지하면 다음 쪽으로 넘깁니다. 옆에 본문을 배치할 수 있는 줄은 유지합니다. |

## 검증 범위와 결과

기준 devel은 `ca070aaf74a2d591e860f52517308f9d2e35627d`이다. 제품 코드는 `6096e6082f93aadc783a1d126e02be64b4176329`에서 검증했고 이후 검토 증적, 인쇄본과 쪽수 자료를 추가했다. 제출한 커밋은 `0fd4f54466860e9b13453baabde9839c6fde55e1`이다.

- [로컬 검증](../assets/integration_10879_10902_20261227/README.md)에서 macOS 집중 회귀 517건, 전체 nextest 16,228건이 통과했다. 전체에서 43건을 건너뛰었다. Native Skia, Clippy, workspace, release 빌드, 문서 테스트, 쪽수 대조와 새 샘플 보안 검사도 통과했다. Studio 3,083건 통과, pkg-node가 필요한 2건 생략이다. [Ubuntu 검증](../assets/integration_10879_10902_20261227/native/README.md)에서 PDF 열기와 접근성의 실제 소비 경로를 점검했다.
- [15개 조합](../assets/integration_10879_10902_20261227/summary.tsv)을 96 DPI에서 Native Skia와 새 WASM Canvas2D로 각각 878쪽씩 대조했다. 두 경로 모두 최저 98.47%이며 기준판 대비 하락은 없었다. WASM은 Mac에서 wasm-pack으로 빌드했다. [보호문서 24종](../assets/integration_10879_10902_20261227/protected/summary.tsv)은 전부 이전 값과 같았다.
- 기여자 제출값보다 낮아 보인 [204건](../assets/integration_10879_10902_20261227/vs-pr.tsv)은 같은 조건으로 원 PR을 재실행했을 때 후보와 PNG가 같았다. [원 PR 대조 1,724건](../assets/integration_10879_10902_20261227/direct-summary.tsv)에서 22건이 개선되고 1,702건은 유지됐다.
- [추가 대조 341건](../assets/integration_10879_10902_20261227/controls-summary.tsv)은 최저 98.25%다. 별도 이슈 [#10877](https://github.com/edwardkim/rhwp/issues/10877)의 [제목 오배치](../assets/integration_10879_10902_20261227/external-10877.tsv)는 2쪽 두 경로에서 기준판과 후보 모두 2.06%로 동일했다. 이 미해결 쪽을 통과 건수에서 제외했다. #10877·#10878과 접근성 로드맵은 이번에 종료하지 않는다.

## GitHub Actions

코드 커밋에서 35건 성공, 6건 생략을 확인했다. 필수 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/52004733630/job/160802417038), [Native Skia](https://github.com/edwardkim/rhwp/actions/runs/52004733630/job/160793156765), [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/52004733501), [Adapter](https://github.com/edwardkim/rhwp/actions/runs/52004733621), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/52004733624), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/52004733608), [인쇄본 등록](https://github.com/edwardkim/rhwp/actions/runs/52004733440)이 통과했다. [pull_request_target 실행](https://github.com/edwardkim/rhwp/actions/runs/52004732572)은 작업을 만들기 전에 실패했다. 이후 [workflow_run 정책 검사](https://github.com/edwardkim/rhwp/actions/runs/52007716790)가 같은 코드 커밋에 성공을 보고했다.

병합 시뮬레이션에서 충돌이 없었고 PR 본문의 이미지 88개를 원본과 대조한 뒤 Chrome에서 표시를 확인했다. 검토 문서와 오늘할일을 반영한 후속 커밋에서 CI와 최신 병합 조건을 다시 확인한다. 병합 뒤 #10821·#10836·#10837·#10862·#10880에 결과를 남기고 원 PR 12건의 검토 게시와 종료를 확인한다.
