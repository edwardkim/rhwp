# PR #9850 통합 리뷰

**수용.** hyunmyungJaneLee의 [#9631](https://github.com/edwardkim/rhwp/pull/9631)과 [#9632](https://github.com/edwardkim/rhwp/pull/9632)의 작성자 이력 및 메인테이너 보정을 함께 검토했다. 인라인 표 뒤 공백과 쪽 끝 표 행을 한컴 Print의 페이지에 복원했고, 특별 보호 4,046행에서 고정 devel `a6f8fafae37c` 대비 추가 하락은 0행이다.

## 코드 및 실행 기준

| 구분 | SHA |
| --- | --- |
| 원 PR #9631 / #9632 | `e04995fe1e922ccf29e0deed3b56b37e8726fbbb` / `caafbceb146bc3595d295c46e2aa9b165266e71b` |
| 통합 PR 코드·원 리뷰 포함 head | `7dffd13bd3a56b758d2390c8567e1b80a69f3dbd` |
| 실측 devel (#9773·#9847·#9855 반영) | `a6f8fafae37c3287c93eb126db7e9112890b34aa` |
| 최신 통합 PR head 및 Mac 검증 커밋 | `5c1efd730583a2d873363357ec3b4a315be74aa3` |
| 최종 통합 Git tree | `33701e0bebac55f3607f1f407d990d3fccc4dd04` |
| 통합 Native / fresh WASM SHA-256 | `1cd325e0a52e858d57da87806094256b82bf8a2ea3a3a553fd439f4a5b545d81` / `96bf7bd0b8cb4a85d291f67e9da605c458352695ca573c24d228af3f5a29693d` |
| devel Native / fresh WASM SHA-256 | `978a6d1b47044c4b8b701cafadeb6d16f22e8cd461daba531b00c673f22dc556` / `161885cabeb5a1cc34ce9e45cde82412df93604a63fcb52e30de1372e87215d1` |

## 사용자 경로 및 독립 Print 대조

- #9423의 두 표와 후행 공백은 devel WASM에서 1쪽이었고 통합에서 한컴 2020 Print와 같은 2쪽, 전쪽 100.00%였다. 합성한 무접두·선행 공백·선행 문자 세 문서와 #8574의 기존 한 공백 반대 대조군도 확인했다.
- #9440 단 정의 문단의 첫 쪽은 devel WASM 79.40%에서 99.99%로, 큰 셀과 마지막 행 사례는 92.66%에서 99.99%로 개선됐다. 해당 두 PNG는 동일 조건으로 측정한 원 #9632 head와 각각 SHA-256이 일치한다. 독립 Print에서 남는 차이는 각각 1픽셀과 3픽셀이다. 중첩 표 하단 괘선 대조군은 두 백엔드에서 전 2쪽 100.00%다.
- 실제 Studio에서 다운로드한 WASM 해시를 확인하고 파일 열기 10건의 쪽수·내용 소속·표 및 후속 문단 배치를 확인했다. 대표 두 문서의 Native와 WASM review·overlay에서 표 끝 괘선, 다음 행 및 후속 문단을 판독했다. [대상별 전쪽 점수와 PNG 해시](../assets/pr_9850/target-pages.tsv)
- 한컴 원본·버전별 독립 Print 경로 및 보정 전후 증거는 [#9631 리뷰](pr_9631_review.md), [#9632 리뷰](pr_9632_review.md), [통합 보정 기록](pr_9850_review_impl.md)에 남아 있다.

## 보호 하한과 CI

23문서를 96 DPI, 2px raw 실루엣으로 고정 devel `a6f8fafae37c`와 통합 트리 `33701e0bebac`에서 각각 Native 2,023쪽·fresh WASM 2,023쪽 측정했다. 공급 기록 1,677행에서 서로 다른 경로·해시 315쌍을 검증했다. 모든 페이지에서 두 트리의 점수와 PNG 해시가 같고, 독립 Print PNG 해시도 보관 정본과 행별로 대조했다. #9847 직전 검증 세대와 비교하면 PNG가 달라진 행은 9개이며, 모두 현 devel과 후보의 출력은 동일했다. #9773 규칙에 따라 동일 조건 devel과 PNG까지 같은 Native 215행·WASM 6행에 환경별 리뷰 하한을 적용했다. 기존 222행 중 Native 중첩 표 8쪽은 HANDotum.ttf와 HANDotumB.ttf 설치 후 devel과 후보 모두 공식 98.35%로 복구됐다. 현재 공급에서 해당 문서 Native 전 17쪽을 다시 측정해 이 문서의 결과만 교체했다. U+2027 일반·굵은 폴백의 실선택은 HCR Dotum, source=system이며 8쪽 정본과 RGB 차이는 0픽셀이다. 다른 문서의 하한 판정은 각각 기록된 공급과 직접 대조한 값이다. 새 하한 미달은 0행이며 하한·공급 매니페스트를 수정하지 않았다. [최신 devel·통합 후보 전쪽 점수 및 PNG 해시](../assets/pr_9850/protected-pages.tsv)

로컬 Rust nextest 14,474건 통과, 45건 제외. nextest가 종료 시 열린 출력 핸들을 표시한 #6806 검사 하나는 단독 재실행에서 1건 통과하고 같은 표시는 재현되지 않았다. fmt·Native 및 WASM Clippy·workspace 빌드·all-targets Clippy를 통과했다. 검증 중 추가된 devel `7c8a1da81c44`의 #9848은 CLI 셀 편집·도움말·전용 검사와 문서 변경이다. 두 PR의 조판·Native Skia·WASM·Print 경로에 변경이 없음을 파일별로 대조했다. 직전 기준 `bf6a2bea11d2`에서 기능이 다른 CLI가 섞였던 6건도 원인을 분리했고, 해당 기준의 전체 재검사도 14,465건 통과했다.

이전 코드 head `7dffd13bd3a5`의 GitHub Full CI가 성공했다. 새 head에서 trusted preflight는 이전 녹색 head와 current-base merge tree를 확인해 재사용했고, 최신 CI Impact Policy가 성공했다. [최신 CI](https://github.com/edwardkim/rhwp/actions/runs/47300295216) · [최신 Render Diff preflight](https://github.com/edwardkim/rhwp/actions/runs/47300295193)

Canvas 3/3쪽과 직접 PDF 3/3쪽 게이트 통과, CanvasKit readiness 8/8 통과, 브라우저 호환 PDF 비교는 참고 경고 4/4쪽이다. 이 수치는 이전 Full CI의 증거다. 최신 코드의 시각 판정은 별도 Mac 측정에 근거한다. [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/47291237784) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/47291237735)

작업지시자가 승인한 기존 222행 중 1행이 복구되어, 실제 예외는 221행이다. 기록 head의 CI 및 mergeable을 다시 확인한 뒤 통합 병합하고, 원 PR은 통합 링크를 남겨 종료한다.
