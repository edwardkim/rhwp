# 오래된 이슈 18차 및 리뷰어 미지정 PR 2건 통합

기준 `c89c19eca75fbce342af8e1dc09292ddfe863c9c`, 브랜치 `review/integration-20261222-batch18`. 최초 접수 시 원 PR 2건을 번호 순서대로 누적 적용했다.

## 원 PR 개별 검토

| 원 PR | 작성자 | 검토 결과 | 변경·증적 |
|---|---|---|---|
| #10644 | ArcSolver | 메인터너 보정 후 수용 가능 | [개별 검토](../../archives/pr_10644_review.md), 228개/653쪽 SVG와 저장 ZIP 대조 |
| #10646 | holelung (첫 기여) | 승인 | [개별 검토](../../archives/pr_10646_review.md), 실제 5개 문서 편집·저장 동등성과 Studio E2E |

## 이슈 검토

- [#10179](10179/README.md): 과업지시서 264→263쪽 조판과 분할 표 저장 프레임, 굵은 글자 전진 개선. Native·fresh WASM 각 263쪽 전체 최저 98.58%/98.62%, 98% 미만 0쪽.
- [#9172](9172/README.md): 실제 한컴 2020 클립보드에서 양쪽·짝수·홀수 꼬리말을 복원했다. 실제 Studio 붙여넣기 및 HWP/HWPX 두 차례 저장·재열기, Native·fresh WASM 총 12쪽 100.00%. [판정표](9172/pasted/silhouette.tsv).
- #10636·#10645: 위 두 원 PR로 해결. 원 기여 head 및 체리픽 대응은 각각의 검토 문서에 기록했다.
- [#10537](10537/): 기존 devel에서 Native·WASM 각 12쪽 최저 98.13%/98.16%로 확인. [증거 댓글](https://github.com/edwardkim/rhwp/issues/10537#issuecomment-7938997911)로 종료 완료.
- [#8699](8699/README.md): 공개 합성 재현 및 단 정의 없는 대조군에서 기존 해결 확인. 기준한 원래 파일은 공개 첨부되지 않아 실제 확인한 조건과 출력 좌표를 기록했다. 병합 후 증거 댓글과 종료를 진행한다.
- 전체 미해결 목록 94개를 오래된 순서로 재검토했다. 기존 tracking·담당 진행·합의되지 않은 Hancom 출력 기대·정확한 원본이 없는 사례는 개선 후보에서 제외했다. #10522는 차트·각주 등의 잔여 페이지가 98% 미만이며 추가 작업을 남겨 둔다. 신규 해결 4건과 기존 해결 확인은 현재 수용 가능한 범위이고 나머지 후보는 다음 회차에서 검토한다.

## 공동 검증

- 최소 글꼴 Mac 전체 nextest 15,841건 통과·1건 신규 테스트 기대값 오류·43건 생략. 해당 테스트의 전체 표 배치 기대값을 수정해 1/1 재실행 통과. 제품 code 및 시각 산출물 동일. 신규 #8699 2개 보안 코퍼스 검사도 실행하여 성공했다.
- Native 보호 문서 24개·2,632쪽 기존 공식값 하락·상승 0. [Native 검증 기록](protected-native-validation.json).
- [fresh WASM 보호 문서 24개·2,632쪽](protected-wasm-validation.json) 공식값 하락·상승 0. `sample10` 1쪽은 최초 실행에 누락된 외부 연결 그림 세 원본을 공급해 99.96%로 복원했다. 나머지 전쪽 검증을 재사용했다.
- #9172 추가 변경은 `foreign_paste`의 HWP JSON 변환과 Studio guard에 한정된다. 기존 문서 열기·조판·렌더링 경로의 #10179 및 보호문서 검사 결과를 재사용했다. #9172 실제 붙여넣기 출력은 새 WASM에서 생성하고 Native와 새 WASM으로 각각 검증했다.
- Native Skia CI 대응 21개 모듈 및 lib 4,037건 통과, 11건 생략. 모든 Rust lint 묶음, workspace build, fmt 및 suite manifest 검사 통과. #9172 추가 뒤 focused test 33건 통과 및 최종 전체 회귀 15,843건 통과·43건 생략, 실패 0건. [실행 기록](local-validation.json).
- Studio TypeScript·단위 3,009건 통과·2건 생략. 최종 fresh WASM Studio build·실제 Chrome E2E 15건 통과. [실측](10646/README.md).
