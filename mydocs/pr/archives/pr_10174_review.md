# PR #10174 셀프 리뷰

2026년 12월 11일 KST · 검토자 `edwardkim` · [PR #10174](https://github.com/edwardkim/rhwp/pull/10174) · [이슈 #10041](https://github.com/edwardkim/rhwp/issues/10041)

## 판정과 적용 범위

코드 후보 `da75b885c53a7639ddfbf0701e9cc6b2084f2903`을 일반 병합 대상으로 수용했다. 파일 메뉴로 연 일반 Studio에서는 조합 중 편집한 문단에 필요한 글자 폭과 글꼴을 재사용한다. 환경 설정에서 부분 조판을 켜면 워커가 현재 쪽과 다음 쪽을 먼저 확정한다. 본문·표 소속, 가용 높이, 이어받기 순서는 동기 조판의 결과를 공유한다. 최초로 공개한 쪽과 문서 전체를 조판한 뒤의 쪽을 분리해 확인했다. 저장 시 앞쪽의 편집과 마지막 쪽의 내용이 모두 보존됐다. [구현 계획](../../plans/task_m100_10041_impl.md) · [실행 보고서](../../report/task_m100_10041_report.md) · [쪽별 소속 검증](../../report/assets/issue10041/viewport-page-parity.tsv)

383쪽 편람의 일반 편집기에서 `가나다라마바사아자차`를 빠르게 입력했다. 마지막 키부터 확정 표시까지 Windows 11 Chrome에서 15.370초에서 45~56ms로 줄었다. Linux 반복 측정은 6~23ms였다. Windows에서 DOM 입력부터 표시까지의 p95는 53~58ms였으며 물리 키보드와 모니터를 사용한 지연은 별도 검증이 필요하다. 50ms 목표를 추적하기 위해 #10041을 열어 둔다. 부분 조판의 셀·글상자 편집은 전체 편집기로 전환하며 보조 워커의 기본 수는 0개다. [프레임별 측정과 저장·재열기](../../working/task-10041/standard-editor-typing.md)

## 검토에서 수정한 부분

- 한글 조합 중 다른 위치를 클릭하면 확정 글자가 중복될 수 있었다. 원래 앵커에서 조합을 끝낸 뒤 새 캐럿으로 이동하도록 고쳤다. Chrome에서 다음 입력·취소, 두 번의 실행 취소와 HWPX 저장·재열기를 확인했다. [브라우저 회귀](../../../rhwp-studio/e2e/viewport-document-replacement.test.mjs)
- 첫 Render Diff는 재선택 메서드의 인자 없는 호출 문구를 검사하다 비교 전에 실패했다. 새 검사에서는 가상 시계로 타이머를 구동해 마지막 편집의 쪽·문단에서 300ms 뒤 한 번 재선택하는지 확인한다. 타이머 취소를 뺀 대조군이 실패했고 해당 단계와 편집 갱신 집중 검사 15건이 통과했다. 로컬 Canvas 3건과 직접 PDF 3건도 통과했다. [최초 실패](https://github.com/edwardkim/rhwp/actions/runs/48581431508/job/149276237139) · [보정 커밋](https://github.com/edwardkim/rhwp/commit/da75b885c53a7639ddfbf0701e9cc6b2084f2903)

## 인쇄 대조와 기존 차이

원본 31종을 중복 없이 각 2,892쪽씩 새로 Native Skia와 브라우저 WASM으로 출력했다. 제출 기준 `3e53eba9f0`과 전쪽의 점수·PNG가 같았고 누락은 0쪽이었다. 9개 목표 문서에서 그림 문서 2쪽의 그림·캡션과 표 각주 문서 1쪽의 하단 괘선을 직접 판독했다. 독립 인쇄에 대한 점수는 각각 Native/WASM 97.90/97.89%, 97.35/97.31%였다. 이 두 쪽만 이번 PR의 98% 판정에서 한정 수용했다. [전쪽 원본 TSV와 비교 그림](../../report/assets/issue10041/submission/README.md) · [측정 절차](../../manual/verification/visual_sweep_guide.md)

보호 대상 5,264행에서 공식 하한보다 낮았던 기존 621행을 보존했다. 농업직업교육 보고서는 지정한 `MG.TTF`를 확보하지 못해 동일 로컬 대체 글꼴로 기준과 후보를 비교했다. 정본 글꼴을 공급한 23종과 이 대체 글꼴 진단을 구분해 기록했다. [공급 글꼴과 쪽별 결과](../../report/assets/issue10041/README.md)

## 검토 중 병합된 변경

- #10167·#10171 병합 뒤 `73043fd022`에서 두 문서 전 13쪽을 독립 빌드한 기준 및 병합 예상 Native/WASM으로 재출력했다. 두 경로 모두 기존 PNG와 점수가 전쪽 일치했다. 검증 문서 안의 HWPX 표 505개는 모두 #10167의 행 수 보정 범위 밖이었다. #10167 자체 표본은 부분 조판에서 52쪽 전체의 문단·표 소속을 보존했다. [Native 13쪽](../../report/assets/issue10041/submission/latest-devel/native.tsv) · [WASM 13쪽](../../report/assets/issue10041/submission/latest-devel/wasm.tsv) · [표 조사](../../report/assets/issue10041/submission/latest-devel/table-inventory.tsv)
- #10168 병합 뒤 `ab3b4ce541`에서 원본 31종의 실제 글자 모양 4,335개를 확인했다. 모두 유효 범위였고 위 13쪽의 동기·부분 조판 SVG는 변경 전후 바이트 단위로 같았다. 범위 밖 값을 포함한 #10168 자체 표본은 병합 예상 소스에서 정식 회귀를 통과했다. 부분 조판, 10음절 입력, 저장·재열기에서도 29쪽 전부 동기 조판과 소속이 같았다. [서식 전수 확인](../../report/assets/issue10041/submission/latest-devel/char-style-inventory.tsv) · [13쪽 SVG 대조](../../report/assets/issue10041/submission/latest-devel/page-svg.tsv)

## 검사와 병합 조건

최소 글꼴 환경에서 Rust 전체 회귀 14,881건, CI와 같은 Native Skia 4,073건(라이브러리 3,854건·통합 모듈 21개 219건), Studio 2,908건이 통과했다. 기존 제외는 각각 45·12·2건이었다. Rust 형식 검사, 세 Clippy 경로, workspace 빌드, Studio 타입·배포 빌드, CI 정책 340건과 workflow 계약 281건도 통과했다. 공통 문서 4종은 Native·WASM 각각 4쪽을 확인했다. [공통 검사 증적](../../report/assets/issue10041/submission/contributor/README.md)

정확한 코드 후보의 CI 실행은 모두 첫 시도에서 성공했다. 변경 영향 정책의 최종 감사도 같은 SHA에서 성공했다. 아래 링크는 코드 후보의 실행 기록이다.

| 검사 | 결과 |
| --- | --- |
| CI 및 필수 Build & Test | [CI 성공](https://github.com/edwardkim/rhwp/actions/runs/48588653285) · [필수 집계 성공](https://github.com/edwardkim/rhwp/actions/runs/48588653285/job/149328082893) |
| Render Diff 및 인쇄 영수증 | [Canvas·CanvasKit·PDF 검사 성공](https://github.com/edwardkim/rhwp/actions/runs/48588653012) · [인쇄 영수증 성공](https://github.com/edwardkim/rhwp/actions/runs/48588653240) |
| CodeQL 및 변경 영향 정책 | [보안 분석 성공](https://github.com/edwardkim/rhwp/actions/runs/48588653210) · [정책 감사 성공](https://github.com/edwardkim/rhwp/actions/runs/48596605621) |
| Adapter 및 Proptest | [Adapter 성공](https://github.com/edwardkim/rhwp/actions/runs/48588653083) · [Proptest 성공](https://github.com/edwardkim/rhwp/actions/runs/48588653255) |

이 기록과 오늘 할 일, 최신 기준과 비교한 TSV를 포함하는 검토 커밋에는 별도의 필수 검사가 적용된다. 해당 커밋에서 재사용한 코드 SHA와 실제 판정, 최신 기준과의 병합 가능 여부는 PR의 공개 셀프 리뷰에 기록한다.
