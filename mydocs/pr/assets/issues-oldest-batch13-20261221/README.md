# 오래된 이슈 13차 및 원 PR 통합

- 기준 devel `f6b98eddf30265ef308cd05471065ca655442e9b`
- 최종 제품 `0002ca6849018a194b892136a215c3c28455ee46`
- 이슈 10건: #10031, #10072, #10074, #10075, #10076, #10077, #10078, #10121, #10145, #10146
- 원 PR 5건: #10578, #10579, #10603, #10606, #10609
- #10610·#10611은 사용자 지정 다음 회차, #10615는 사용자 지정 제외

- 검토 중 #10614가 원 작성자의 PR에서 병합되어 최신 devel `a0cf95476704dca723b46e99681375d154241cd1`에 반영됐다. [기준 전진·병합 트리 비교](intake/base-advance-10614.json)에서 새 표의 높이 조절·저장 경로 보존과 공유 파일의 독립 함수 변경을 확인했다. 이번 통합에는 중복 체리픽하지 않는다.

## 직접 시각 검증

최종 제품에서 각 경로 23종·45쪽을 96 DPI raw 2px 실루엣으로 비교했다. Native 최저 98.64%, fresh WASM 최저 98.69%, 98.00% 미달 0쪽이다. [전체 검증 기록](direct-validation.json), 원 PR의 [원본 수치·동일 환경 기준 비교](intake/source-claim-comparison.json), [최종 Native PNG 동일성 검사](intake/native-direct-reuse-audit.json), [실제 공급 글꼴 파일명·해시](intake/source-font-programs.json).

각 이슈의 원인·수정 근거와 독립 한컴 Print 증적은 아래 분석에 연결한다. #10076은 PDF import의 공유 CMap 자원 계약, #10078은 현대 HWP 레코드의 반복 저장 보존 검증이다.

- [#10031 분석](10031/analysis.md)
- [#10072 분석](10072/analysis.md)
- [#10074 분석](10074/analysis.md)
- [#10075 분석](10075/analysis.md)
- [#10076 분석](10076/analysis.md)
- [#10077 분석](10077/analysis.md)
- [#10078 분석](10078/analysis.md)
- [#10121 분석](10121/analysis.md)
- [#10145 분석](10145/analysis.md)
- [#10146 분석](10146/analysis.md)

## 실제 Studio 소비자 검증

Chrome 로컬 글꼴 권한을 허용하고 fresh WASM 해시 확인 후 screen/print, Canvas2D·CanvasKit compat/default 60개 실제 출력을 기록했다. 이슈 대상 20개 백엔드 대조가 통과했고 HancomEQN 미검출로 전환된 4개도 출력 동일성·잉크 보존 검사를 통과했다. 검증 브라우저에서 원본 HancomEQN을 추가 공급한 6건은 모두 요청 백엔드를 사용했고 4개 대조가 통과했다. 원 PR 문서 16개 백엔드 대조의 report-only 불일치는 기준 devel WASM과 같은 Studio로 재대조했다. 12개 대조의 차이 픽셀 수가 동일했으며 #10579 평가결과서의 4개만 보정된 배치에 따라 136~140픽셀 변했다. 독립 Print의 전쪽 판정은 위 직접 검증에 기록했다. [브라우저 결과](intake/browser-consumer-validation.json).

#10579가 새로 추가한 평가결과서의 2쪽은 기존 devel에서도 동일한 본문 하단 넘침 1건을 가졌다. 2024 Print와 Native·fresh WASM의 표 아래 괘선이 일치해 기존 배치를 원장에 등록하고 실패한 검사를 재실행했다. [근거](intake/pr10579-body-overflow-baseline.json).

평가결과서의 기존 HWP5 레코드 재생성에서 빈 구역 확장 영역은 10바이트 기본값을 공급한다. 새 원본을 동일한 CLI 편집·재저장 경로에서 비교한 결과 두 필드의 값과 건수가 기준과 후보에서 같았다. [IR 정규화 기록](intake/pr10579-ir-normalization.json).

## 보호문서

Native 24종 2,632쪽·fresh WASM 24종 2,632쪽을 검증했다. 정본과 같은 입력·Print·글꼴 공급에서 하락·누락은 0쪽이다. 농업직업교육 보고서 196쪽만 Native 99.73→99.74%, WASM 99.74→99.75%로 상승하여 두 값을 정본에 반영했다. [전쪽 검증과 실행 신원](protected-validation.json) · [정본 갱신 영수증](../visual-protected-baseline/updates/issues-oldest-batch13-20261221.json).

196쪽 전쪽 실행 PNG에서 생성한 시각 증적은 [Native review](protected/native/agri-vocational/review-196.png) · [overlay](protected/native/agri-vocational/overlay-196.png), [WASM review](protected/wasm/agri-vocational/review-196.png) · [overlay](protected/wasm/agri-vocational/overlay-196.png)에 보관한다.
