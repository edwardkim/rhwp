# 제11차 오래된 이슈 통합 검증

최종 검토 기준 `a9d15578607feb54139c52fb5f0808f01454e95c`. 신규 외부 PR #10564·#10568·#10570을 번호순으로 체리픽하고, 제10차의 잔여 #9431·#9566 보정과 제11차의 재현된 10건을 적용했다. 회귀 검사는 macOS 최소 글꼴 환경에서, 시각 검사는 실제 문서 글꼴 공급과 데스크톱 Hancom PDF Print를 기준으로 수행한다.

## 원 PR 검토

- #10564의 저장 위치 리셋 전 로고·표의 물리 쪽 소유와 배치 검사. [Native 재검증](pr10568-native-claim-revalidation.json)
- #10568의 대형 표 처리·병합 칸·자동 간격과 이번 이슈 수정의 [적용 순서 및 충돌 해결](pr10568-rebase.md), [Native 구조 및 성능 검사](pr10568-native-contract.md), [원본 입력 감사](pr10568-source-input-audit.json).

- #10570의 저장 글자 높이 전진 조건 및 2쪽 복원. [접수·리베이스](pr10570/intake-and-rebase.json) · [메인터너 보정](pr10570/maintainer-correction.md) · [Native TSV](pr10570/native/silhouette.tsv).

최종 후보의 [전체 Rust 검증](pr10570-rust-validation.json)은 15,693 passed, Native Skia 라이브러리 4,037 passed, 지정 모듈 220 passed이다.

## 제11차 개선 대상

| 이슈 | 개별 분석 |
| --- | --- |
| #9630 | [필드 경계와 반복 저장](9630/analysis.md) |
| #9656 | [확인용 글머리표](9656/analysis.md) |
| #9660 | [어울림 표 뒤 저장 쪽 경계](9660/analysis.md) |
| #9661 | [복수 구역 정의 페이지 설정](9661/analysis.md) |
| #9704 | [본문 하단 정확 일치 경계](9704/analysis.md) |
| #9705 | [EMF PATCOPY](9705/analysis.md) |
| #9707 | [누락 TTF와 표 번호 문단의 자연 전진](9707/analysis.md) |
| #9749 | [칸 안 글 앞으로 그림](9749/analysis.md) |
| #9767 | [중첩 표 셀 균등화](9767/analysis.md) |
| #9803 | [평면 표 행 조작과 전체 병합](9803/analysis.md) |

## 선행 보정

- [#9431 불필요한 탭 리더](9431/analysis.md)
- [#9566 조직도 및 예산 표](9566/analysis.md)

## 이미 해결된 이슈

- [#9684 필드 저장 검증 및 종료](https://github.com/edwardkim/rhwp/issues/9684#issuecomment-7885363366)
- [#9706 실제 글꼴 공급 검증 및 종료](https://github.com/edwardkim/rhwp/issues/9706#issuecomment-7885891141)

#9662는 삭제 경계의 기대 동작이 불명확하며 #9663은 과거와 동일한 성능 환경을 확보할 수 없었다. #9695는 비공개 자료의 구체적 재현 입력이 필요하다. #9591·#9732·#9743은 기존 담당 또는 논의 상태를 유지한다.
