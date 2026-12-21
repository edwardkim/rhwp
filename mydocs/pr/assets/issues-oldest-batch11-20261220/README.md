# 제11차 오래된 이슈 통합 검증

최종 검토 기준 `a9d15578607feb54139c52fb5f0808f01454e95c`. 신규 외부 PR #10564·#10568·#10570·#10571·#10572를 번호순으로 체리픽하고, 제10차의 잔여 #9431·#9566 보정과 제11차의 재현된 10건을 적용했다. 회귀 검사는 macOS 최소 글꼴 환경에서, 시각 검사는 실제 문서 글꼴 공급과 데스크톱 Hancom PDF Print를 기준으로 수행한다.

## 원 PR 검토

- #10564의 저장 위치 리셋 전 로고·표의 물리 쪽 소유와 배치 검사. [Native 재검증](pr10568-native-claim-revalidation.json)
- #10568의 대형 표 처리·병합 칸·자동 간격과 이번 이슈 수정의 [적용 순서 및 충돌 해결](pr10568-rebase.md), [Native 구조 및 성능 검사](pr10568-native-contract.md), [원본 입력 감사](pr10568-source-input-audit.json).

- #10570의 저장 글자 높이 전진 조건 및 2쪽 복원. [접수·리베이스](pr10570/intake-and-rebase.json) · [메인터너 보정](pr10570/maintainer-correction.md) · [Native TSV](pr10570/native/silhouette.tsv).

- #10571 예술인권리보장법 비교표 30쪽. [Native 전쪽 TSV](pr10571/native/silhouette.tsv) · [WASM 전쪽 TSV](pr10571/wasm/silhouette.tsv) · [기준 재현](pr10571/intake-and-base-reproduction.json) · [개별 검토](../../archives/pr_10571_review.md). 최저 Native 27.87%→99.89%, WASM 28.35%→99.90%. 원 PR 제출값 대비 하락 0쪽이다.
- #10572 GTK 지연 붙여넣기 및 저장 후 전환. [Ubuntu 실제 UI와 Native 재열기](pr10572/linux-gtk-validation.json) · [개별 검토](../../archives/pr_10572_review.md). GTK 자체 테스트 22건과 실제 HWP/HWPX 편집을 통과했다.

최신 후보의 [전체 Rust·WASM·Studio 검증](pr10572-rust-wasm-studio-validation.json)은 최소 글꼴 15,696 passed, Native Skia 라이브러리 4,037 passed, 지정 모듈 220 passed이다. 직접 주장 문서 16조건 60쪽씩 최저 Native·WASM 98.47%, 이전 주장 30쪽씩은 PNG까지 동일하다. #10568의 직접 13조건 1,590쪽씩도 직전 검토와 PNG가 동일하다. [Native 재대조](pr10568/post-10572-native-revalidation.json) · [WASM 재대조](pr10568/post-10572-wasm-revalidation.json). 최신 Native·fresh WASM 정본 보호 각각 24조건 2,632쪽, 총 5,264쪽은 PNG와 공식 TSV 모두 동일했고 하락·실패 0건이다. [Native 보호 재검증](protected/native-revalidation-10572.json) · [WASM 보호 재검증](protected/wasm-revalidation-10572.json).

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
