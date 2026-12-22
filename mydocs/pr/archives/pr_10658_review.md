# PR #10658 리뷰 — 19차 오래된 이슈 10건 개선 및 원 PR 3건 통합

## 최종 판정

**승인.** 코드 head `b0b0e7d7eb1296b9854f97fcfa83abc33bcfb5c0`의 로컬 검증과 GitHub Actions 성공을 확인했다. 이 문서만 포함한 trailing head의 required check·병합 가능 상태 확인 후 병합한다.

## 접수 정보

- [통합 PR #10658](https://github.com/edwardkim/rhwp/pull/10658), jangster77, `devel`, 기준 `11cf24faa93b3f8b7ef897f5e5157afb69c86f7d`. 통합 PR의 owner 리뷰어를 요청하지 않았다.
- [원 PR #10651](pr_10651_review.md) 승인, [#10653](pr_10653_review.md) 승인, [#10655](pr_10655_review.md) 메인터너 보정 후 수용 가능. 개별 문서에 원 head와 적용 SHA, 독립 Print 및 판정을 각각 기록했다. #10656 이후 새 원 PR은 다음 배치.
- 역할 collaborator self-merge 및 원 PR 체리픽 검토. 통합 code head CI 후 review·오늘할일 trailing 경로 적용.

## 변경 및 검토 범위

[10개 이슈 개별 분석 및 입증 자료](../assets/issues-oldest-batch19-20261222/README.md). 원 기여의 표 위치·EMF·특수 빈칸·단축키 변경 위에 실제 재현을 확인한 문제를 각각 보정했다. #10454·#9695·#10122·#8018·#7881·#10120·#10657과 원 PR 관련 #10647·#10654는 종료 대상이다. #8832·#8992·#8466은 원 제보 전체의 추가 근거가 필요하여 확인된 부분 개선을 게시하고 유지한다. #8992의 7개 주요 경계는 수정했으나 표 안 `MovePage*`, 누름틀 안 자동 번호, 표 캡션, 블록 없는 조정 등 원문 추가 반례와 2022 오라클 대조 범위가 남아 있다.

조판 원칙 검토는 저장된 글꼴 슬롯·수식 결합·표 소유·줄 경계·원본 기호 프로그램에 근거하여 공통 구현을 수정하고 각 정상 대조군과 원문 저장·재열기 계약을 확인했다. 각 이슈의 원인과 대응 PDF 출처를 개별 문서에 기록했다. 보호 기준을 낮추거나 변경하지 않았다.

## 검증 결과

- 로컬 전체 nextest 15,868건 실행, 15,867건 성공 및 #2724 분류 1건 실패. 실제 무효화 위임을 확인한 뒤 `b9b0e156b2`에서 검사 분류만 보완, 해당 5건과 #10120 두 건 모두 재실행 통과. 제품 소스 동일에 근거해 기존 실행 결과 재사용. [실행 영수증](../assets/issues-oldest-batch19-20261222/full-nextest-receipt.json).
- Native Skia 라이브러리 및 CI 지정 21개 통합 모듈 통과. Rust format, native·WASM Clippy, workspace build·all-target Clippy, manifest·unit-tier 통과. 로컬 Mac fresh WASM은 `wasm-pack --target web --out-dir pkg --no-opt`로 검증했으며 CI에서는 최적화 WASM/Frontend package도 성공했다.
- Studio 3,031건 pass·2 skip, TypeScript/Vite build. 실제 Chrome HwpCtrl 24항목, 특수 빈칸 50항목, 단축키 20항목 성공. Node HwpCtrl 34건, npm pack dry-run 성공.
- 공식 보호 24종×Native 2,632쪽, WASM 2,632쪽 전부 확인. 최저 98.81% / 98.82%, 정본 대비 하락·상승 및 누락 0쪽. [전쪽 TSV](../assets/issues-oldest-batch19-20261222/protected-pages.tsv) · [검증 기록](../assets/issues-oldest-batch19-20261222/protected-validation.json).
- 원 PR #10651 동일 Mac의 직접 인쇄 기준 5개 문서 12쪽씩 최저 99.06%/99.06%. 원 제출 99.07%와 차이는 동일 환경의 devel·후보 PNG가 같은 것을 확인했다. #10653 공개 99.02%/99.05%, 실제 원본 100.00%/100.00%. [원 PR #10651 대조](../assets/issues-oldest-batch19-20261222/10651/final-page-comparison.tsv) · [#10653 대조](../assets/issues-oldest-batch19-20261222/10653/final-page-comparison.tsv).
- GitHub exact code head 성공 34·생략 7·실패 0. 최초 Controller 실행은 job 생성 전 startup failure였으나 후속 감사에서 성공을 확인했다. [CI](https://github.com/edwardkim/rhwp/actions/runs/51053856671) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/51053856422) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51053856648) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/51053856575) · [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/51053856622) · [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/51053856534) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/51059075927). [전체 검사 기록](../assets/issues-oldest-batch19-20261222/code-ci.json).

## Merge 후 contributor PR comment 계획

병합 SHA로 고정한 원 PR별 검증 문서와 리뷰·overlay 이미지의 존재 및 해시를 확인하고, 원 리뷰어로서 `Comment` 리뷰를 제출해 검토 결과·메인터너 보정 근거를 정중히 알린다. 원 PR 리뷰 요청을 조회·정리하고 종료한다. 종료 대상 이슈는 실제 병합 반영과 증거를 확인한 뒤 댓글·종료하고, 참조 이슈는 남은 경계를 명시한다. 최종 devel 동기화 및 승인된 전용 브랜치·output 정리는 post_merge.md 순서에 따른다.
