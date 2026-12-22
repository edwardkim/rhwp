# [PR #10661](https://github.com/edwardkim/rhwp/pull/10661) 셀프 리뷰 — 문자표와 글머리표 기호의 측정·출력

2026-12-22 KST · [이슈 #7153](https://github.com/edwardkim/rhwp/issues/7153) · [구현 보고서](../../report/task_m100_7153_report.md) · [전쪽 측정과 이미지](../../report/assets/issue7153/README.md)

## 판정

일반 병합에 동의한다. 제출 커밋 `ccc98003fdc58ec59104d7d42011a0f2cb758461`의 검증을 마쳤다. 이 검토 기록을 추가한 커밋에서 필수 검사와 실제 CI 재사용 판정을 다시 확인하고 최신 devel과의 병합을 검증한 뒤 병합한다.

## 원인과 반례

- 한컴 2020 편집 화면에서 원의 상대 크기와 형태를 관찰했다. 독립 인쇄 PDF에서 기호별 전진 폭과 기준선 상대 윤곽을 따로 확인했다. PDF의 Wingdings-Regular 표시는 편집기가 내부에서 사용하는 글꼴을 확정할 근거가 되지 않는다.
- U+F09E와 U+F0A0은 글리프 상자와 전진 폭(641/2048 em)이 같지만 원과 네모로 다르다. `implicit_symbol`에서 원문으로 기호를 정하고 본문과 사용자 정의 글머리표가 그 결과를 사용한다. 표시 문자열에 가운뎃점이 있거나 한양 옛한글이 여러 자모로 확장돼도 원문과 표시 인덱스의 대응을 지킨다. CanvasKit은 `symbolInk`의 위치와 장평을 따라 그린다. 일반 유니코드 원과 HWP 3 문자 해석을 구분했다.
- 글꼴을 공급하기 전후로 SVG·Canvas2D·CanvasKit의 해당 기호 결과가 각 경로에서 같았다. 일반 U+26AB는 여전히 글꼴에 따라 달라진다. 원형은 측정한 윤곽 상자에 맞춘 타원이다. 글꼴 프로그램은 추가하지 않았다.
- `pr-1674.hwpx`에서 같은 문단의 두 번째 표를 다음 쪽으로 보낼 때 첫 표 뒤에 남아야 할 30.45px 높이의 앵커 줄이 사라졌다. 다음 저장 줄이 해당 높이를 확인해 주는 미편집 HWPX에 기존 HWP 5의 `stored_host_line_advance` 판정을 적용했다. 이월한 표를 다시 배치할 때 중복 계산하지 않는다. 편집 중인 문단, 저장 줄이 불연속인 입력, HWP 대조군을 구분했다. 3쪽 후속 제목의 시작점은 한컴 484.7px, 수정본 484.8px였으며 다음 표와 4쪽의 순서를 확인했다.

## 로컬 검증

기준 `11cf24faa93b3f8b7ef897f5e5157afb69c86f7d`과 제품 소스 `cbea59819343de0e217e3df5c034aa6af4cd8d51`을 별도로 빌드했다.

- [목표·대조군](../assets/issue_7153_symbols/README.md) 11종은 Native와 새 최적화 WASM에서 각각 114쪽 중 6쪽이 개선되고 108쪽은 점수를 유지했다. 최저 98.06%이며 누락은 없었다. 공개 문자표는 94.02%·93.99%에서 모두 100.00%로, 두 표가 있는 HWPX 3쪽은 80.70%·80.95%에서 99.69%·99.70%로 개선됐다.
- 브라우저 편집·재열기 20단계와 HWP·HWPX 각 2회 저장을 확인했다. 독립 편집본 대비 [재인쇄 비교](../../report/assets/issue7153/roundtrip.tsv)에서 96·288 DPI 모두 차이가 0픽셀이었다. HWP 재인쇄 시에는 스크립트를 비활성화했다.
- [정본·기준·후보 5,264행](../../report/assets/issue7153/protection.tsv)의 점수는 기준과 모두 같았다. 역사적 하한 미달 641행(Native 431, WASM 210)은 기준과 PNG까지 같아 [환경별 리뷰 하한](../../manual/verification/visual_verification_governance.md)을 적용했다. 농업직업교육 보고서에는 양쪽 모두 MunhwaGothicStd-Regular.otf를 공급했다. PNG가 달라진 20행은 모두 하한을 충족했고 기호 영역을 판독했다. 정본은 유지했다.
- Rust 15,857건, Native Skia 4,259건, Studio 3,013건이 통과했다. Rust와 Native의 기본 제외는 각각 43건과 11건이다. Rust 서식·Clippy·워크스페이스 빌드, 웹·Node WASM, TypeScript·Studio 빌드, 회귀 수집·개수 정책 및 인쇄 영수증 검사를 통과했다.

## 최신 devel과의 통합 확인

[PR #10658](https://github.com/edwardkim/rhwp/pull/10658)이 들어온 `81ce56b35c60a60342f252e3812b85e30d26595e`와 제출 커밋의 병합 트리는 `3de23ab28cf49a7d1f40b2259c9ce4c09c36d679`다. 이 트리와 제품 코드가 같은 별도 작업 공간에서 새 Native와 최적화된 웹 WASM을 빌드했다. [추가 대조 112행](../assets/issue_7153_symbols/combined/supplement.tsv)은 한컴 2020 인쇄, 96 DPI, 조판 세대 2022, 색상 경계 보정 전 2px 실루엣이다.

| 문서 | 각 경로 쪽수 | Native 최저 | WASM 최저 | 확인 결과 |
|---|---:|---:|---:|---|
| symbol-styles.hwpx | 1 | 100.00% | 100.00% | 양쪽 모두 제출 후보와 PNG 동일 |
| pr-1674.hwpx | 35 | 98.52% | 98.35% | 양쪽 모두 전쪽 PNG 동일 |
| exam_kor.hwp | 20 | 99.51% | 99.52% | 17쪽 99.71%·99.71%, 18쪽 99.57%·99.58% |

[예시 기호 #10657](https://github.com/edwardkim/rhwp/issues/10657)의 18개 글꼴을 같은 순서로 명시 공급했다. 17쪽 두 곳과 18쪽 한 곳에서 둥근 네모 안의 ‘예’가 보인다. 원문 U+F00DA는 작은 삼각형과 구별된다. 해당 수정은 #10658에 귀속된다. 병합 예상본에서 이 기호 회귀 2건과 이번 회귀 5건도 모두 통과했다.

![위부터 한컴 인쇄, Native, 브라우저 WASM 순서로 본 세 기호](../assets/issue_7153_symbols/combined/examples.png)

## 코드 커밋의 GitHub Actions

[CI](https://github.com/edwardkim/rhwp/actions/runs/51064061737), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51064061554), [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/51064061516), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/51064061761), [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/51064061640), [인쇄 영수증](https://github.com/edwardkim/rhwp/actions/runs/51064061646)이 성공했다. [초기 정책 실행](https://github.com/edwardkim/rhwp/actions/runs/51064061323)은 작업 생성 전 시작에 실패했다. 동일한 제출 커밋과 위 devel 기준에 대한 [최종 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/51069460461)는 전체 검사 모드로 성공했다.

## 병합 후 처리

병합 SHA와 devel 반영, 실행 시간 자료 게시 상태를 확인한다. [하위 이슈 #10629](https://github.com/edwardkim/rhwp/issues/10629)는 [혼용 검색·치환](https://github.com/edwardkim/rhwp/pull/10632)과 [Chrome 입력란 표시](https://github.com/edwardkim/rhwp/pull/10648)가 반영됐고 완료 상태다. 부모 이슈에는 원문 보존, 화면·인쇄 근거의 한계와 공개 대조 자료를 남겨 종료를 확인한다.

## Merge 후 contributor PR comment 계획

메인테이너가 작성한 PR이다. 병합 커밋에 고정한 공개 문자표 1쪽과 pr-1674.hwpx 3쪽의 Native·WASM 대조 그림과 오버레이를 위 수치와 함께 원 이슈에 연결한다. 비공개 원본과 글꼴 파일은 게시하지 않는다.
