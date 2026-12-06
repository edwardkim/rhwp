# PR #9941 셀프 리뷰 — 0.9.2 승격 검증 보완

## 판정

[#9941](https://github.com/edwardkim/rhwp/pull/9941)의 CI 정책 변경을 검토 후 통합했다. 제품 기준은 #9940이 반영된 `530bd909b27a5b50b1d3bd8b58697ae9d9d3d18c`다.

| 구분 | 결과 |
| --- | --- |
| 검사한 PR head | `87988bda673c8f61d2d36d9a6312adcec9018de2` |
| 병합 모의 및 실제 tree | `fb6153410fc1e59db7b1cdffd9c55595358be93f` |
| devel 병합 | [`1154ee381017`](https://github.com/edwardkim/rhwp/commit/1154ee381017540717113aea80a9c213b5c7ea66) |

## 검증

- 로컬 workflow 계약 350건, 승격 정책·Print 영수증 15건과 수정 workflow의 `actionlint`가 통과했다. 서로 다른 트리, 다른 실행 차수, 만료 증적, 실패한 승격 사전검사가 재사용을 승인하지 않음을 확인했다.
- 정확한 코드 head에서 [Full CI](https://github.com/edwardkim/rhwp/actions/runs/47628761646), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/47628761653), [Adapter](https://github.com/edwardkim/rhwp/actions/runs/47628761610), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/47628761559), [Print 영수증](https://github.com/edwardkim/rhwp/actions/runs/47628761577)이 통과했다. 첫 정책 이벤트는 작업이 생성되기 전에 실패했고, 후속 감사가 같은 head의 `CI Impact Policy` 성공을 게시했다.
- #9940을 포함한 최신 `devel`과 병합했을 때 제품 코드·회귀 fixture의 변경이 없고, 모의 tree가 실제 병합 tree와 일치했다.

## 릴리즈 범위

국·영문 안내와 변경 이력에 [#9940](https://github.com/edwardkim/rhwp/pull/9940)의 티베트어·미얀마어 조형 및 HWP5 변경 추적 저장을 반영했다. 기여자 원장은 직전 태그부터 이 기능 기준까지 1,940개 커밋과 PR 254건을 대조했다. 기여자는 22명과 Dependabot이다.

승격 증거는 기록 PR을 병합한 최종 `devel` 커밋에서 생성한다. Print 영수증 검사는 `devel`에서 실행한다. GitHub 출시와 별개로 Chrome·Edge·Firefox 스토어 제출과 게시는 메인테이너가 수동 처리한다.
