# PR #10538 표 크기 조절 셀프 리뷰

2026-12-19 · 검토자 edwardkim · [수용 PR #10538](https://github.com/edwardkim/rhwp/pull/10538) · [원 PR #10518](https://github.com/edwardkim/rhwp/pull/10518) · [이슈 #10403](https://github.com/edwardkim/rhwp/issues/10403)

## 검토 결과

**메인테이너 보완본 수용.** anthem82 님의 원 커밋 `fbb25bffb75839e6bbf6b1e305fcb1c642908317`을 이력에 보존했다. 원안에서 보호된 표가 바뀌고 가로 조절만으로 병합 셀 높이가 늘어나는 두 경우를 재현하고 수정했다. [원안 검토](pr_10518_review.md) · [보완 계획](pr_10518_review_impl.md) · [실행 기록](../assets/pr10518/corrected/final/README.md)

- 엔진 `fd630cf5c0`의 `scale_table_by_path_native`는 경로 끝에 있는 표의 크기 보호 속성을 재측정 전에 확인한다. 너비와 높이 중 바뀌는 축에만 비례 계산을 적용한다. 가로로 늘린 M의 너비는 31406에서 35906 HWPUNIT로 변했고 높이는 11383, 첫 행 두 셀의 높이는 각각 2550으로 유지됐다.
- Studio `40500ff670`은 보호된 손잡이를 끌어도 크기 조절과 이동을 시작하지 않는다. 손잡이를 원위치에 놓으면 실행 취소 이력이 생기지 않는다. `5775d9adb7`의 재열기 검사를 포함해 중첩 표, 축 제한, 취소, 실행 취소 및 두 형식 반복 저장을 확인했다. 저장 레코드 배치는 유지했다.
- [독립 한컴 Print 영수증](../assets/pr10518/corrected/mcp-print-references.json) 44건, 46쪽 모두 Native와 브라우저 WASM에서 100.00%였다. [보호 설정과 병합 표 확대 비교](../assets/pr10518/corrected/compare-crops.png)에서 뒤 문단, 첫 셀의 두 줄과 아래 괘선도 확인했다. 한컴 2022 저장본 12개의 표 19개에서 셀 폭·높이 차이는 최대 2 HWPUNIT였다.

## 제출 커밋과 CI

제품 `4f8bbbcc36318bf2ebfc228bb8bec4207bd72e0b`은 `c502cd8ed5dcdd1ab245555a6c0521add717dcc5`를 포함한다. 최소 글꼴 환경에서 전체 Rust 회귀 15,560건 통과·43건 건너뜀, Native Skia 4,077건과 관련 라이브러리 182건, Studio 3,001건이 통과했다. 포맷·Clippy·워크스페이스 빌드·타입 검사·배포 빌드와 Studio E2E도 통과했다.

검증 자료만 더한 제출 커밋 `7c0f176c829adfcad77701c783751373c94167f4`의 검사 40개 중 34개 성공, 6개 생략, 실패 0개를 확인했다. [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/50476217308/job/155755670793) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50476217319) · [인쇄 영수증](https://github.com/edwardkim/rhwp/actions/runs/50476217222) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/50476217335) · [Adapter](https://github.com/edwardkim/rhwp/actions/runs/50476217320) · [Proptest](https://github.com/edwardkim/rhwp/actions/runs/50476217284). [최초 정책 실행](https://github.com/edwardkim/rhwp/actions/runs/50476217248)은 작업 시작 전에 실패했다. 같은 제출 커밋에 [후속 CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50478701637)가 성공으로 기록됐다.

## #10536 반영 후 병합 검증

최신 `devel` `b30feff5b3c7ffaef22ae8ac99fffd17171d5a76`과 제품을 `git merge-tree --write-tree`로 병합했다. 트리 `51466a7e501452cb5d20696e1fe6e7cd50e95be2`의 로컬 검증 커밋은 `cf096ff2647667bed2f1b8d51877f0b81e73f5e4`이다. 제출 커밋과의 병합 결과도 `mydocs` 밖의 파일이 모두 같았다.

- 행 추가·삭제와 손잡이 크기 조절은 표 경로 코드를 공유한다. 키보드의 붙여넣기와 조절 취소도 같은 파일에 있다. 병합본에서 Rust 12개 모듈 76건과 Studio 3,001건, 타입 검사와 배포 빌드가 통과했다. 두 빌드에서 #7943의 표 셀 붙여넣기와 #7623의 CanvasKit 기호 선택을 실제 Chrome으로 재검증했다.
- 브라우저에서 검증 문서를 연속으로 여는 중 9번째 탐색이 두 번 시간 초과돼 새 브라우저 두 묶음으로 나눠 실행했다. API 21건과 손잡이 조작 15건이 통과했고 저장한 HWPX 6개는 인쇄 입력과 바이트가 같았다. 아래 손잡이를 40px 움직이는 사례도 확대율 100%에서 높이 11051 → 14051 → 실행 취소 후 11051 HWPUNIT를 재확인했다.
- 두 소스를 각각 Native Skia와 `wasm-pack 0.15.2` 최적화 WASM으로 빌드했다. 같은 원본·독립 한컴 Print·글꼴 순서·조판 세대·96dpi·색상 보정 전 2px 실루엣으로 `scripts/visual_sweep.py --silhouette-only`를 실행했다. 손잡이 46쪽은 두 출력 모두 전쪽 100.00%였다. 기존 대조 문서 39쪽에서도 두 소스의 PNG와 점수 차이는 없었다.

## 보호 검증과 글꼴 대조

[제출 전 전쪽 측정](../assets/pr10518/corrected/final/all-pages.tsv) · [원본 TSV 색인](../assets/pr10518/corrected/final/raw-index.tsv) · [#10536의 하한 변경 4건](https://github.com/edwardkim/rhwp/blob/b30feff5b3c7ffaef22ae8ac99fffd17171d5a76/mydocs/pr/assets/visual-protected-baseline/updates/integration-20261219-10519-10532.json)

#10536 반영 후 두 소스에서 24종, Native·브라우저 각 2,632쪽의 점수와 PNG가 전부 일치했다. 누락과 새 하락은 0건이다. `scripts.visual_sweep_review`의 공식값 비교 결과는 `re_review_required`다. 하한보다 낮은 641쪽(Native 431, WASM 210)의 사유는 모두 `below_protected_display`였다. 제출 시 수용한 640쪽은 같은 문서·출력·쪽에 남았다. 새로 집계된 Native 379쪽도 측정값은 그대로였고 하한이 99.70%에서 100.00%로 올랐다.

- [제출 전 쪽별 표](../assets/pr10518/corrected/final/all-pages.tsv)의 측정값과 달라진 곳은 아래 표의 WASM 두 쪽이다. 239쪽은 99.34%에서 99.95%, 379쪽은 99.66%에서 99.95%가 됐다. 이전 기준과 새 기준 사이에서 PNG가 달라진 211개는 각각 새 기준과 병합본을 직접 대조했다.
- 정본 `final.tsv`의 SHA-256은 `10130670f3ef2b4624d0bf7c8aa5418eac949a90f52f554fa71f14b1e2da36eb`이다. 이번 두 빌드의 보호 문서와 대조군 전체 5,434행 비교표 SHA-256은 `2bc6a43c93780ae6eb7f00a893d60bd7e9422aee0aea0687f060015ce6779129`이다. 병합본의 Native 실행 파일은 `51b9fdb92050bc36…`, WASM은 `c112dcf3952d6f57…`이다.
- [글꼴 공급 조건 96개](../assets/pr10518/corrected/font-conditions.tsv)와 [대표 쪽 글꼴 관측 48개](../assets/pr10518/corrected/font-probes.tsv)는 제출 전 기록과 파일 단위로 일치했다. Native 11종에는 공식 환경과의 차이가 남아 있다. 대표 관측 중 26개는 완전한 선택 기록을 얻지 못해 개별 글리프 선택을 확정하지 않았다. 이와 별도로 379쪽에서 전쪽 실행의 PNG와 독립 PDF를 재현하고 Native의 공급 파일 52개와 대체 요청 2개, WASM의 공급 파일 53개와 등록 정보 29개, 숫자 `2`의 실제 선택이 각 경로에서 두 빌드 간 일치함을 확인했다.

농업직업교육 보고서에는 두 빌드 모두 지정된 `MG.TTF` 대신 기존 검증용 `MunhwaGothicStd-Regular.otf`(`2a21cc8f…`)를 썼다. 다음 표는 상향된 쪽의 전쪽 실행 결과다.

| 쪽 | 출력 | 새 정본 | 최신 devel | 병합본 | 두 빌드의 PNG SHA-256 앞 16자리 |
| ---: | --- | ---: | ---: | ---: | --- |
| 239 | Native | 99.95% | 100.00% | 100.00% | `e3fe1489647ceef1` |
| 239 | WASM | 99.95% | 99.95% | 99.95% | `f97074c1d8db58f0` |
| 379 | Native | 100.00% | 99.94% | 99.94% | `50953f5ac0630eed` |
| 379 | WASM | 100.00% | 99.95% | 99.95% | `5ceee2705578e874` |

379쪽 표의 `2.139*`에 한컴 PDF가 사용한 글꼴은 `TimesNewRomanPSMT`다. 두 Native 실행 모두 `Times New Roman` 요청에 `Haansoft Batang`을 골랐다. 별도의 `--page 379` 대조에서 `times.ttf`(SHA-256 `0bf1b21b27b370039b60eca23d532c3fe3fb308750d8f13816db70a6cb666804`)만 추가하니 두 빌드에서 해당 대체가 사라지고 100.00%가 됐다. PNG도 `24d41400e7d020c2…`로 같았다. 브라우저도 두 빌드에서 각각 99.95% → 100.00%로 바뀌었고, Times New Roman을 추가한 PNG도 `8cc461bfeba57c1f…`로 같았다.

[글꼴 환경별 리뷰 하한](../../manual/verification/visual_verification_governance.md#정본-보호-tsv의-공식-표시값-보존)에 따라 379쪽의 Native 하한은 고정한 `devel` 실측 99.94%를 적용했다. 추가 글꼴로 확인한 값은 원인 진단에만 사용했다. 기존에 수용한 보고서 대체 글꼴은 공식 목록에 없어, 379쪽의 별도 글꼴 관측을 연결한 자동 검사는 `Missing approved program for MG.TTF`로 `unverified`였다. 이 문서의 수동 대조 결과와 자동 판정을 구분했다. 전쪽 측정값, 정본 TSV, 글꼴 허용 목록은 변경하지 않았다.

## 병합 결과

[최종 CI](https://github.com/edwardkim/rhwp/actions/runs/50489103155/job/155787805125)와 [정책 검사](https://github.com/edwardkim/rhwp/actions/runs/50489209926)에서 문서만 추가한 `b39dd63111`의 검사 13건이 성공하고 24건이 생략됐다. [#10538](https://github.com/edwardkim/rhwp/pull/10538)을 [`11a7422a49`](https://github.com/edwardkim/rhwp/commit/11a7422a49fb81b328bb68c41501e167b6873a07)로 일반 병합했다. 원 PR [#10518](https://github.com/edwardkim/rhwp/pull/10518)은 병합됐고 [#10403](https://github.com/edwardkim/rhwp/issues/10403#issuecomment-7867324303)은 완료로 자동 종료됐다.

병합 SHA에 대한 [nextest 시간 자료 게시](https://github.com/edwardkim/rhwp/actions/runs/50489359487/job/155788374995)에서 `published=true`와 자료 커밋 `8e98751cf347cf3e24e9c8a97ec38a3f0b0ecef2`를 확인했다. [병합본의 5,434행 대조표](../assets/pr10518/corrected/merged/all-pages.tsv) · [원본 색인](../assets/pr10518/corrected/merged/raw-index.tsv) · [379쪽 글꼴 대조](../assets/pr10518/corrected/merged/p379.tsv)
