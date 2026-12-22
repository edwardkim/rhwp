# PR #10638 리뷰 — Qt X11 빈 클립보드 붙여넣기 검사

## 최종 판정

**메인터너 보정 후 승인.** 로컬 공통 검증 및 최종 리베이스 증적을 확인했다.

## 접수 정보

| 항목 | 값 |
|---|---|
| 원 PR·작성자 | [#10638](https://github.com/edwardkim/rhwp/pull/10638) / seo-rii |
| 원 head | `4ae09c44c4f21954665f4f1a554e20caaf11fa09` |
| 최신 기준 | `962a25fa1499cf9fce808042050c692f27bca713` |
| 검토 브랜치 | `review/integration-20261222-batch17` |
| 리뷰어 | jangster77 |

| 원 커밋 | 체리픽 커밋 |
|---|---|
| `4ae09c44c4f21954665f4f1a554e20caaf11fa09` | `a48eb9e04d3579b4e663226a14c3910bd662a803` |

## 변경 검토와 증적

Ubuntu PySide6에서 기존 xcb 1배의 빈 MIME 객체 실패를 재현하고 원 PR 적용 후 해소를 확인했다. 1.5배의 기존 그리기 테스트 두 개는 실제 DPR과 모형 타일 배율 불일치로 별도 발견하여 테스트에 한해 보정했다. offscreen/xcb × 1/1.5배 네 환경에서 각각 78건, 총 312건 통과. 제품 조판에는 변화가 없다.

[DPR 원인·검증](../assets/issues-oldest-batch17-20261222/qt-x11-dpr.md)

## 최종 공통 검증

최종 기준 `02f7c52404c486d5f1e96bf14dac6257ca424ff4`에서 29개 커밋의 patch가 전부 동일하고 제품·회귀 소스의 변경이 없음을 확인했다. [리베이스 및 검증 내역](../assets/issues-oldest-batch17-20261222/final-rebase-validation.json).

[통합 검증](../assets/issues-oldest-batch17-20261222/README.md)에 검증 head·결과 및 CI 상태를 기록한다.

## Merge 후 contributor PR comment 계획

원 head `4ae09c44c4f21954665f4f1a554e20caaf11fa09`의 반영 범위와 개별 검증 결과, 실제 메인터너 보정의 원인 및 대조 자료를 최종 병합 SHA에 고정하여 연결한다. 통합 PR의 CI 및 후속처리 기록을 연결하고 원 PR의 리뷰·종료를 확인한다.
