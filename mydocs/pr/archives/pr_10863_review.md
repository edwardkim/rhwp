# PR #10863 검토 — 추적이 꺼진 HWP의 본문 선택과 저장 시 검토 이력

## 최종 판정

**메인터너 보정 후 수용 가능 — HWP 현행 본문 선택과 검토 이력 손실 보고의 로컬 검증 완료.** 원 PR만 적용하면 현행 본문을 열 수 있으나, HWP 저장 시 과거 검토 이력이 사라진다는 사실이 보고되지 않는다. 기여자 커밋을 유지한 [메인테이너 보정](#메인테이너-보정)에서 원본 경로별로 이 손실을 알리도록 했다. 과거 이력 자체는 저장하지 않는다.

[전쪽 수치·저장 대조와 검증 근거](../assets/pr10863/README.md) 참조. 상세한 수용 조건은 아래에 적었다.

## 접수 정보

| 항목 | 확인 결과 |
|---|---|
| [#10863](https://github.com/edwardkim/rhwp/pull/10863) | `jwgo` → `devel`, 일반 PR, 17개 파일. 접수 당시 요청된 리뷰어가 없어 `edwardkim`을 지정하고 재조회했다. |
| 원 제출 | `c279a558227dc33db446b6e88c2ec451c50210ba` 한 커밋. 부모 `d1591e736366abac04131f93d351fcc5980575d9` |
| 검토 기준 | `upstream/devel` 커밋 `23039c5b2673d7497ff39391a42128abc3108c78` |
| 로컬 병합 | 원 head와 기준을 합친 `e67154c3b813b3b939e2f1146505d1f919308752`의 트리 `c8eb0c5e51485d6e0d6da9488512da08599620d8`는 기준에서 계산한 `git merge-tree --write-tree`와 같다. 충돌 없음. |
| 검토 시점 | 2026-12-26 KST. [원 head Build & Test](https://github.com/edwardkim/rhwp/actions/runs/51842882076/job/160286556683) 성공. [Native Skia](https://github.com/edwardkim/rhwp/actions/runs/51842882076/job/160277659855)는 건너뛰었다. |
| 관련 이슈 | 본문에 자동 종료 대상 없음. [#5169](https://github.com/edwardkim/rhwp/issues/5169), [#9248](https://github.com/edwardkim/rhwp/issues/9248), [#10675 검토](pr_10675_review.md) 참조. |

## 원 PR에서 재현한 결함

[#9248](https://github.com/edwardkim/rhwp/issues/9248)의 요구 사항은 다루지 않는 검토 이력을 보존하거나 버린다는 사실을 저장 보고에 남기는 것이다. [기존 보정](https://github.com/edwardkim/rhwp/commit/06477c3bb0)과 [기존 회귀 검사](../../../tests/cases/issue_9248_viewtext_loss_report.rs)를 기준으로 삼았다.

1. [제출된 시험](../../../tests/cases/untracked_viewtext_history.rs)의 `document(LEFTOVER)`를 파일로 만들고 원본에 `/ViewText/Section0`이 있는지 검사했다. 한국은행 문서에서도 같은 경로를 확인했다.
2. `DocumentCore::from_bytes`로 각각 열어 바로 저장하는 경우와 `insert_text_native(0, 0, 0, "확인")`을 실행한 경우를 분리했다. 각 경우에 `export_hwp_with_adapter_snapshot_with_report()`를 호출했다.
3. 저장본의 CFB와 `content_loss().losses()` 중 해당 경로의 `ReviewHistory / MetadataReduced`를 함께 대조했다. 다시 열고 한 차례 더 저장했다. 원본 보존은 압축을 해제한 스트림 바이트로 확인했다.

| 입력 | 저장 동작 | 기준 devel | 병합 후보 |
|---|---|---|---|
| 합성 서식과 한국은행 원본 각각 | 열고 바로 저장 | 원 이력 보존, 보고 0건 | 원 이력 사라짐, 보고 0건 |
| 같은 두 문서 각각 | 첫 문단 편집 후 저장 | 이력 제거, 보고 1건 | 이력 제거, 보고 0건 |
| 변경 추적 비트만 켠 서식 | 열고 바로 저장 | 보존, 보고 0건 | 보존, 보고 0건 |
| 같은 대조군 | 편집 후 저장 | 제거, 보고 1건 | 제거, 보고 1건 |

이력 보존 또는 손실 보고를 판정한 6건에서 기준은 모두 통과했고 후보는 앞의 4건에서 실패했다. 두 번째 저장에서는 이미 없어진 이력을 다시 보고하지 않았다. 후보의 서식은 두 차례 다시 열어도 2023년 개정일을 유지했다. 본문 유지와 이력 처리 결과를 분리해야 한다.

### 원 PR의 코드 경로

- [본문 선택](https://github.com/edwardkim/rhwp/blob/c279a558227dc33db446b6e88c2ec451c50210ba/src/parser/mod.rs#L995)은 변경 추적 비트, DocInfo 카운트 및 실제 변경 레코드가 없을 때 [네 가지 추적 범위](https://github.com/edwardkim/rhwp/blob/c279a558227dc33db446b6e88c2ec451c50210ba/src/parser/tracked_viewtext.rs#L17)를 찾는다. 형광펜, 정상 추적, 본문에도 해석할 수 없는 변경 범위가 있는 경우를 구별한다.
- 유효한 본문을 찾으면 [`(body, false)`](https://github.com/edwardkim/rhwp/blob/c279a558227dc33db446b6e88c2ec451c50210ba/src/parser/mod.rs#L1029)를 반환한다. [엄격 읽기](https://github.com/edwardkim/rhwp/blob/c279a558227dc33db446b6e88c2ec451c50210ba/src/parser/mod.rs#L1130)와 [관대한 읽기](https://github.com/edwardkim/rhwp/blob/c279a558227dc33db446b6e88c2ec451c50210ba/src/parser/mod.rs#L1288)는 선택한 원본이 ViewText일 때만 `from_viewtext`를 표시한다. [기타 스트림 수집](https://github.com/edwardkim/rhwp/blob/c279a558227dc33db446b6e88c2ec451c50210ba/src/parser/mod.rs#L2049)에서도 ViewText는 제외된다.
- [저장기](https://github.com/edwardkim/rhwp/blob/c279a558227dc33db446b6e88c2ec451c50210ba/src/serializer/cfb_writer.rs#L230)는 이 플래그를 보고 이력을 보존하거나 [손실 보고](https://github.com/edwardkim/rhwp/blob/c279a558227dc33db446b6e88c2ec451c50210ba/src/serializer/cfb_writer.rs#L626)를 기록한다. 현재 본문을 선택하면 표시용 바이트가 BodyText라는 사실만 남고 원본에 검토 이력이 있었다는 정보가 사라진다. 열 때 발생하는 콘솔 경고는 저장 API의 손실 보고에 전달되지 않는다.
- `from_viewtext`를 무조건 켜면 [본문 바이트를 검토 스트림에 넣을 수 있다](https://github.com/edwardkim/rhwp/blob/c279a558227dc33db446b6e88c2ec451c50210ba/src/serializer/cfb_writer.rs#L271). 선택한 본문의 출처와 버려질 원 검토 이력의 존재를 구별해야 한다. 표시를 과거 이력으로 되돌려서는 안 된다.

## 검증 범위

- 원 커밋의 제품 변경은 HWP5 파서 두 파일이다. 저장 레코드의 규격, 줄 나눔·측정·분할·출력 수식은 바꾸지 않았다. 다만 조판과 저장 양쪽의 입력이 달라지므로 실제 본문, 화면과 저장 결과를 각각 확인했다.
- `git diff --check`, `cargo fmt --all -- --check`, Rust 시험 목록 및 단위 시험 분류 검사를 통과했다. 격리 환경에서 시스템·개인 글꼴을 가리고 Fontconfig에는 저장소 글꼴만 노출했다. PDF 회귀 검사에는 검증된 기본 웹폰트 캐시 두 항목을 별도로 연결했다. 시각 검증에는 별도의 공급 환경을 사용했다.
- 정본 TSV 5,264행의 입력 24종을 SHA-256으로 확인했다. ViewText가 있는 한 문서는 배포용이어서 변경된 일반 본문 선택 경로를 통과하는 입력은 0종이다. 입력 영향 점검이며 보호 전쪽 렌더링 검증은 수행하지 않았다.

동일한 의존성으로 기준과 후보를 각각 빌드해 저장 API만 별도로 검사했다. 기준의 기존 21개 검사는 모두 통과하고 제출된 3개 검사 중 현행 본문 관련 2개는 실패했다. 원 PR과 기준을 합친 최적화 빌드에서 24건이 통과했지만, 미편집·편집 저장과 혼합 구역 보고 검사를 추가하자 2건이 실패했다.

## 메인테이너 보정

[보완 계획](pr_10863_review_impl.md)에 따라 다음을 수행했다.

1. `5a91232916`에서 공개 서식의 실제 합성 입력과 이 입력을 한컴오피스 2020으로 직접 인쇄한 PDF를 추가했다. 원 PR의 제출 TSV 8개와 이미지 5개는 기존 경로에 두었다. 기여자가 사용한 기준 PDF는 합성하기 전 서식의 인쇄본이다.
2. `3ff511db2a`에서 현행 본문을 사용하는 구역과 사라지는 이력을 구분했다. 이 단계에서는 정상 ViewText가 있는 첫 구역을 둘로 나누면 경로 1·0·1번을 보고했다. 두 구역의 순서를 바꿔 합치면 1번이 누락됐다.
3. `012e72a5b4`에서 [문서에 원본 번호를 기록](../../../src/parser/mod.rs#L1028)하고 [읽은 구역에 이력의 출처를 표시](../../../src/parser/mod.rs#L1042)했다. [저장기](../../../src/serializer/cfb_writer.rs#L229)는 원본 목록에서 실제로 다시 쓴 이력만 제외하고 나머지를 원본 경로당 한 번 보고한다. 문서의 구역을 나누거나 합쳐도 출력 구역 번호로 원래 번호를 추정하지 않는다. [회귀 검사](../../../tests/cases/untracked_viewtext_history.rs)에서 순서를 뒤집어 양쪽을 검사했다.
4. 새 정보는 메모리 사용량에 포함하되 저장 레코드와 DocInfo 바이트 재사용 판정에서 제외했다. 정상 변경 추적이 켜진 문서와 배포용 문서의 본문 선택, 기존 미등록 글자 모양 처리 조건은 유지했다. 단 나누기, 줄 구성, 조판과 출력 코드는 변경하지 않았다.

| 원본과 동작 | 첫 저장 보고 | 재열기 후 다음 저장 |
|---|---|---|
| 공개 합성 서식과 한국은행 원본, 각각 미편집·편집 | 과거 이력 제거, 원본 경로 1건 | 같은 경로 0건 |
| 변경 추적 비트를 켠 서식과 #5169 문서, 미편집 | 이력 보존, 0건 | 이력 보존, 0건 |
| 같은 두 대조군, 편집 | 이력 제거, 원본 경로 1건 | 같은 경로 0건 |

한국은행 문서에서는 과거 본문이 함께 보이던 9쪽과 공백을 제외한 7,184자가 발행 PDF와 같은 5쪽과 5,224자로 바뀌었다. 이는 원 기여의 개선이다. 메인테이너 보정은 저장 손실 보고를 고쳤으며 원 PR과 HWP 출력이 16건 모두 바이트 단위로 같다.

### 공개 Rust 타입의 변경

`DocInfo`의 `source_viewtext_sections`와 `SectionSeal`의 `viewtext_source_section`은 원본의 구역 번호를 추적하기 위한 필드다. Rust에서 기존 필드를 전부 열거한 구조체 리터럴과 구조 분해는 영향을 받는다. 새 문서에서 `DocInfo`는 `..Default::default()` 또는 `source_viewtext_sections: Vec::new()`를 사용한다. 직접 만드는 새 `SectionSeal`에는 `viewtext_source_section: None`을 넣고, 기존의 파서 출처를 복제할 때는 이 값을 보존한다. 구조 분해에서 나머지 필드를 쓰지 않으면 `..`를 사용한다. 이전 네 필드의 `SectionSeal` 리터럴로 외부 코드를 컴파일해 원 PR은 성공, 보정본은 E0063, 새 필드 추가 후 성공을 확인했다. `DocInfo`도 같은 방식으로 대조했다. 전수 구조 분해·초기화는 E0027·E0063, 나머지 패턴과 기본값 사용은 성공했다.

## 검증 결과와 수용 조건

- 원 PR의 HWP에 대해 소스와 입력을 대조했다. 변경 추적 비트가 꺼져 있고 변경 기록이 없는 상태에서만 추적 범위와 유효한 본문을 확인했다. 한쪽은 추적을 켜고 다른 쪽에는 일반 형광펜을 넣은 대조본, 본문에도 해석할 수 없는 변경 범위가 있는 대조본, 엄격·관대한 파서와 암호화·배포용 경로의 기존 검사도 확인했다. 문서나 쪽별 예외 코드는 없다.
- **직접 인쇄한 공개 서식** 4쪽은 Native와 최적화 WASM에서 각각 최저 99.99%다. 기준 PDF 및 두 출력의 첫 쪽 날짜를 직접 확인했다. 합성 서식에 문자를 삽입하고 HWP 및 HWPX로 각각 두 차례 저장·재열기해 현행 개정일과 편집 내용을 확인했다.
- **한국은행 3쪽만 한정 수용**한다. 각주 구분선이 발행 PDF보다 14px 아래이고 실루엣 일치율은 Native 92.56%, Chrome WASM 92.44%다. 원본의 과거 이력 스트림만 제거한 뒤 기준 빌드에서 출력한 5쪽과 보정본이 각 엔진에서 점수 및 PNG 해시까지 같다. 이 조건을 확인해 작업지시자의 한정 수용을 적용했다. 각주 조판은 변경하지 않았다. [쪽별 수치와 해시](../assets/pr10863/measurements.tsv)
- **Rust 이행 안내**를 전제로 공개 필드 추가를 유지하기로 결정했다. 위 호환성 내용을 수용 PR 본문에 포함한다.
- **최종 검사**에서 최소 글꼴 사전 검사를 통과했다. 전체 `release-test`는 55개 실행 파일에서 16,142건 통과, 43건 제외다. 최초 빌드 도중 종료 신호가 발생해 컴파일을 재개했다. 첫 완주 때 기존 PDF 관측 검사 1건이 실패했다. [웹폰트 캐시를 준비한 뒤](../assets/pr10863/README.md#전체-회귀의-최소-글꼴-환경) 네트워크를 차단한 동일 격리에서 재실행해 전부 통과했다. 제품 코드와 기대값은 바꾸지 않았다. nextest 0.9.137은 필수 0.9.91 이상이나 권장 0.9.140보다 낮아 CI 관측 프로필의 JUnit 옵션 경고가 있었다. 실제 실행은 기본 프로필이다.
- 새 표본 경로를 보안 검사에 직접 지정한 집중 회귀 28건, Native Skia 집중 회귀 27건, 독립 저장 대조 6건, Chrome의 보정본 저장·재열기 12건을 통과했다. 전체와 집중 검사는 일부 중복되므로 합산하지 않는다. Rust 문서 예제 8건(3건 제외), 인쇄 영수증 인덱스와 검증 도구 8건, Rust 검사 목록·단위 시험 분류, fmt, Native·WASM·workspace 및 전체 타깃 Clippy, workspace 빌드, 최적화 WASM 빌드와 변경 내역 검사를 통과했다.
- [Rust parser/model 검증 범위](../../manual/pr_review/local_validation.md)로 판정했다. 보호 문서 입력 경로 확인과 목표 두 문서의 직접 비교를 구분했다. 로컬에서 전체 Native Skia 모듈과 정본 전쪽 재렌더링은 실행하지 않았다. 수용 PR의 원격 Native Skia 검사는 통과했다. 원 PR과 보정에서 조판기, 렌더러, 글꼴 공급 및 Native 출력 코드를 바꾸지 않았다.

## 수용 PR과 병합 결과

2026년 12월 26일 KST에 원본 커밋 `c279a558227dc33db446b6e88c2ec451c50210ba`을 보존한 [수용 PR #10872](https://github.com/edwardkim/rhwp/pull/10872)를
[셀프 리뷰](https://github.com/edwardkim/rhwp/pull/10872#pullrequestreview-6512251471) 후 [일반 병합](https://github.com/edwardkim/rhwp/commit/45ad5b9694fed200f98200524644e9bf12cdf176)했다.
원 PR도 같은 날 GitHub에서 병합 처리됐다. `jwgo/rhwp`의 `viewtext-unresolved-tracking` 브랜치는 수정하지 않았다.
[검증한 코드와 CI](pr_10872_review.md), [보정 계획](pr_10863_review_impl.md), [공개 표본과 쪽별 대조](../assets/pr10863/README.md)를 함께 보존한다.

## Merge 후 contributor PR comment 계획

[원 PR](https://github.com/edwardkim/rhwp/pull/10863)에 원본 판정과 실제 수용 범위를 구분해 설명한다.
`3ff511db2a`와 `012e72a5b4`의 손실 보고 보완 이유, HWP 출력 16쌍의 바이트 일치와 저장·재열기 결과를 전한다.
[검증표](pr_10872_review.md#직접-검증)의 공개 서식 4쪽 중 자동 검토 후보는 두 엔진에서 각각 0쪽이다.
1쪽 개정일의 직접 판독 결과와 전체·내용 픽셀 보조값을 구분하고 병합 커밋에 있는
[Native 비교](../assets/pr10863/fixture-native-review.png)·[겹침](../assets/pr10863/fixture-native-overlay.png),
[WASM 비교](../assets/pr10863/fixture-wasm-review.png)·[겹침](../assets/pr10863/fixture-wasm-overlay.png)을 첨부한다.
한국은행 문서는 재배포 제한을 지켜 9쪽에서 5쪽으로 돌아온 결과와 3쪽의 각주 차이를 수치로 안내한다.
