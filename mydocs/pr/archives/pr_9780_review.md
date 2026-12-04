# PR #9780 검토 — 공용 Native·Flutter 편집 통합

## 최종 판정

**승인.** #9597의 101개 커밋을 적용한 제품 후보의 로컬 검사와 제출 head의 전체 CI가 통과했다. 이 문서와 오늘할일을 추가한 head의 필수 검사를 확인한 뒤 병합한다.

## 검토 범위

`jangster77`의 collaborator 자체 검토다. 제품 검증 커밋은 `ec363a097ac3db93912ac9a3457e785c0c85f970`, 기준은 `d54705fe79251a355cf583e95783db4f2c39011d`다. 원 PR #9597은 공용 Native ABI·Flutter와 GPU 연결을 추가한다. GTK·AppKit·모바일 앱 편입 PR #9580·#9598·#9599는 보류 중이다. [개별 검토](pr_9597_review.md) · [통합 PR](https://github.com/edwardkim/rhwp/pull/9780)

## 검증 결과

Rust 전체 회귀 14,407건이 통과했다. macOS·Ubuntu·Windows에서 같은 후보의 C ABI를 검증했고, Native·fresh WASM 보호 문서 23종의 4,046개 비교값은 모두 기존 기준과 일치했다. [검증 결과](../assets/seo-rii-20261203/validation.json) · [쪽별 비교 TSV](../assets/seo-rii-20261203/protected-comparison.tsv)

GitHub는 제출 head `07b7f31665b61eda9e066e43c7ad94218ca7b40b`의 전체 CI에서 성공 32건, 조건부 생략 5건을 기록했다. [코드 CI](https://github.com/edwardkim/rhwp/actions/runs/47029124746)

최신 devel과의 병합 예상 트리 `0137196101c5c4059ddea359d940e37ce2ea94f5`에서 macOS Native ABI 네 묶음과 Direct PDF 회귀 42건이 통과했다. 해당 트리의 부모는 `afb4d621a687b185ccfbe1feb887568d730e66b2`와 제출 head다. 이전 보호문서 TSV와 전체 회귀는 원 검증 커밋의 결과로 기록한다.

## 병합 후 처리

병합한 커밋에서 검토·오늘할일·증적을 확인한다. 원 PR #9597은 공용 변경이 수용된 근거를 댓글에 연결하고 종료한다. 공용 엔진의 다른 개선과 플랫폼별 진척을 추적하는 #8701은 열린 상태로 유지한다.
