# 2026년 12월 15일 6건 통합 검증

최신 devel `11c085913a0ea4bfbc80569028cd3b232a95c071`을 기준으로 #10338, #10341, #10342, #10344, #10347, #10355의 원 커밋을 PR 번호 순서로 적용했다. 두 메인터너 보정을 더한 조판 검증 후보는 `8e4413fe7a65cbbde2b19b1a55d1f066d404d2f4`다.

| 순서 | 검토 | 적용 후 커밋 | 통합 시 확인한 사항 |
| ---: | --- | --- | --- |
| 1 | [#10338](../../archives/pr_10338_review.md) | `22fdbf5b9d` | 캐시 세대·삭제 보호 검증과 CI 변경에 따른 후속 기록 |
| 2 | [#10341](../../archives/pr_10341_review.md) | `cb11c80c06` | 위촉장 서명·인장 관계와 신명 태명조의 굵은 글자 전진 |
| 3 | [#10342](../../archives/pr_10342_review.md) | `b9e02df553` | 민원처리기준표의 행 분할·삼각 기호 및 신구조문 대비표의 기존 동작 |
| 4 | [#10344](../../archives/pr_10344_review.md) | `f5fd7a92bf` | 공개 발췌·원본의 쪽 경계 그림과 두 번째 셀 조각 |
| 5 | [#10347](../../archives/pr_10347_review.md) | `da9688dcd0` | 폭이 다른 다단에서 여백 문단의 줄 시작 |
| 6 | [#10355](../../archives/pr_10355_review.md) | `7cd3781ce5` | Native·Canvas 쪽 트리 재사용과 호출자별 결과 보존 |

## 확인 순서

1. 원 PR 6건의 head와 기준 devel을 고정한다. 오름차순 누적 적용을 시뮬레이션하고 실제 체리픽 트리를 대조한다.
2. #10342의 `style_resolver.rs` 충돌을 두 조건의 저장 버전별 소유 범위에 따라 해소한다. 민원처리기준표 전쪽과 devel이 이미 보정한 신구조문 대비표 39쪽을 둘 다 확인한다. [충돌 및 검증 범위](10342-conflict-resolution.md)
3. #10341이 복구한 서명의 줄 끝 관계를 직접 읽는다. 한컴 Print의 배치와 실제 Mac 선택 글꼴을 확인해 굵은 음절 전진을 보정하고 Native와 WASM으로 대조한다. [굵은 글자 전진의 원인](10341-bold-advance.md)
4. 같은 환경의 devel, 원 PR과 후보를 각각 비교한다. 출판 증적에는 9개 공개 입력의 커밋 포함 경로, 해시, 기준 PDF 제품과 출력 방식을 기록한다. 비공개 원본은 점수와 검증 범위만 공유한다.
5. 일반 글꼴 환경의 시각 비교, 최소 글꼴 환경의 Cargo 회귀, 실제 Studio 렌더러, Native 호출 경로와 최종 head CI를 확인한다. 캐시 운영 변경을 포함하므로 병합 기록은 옵션 2로 반영한다.

## 비교 자료

- [공개 입력과 한컴 PDF 출처](committed-inputs.json) · [페이지 비교에 쓴 입력·글꼴·PNG SHA](claim-provenance.json)
- [원 제출 TSV와 후보 비교](claims-final-comparison.json) · [같은 Mac 조건에서 원 head 재출력](source-pr-same-environment.json)
- [보호 문서 5,264쪽·백엔드 항목](protected-pages.tsv) · [보호 비교 요약](protected-final-comparison.json)

## 로컬 호출 경로

전체 회귀 15,229건, 집중 회귀 128건, Native Skia 314건, SVG 스냅샷 4건이 통과했다. Studio는 새 WASM 선언으로 타입 검사를 통과했고 npm 테스트 2,933건을 통과했다. 신규 공개 샘플 HWP 3종의 탐지 검사도 통과했다.

macOS 27.2.1에서 Rust가 strip한 FFI dylib의 문자열 테이블이 8바이트 정렬되지 않아 dyld가 초기 파일 로드를 거절했다. 같은 소스의 FFI 파일만 `-C strip=none`을 적용해 정렬과 실제 로드를 확인했다. 이후 작업자·세션·Qt offscreen·viewport·접근성 검사를 통과했다. Qt 테스트는 합성 한글 IME와 접근성 API를 검사했다. 실제 OS IME와 스크린리더는 이 실행 범위 밖이다. [로컬 검사 기록](local-verification.json) · [Rust 로더 문제](https://github.com/rust-lang/rust/issues/157750)
