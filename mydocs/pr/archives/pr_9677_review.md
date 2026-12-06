# PR #9677 검토 — HWP 도형 그림자 몫과 바깥 여백

## 판정

**메인터너 보정 후 수용·병합 완료.** 원 기여의 HWP 그림자 저장과 기울인 도형 출력을 보존하고, 기존 HWP 바깥 여백·셀 도형의 행 높이와 용지 기준 위치·큰 단일 셀 이월을 보완했다. 원 PR의 최종 head `0eaed32af22448578de72c6de5fe3767698943e7`에 승인 리뷰를 남겼고, 필수 CI와 최신 devel 병합 검증을 확인한 뒤 일반 merge commit `69ec365cf5810c30a85a5eabd6d4624c1132ccae`으로 통합했다. 최신 devel과 수치 및 PNG가 같은 정본 보호 기존 미달 215행만 작업지시자의 승인으로 수용했다.

## 접수와 검토 기준

| 항목 | 확인값 |
| --- | --- |
| 원 PR·기여자 | [#9677](https://github.com/edwardkim/rhwp/pull/9677) · semanticist21 |
| 원 커밋 | `29820219b77192bd66842b0e4a870e491acdc3c2` |
| 기준 `upstream/devel` | `2a507e9b823c01585782ec2a3433ffa3ec189a38` |
| 로컬 병합 후보 | `d1758f690a6b704a32f1a7bd11b80673c714067a` |
| 병합 시뮬레이션 | 충돌 없음. 병합 tree `ce6d9b5a54a6cdab185c450b4b2d384bb29dea18`. `git diff --check` 통과 |
| 원 PR 상태 | 2026-11-30 KST에 Open, `edwardkim` 리뷰 요청 지정과 같은 head를 확인. 직접 연결된 자동 종료 이슈 0건 |
| 원 PR CI | 최종 조회에서 성공 34개, 건너뜀 5개. [검사](https://github.com/edwardkim/rhwp/pull/9677/checks) |

[#9313](https://github.com/edwardkim/rhwp/pull/9313)의 그림자 행렬과 [#9314](https://github.com/edwardkim/rhwp/pull/9314)의 전단 도형 편집은 각각 `b44b2d4f14`, `38b38f2924`에 반영됐다. 이번 변경은 한컴의 HWP와 HWPX 저장 여백 차이 및 기울인 외곽에서 재는 그림자 몫을 다룬다.

## 저장 구조 대조

방향 순서는 좌·우·상·하다. 아래는 첫 사각형의 값이다.

| 입력·경로 | HWP 공통 헤더 | 내보낸 HWPX `outMargin` |
| --- | --- | --- |
| 최신 `devel` 저장 HWP → 최신 `devel` | 1500 / 1500 / 1500 / 1500 | 1500 / 1500 / 1500 / 1500 |
| **위와 같은 HWP → #9677 병합 후보** | 1500 / 1500 / 1500 / 1500 | **1500 / 617 / 1500 / 617** |
| 후보가 새로 작성한 HWP → 후보 | 1500 / 2383 / 1500 / 2383 | 1500 / 1500 / 1500 / 1500 |
| 원 PR의 한컴 HWP → 후보 | 0 / 883 / 0 / 883 | 0 / 0 / 0 / 0 |

[HWP 5.0 사양 표 69](../../tech/한글문서파일형식_5.0_revision1.3.md#표-69-개체-공통-속성)는 이 필드를 네 방향 바깥 여백으로 정의한다. 한컴 표본은 오른쪽·아래 그림자 몫 883을 해당 필드에 저장한다. 후보의 [HWP 읽기 판정](../../../src/model/shape/shadow.rs#L287)은 저장 여백이 계산한 그림자 몫 이상이면 이미 몫이 포함됐다고 판단한다. 사용자가 일반 여백에 1500을 입력한 기존 rhwp HWP도 이 조건을 만족해 [HWPX 쓰기](../../../src/serializer/hwpx/shape.rs#L1648)가 883을 뺀다. [개체 속성 표시](../../../src/document_core/commands/object_ops/common.rs#L351)도 같은 값을 사용한다.

보완 범위는 한컴 저장본의 그림자 몫과 기존 rhwp에서 입력한 일반 여백을 함께 보존하는 읽기·쓰기 계약이다. 기존 파일의 수치만으로 여백의 출처를 추정하면 두 경우가 겹친다. 한컴 원본과 기존 rhwp HWP를 각각 읽고, 편집과 HWP·HWPX 반복 저장에서 원래 여백을 유지하는지 검증해야 한다. 본문과 표 셀의 속성 편집도 검증 대상이다. 원 PR의 재계산은 본문에서만 호출했다. 보완에서는 같은 일반 여백·그림자 값이 본문과 셀 양쪽에서 HWP에 기록되는 물리 여백을 결정한다.

## 재현 방법

원 PR의 `hancom_shadow.hwpx`를 최신 `devel` CLI로 열고, 0구역 0문단의 개체 2(오른쪽 아래 평행 그림자)의 바깥 여백을 네 방향 모두 1500 HWPUNIT로 지정했다. 같은 CLI로 HWP를 만들고 쪽수를 검증했다. HWP의 첫 번째 일반 그리기 개체 `CTRL_HEADER`에서 좌·우·상·하 네 값을 확인했다. 이 HWP를 두 빌드에서 같은 `export-hwpx` 명령으로 내보내고, `Contents/section0.xml`의 첫 사각형 `hp:outMargin`을 읽었다.

```bash
base_exe=output/pr-review/pr9677/base-tools/rhwp
candidate_exe=output/pr-review/pr9677/candidate-tools/rhwp
input=output/pr-review/pr9677/fixtures/hancom_shadow.hwpx
case_dir=output/pr-review/pr9677/legacy-roundtrip
mkdir -p "$case_dir"
"$base_exe" edit set-shape "$input" --section 0 --para 0 --ctrl 2 \
    --props '{"outerMarginLeft":1500,"outerMarginRight":1500,"outerMarginTop":1500,"outerMarginBottom":1500}' \
    -o "$case_dir/authored.hwpx"
"$base_exe" convert "$case_dir/authored.hwpx" "$case_dir/legacy-rhwp.hwp" --verify-pages
"$base_exe" export-hwpx "$case_dir/legacy-rhwp.hwp" "$case_dir/base-roundtrip.hwpx"
"$candidate_exe" export-hwpx "$case_dir/legacy-rhwp.hwp" "$case_dir/candidate-roundtrip.hwpx"
```

## 독립 검증과 남은 범위

- 원 커밋에서 추출한 표본 6개를 Windows 한컴 2024 `13.0.0.4225`의 Hancom PDF Print(method 0, 1-up)로 인쇄했다. 총 6쪽이며, HWP/HWPX 세 쌍을 96 DPI로 래스터화해 비교하니 각 쌍의 픽셀 차이가 0이었다. 인쇄 서비스는 HWP에 `scripts_disabled`, HWPX에 `none`을 기록했다.
- 후보의 `release-test` 빌드에 연결해 원 PR의 그림자·여백 집중 검사 파일 2개를 실행했다. 공개 글꼴 5개만 노출한 파일 시스템 격리에서 13개가 통과했다. 별도 저장·재열기 대조에서 위의 기존 파일 회귀를 확인했다.
- 원안의 첫 수치 비교는 기본 저장소의 `output/pr-review/pr9677/`에 있다. `print/print-comparison.tsv`, `legacy-roundtrip.log`, `legacy-roundtrip/hwp-record-margins.tsv`, `focused.log`에 각 실행의 결과를 기록했다.

## 메인테이너 보완 실측

| 실행·표본 | 결과 |
| --- | --- |
| 기존 rhwp HWP, 한컴 Mac 및 Windows 2020·2024 저장 HWP | 기존 일반 여백은 네 방향 1500을 유지했다. 한컴 저장본의 그림자 몫 883은 일반 여백과 구별했다. 동일 파일을 HWP·HWPX로 반복 저장해 확인했다. |
| 한 칸짜리 표에서 일반 여백과 그림자 방향 변경 | HWP·HWPX 재열기 모두 일반 여백 1500 / 2700 / 1500 / 1500과 그림자 유형 1을 유지했다. |
| 원 PR의 HWP·HWPX 6쪽 | 보완 `7e5cd4fc1d`의 Native에서 96 DPI 실루엣 두 자리 표시값은 6쪽 모두 100.00%였다. skewed 두 쪽의 반올림 전 수치는 99.99699%다. |
| 표 셀의 도형 전용 줄, 글자와 도형이 함께 있는 줄 | HWP·HWPX 도형 전용 줄 및 별도 HWPX의 글자 혼합 줄이 Native 100.00%였다. 글자 혼합 줄은 이전 후보에서 78.44%였다. |
| 도형 그림자가 있는 8행 표 | `7e5cd4fc1d`에서 편집 후 저장한 HWPX와 한컴 2024 재저장본에서 각각 2쪽 모두 Native 100.00%였다. 앞선 rhwp 저장본은 후속 행 높이에 그림자 몫 600 HWPUNIT가 빠져 다시 구성하는 보완을 적용했다. HWPX 단계 후보 `147a88b50e`에서 이전 저장본과 한컴 재저장본이 각각 2쪽 모두 100.00%였다. |
| 집중 회귀 | 최초 셀 보완 `f642d39a34`에서 원 PR의 Rust 검사 13개를 최소 글꼴 환경으로 실행했고 모두 통과했다. |

한컴 2024 재저장본의 도형 줄에서 일반 높이 8000에 위아래 일반 여백 3000과 위쪽 그림자 600을 더한 11600을 확인했다. 도형 상자를 계산하는 공통 함수의 값을 재조판, 셀 측정 및 도형의 기준선·줄 안 배치에서 사용한다. 이전 rhwp HWP와 HWP5 기반 HWPX의 단일 도형 셀에서는 저장 줄 전체가 이전의 개체 높이·일반 여백 합으로 설명될 때 다시 구성한다. 한컴이 직접 저장한 HWP 및 HWPX는 같은 복구 분기에 들어가지 않는다. [셀의 기존 배치 차이](pr_9677_inline_cell_finding.md).

### 이전 HWP 저장본의 독립 대조

`tests/fixtures/shape_shadow/legacy_rhwp_margin.hwp`는 원 PR의 공개 사각형 표본을 기반으로, 기준 devel에서 일반 여백 네 방향을 1500으로 설정한 뒤 저장한 파일이다. 원 PR 실행 파일에서 HWPX로 바꾸면 우·하가 617이었고 보정 실행 파일에서 네 방향 1500이었다. 새 회귀는 로드 및 HWPX 재열기 양쪽의 일반 여백을 검사한다.

이 HWP를 한컴에서 직접 열면 저장 헤더에 그림자 몫이 들어 있다고 해석한다. 사용자가 원래 설정한 1500을 비교할 기준은 HWP 저장 전 HWPX와 그 [한컴 2024 Print](../../../pdf/pr9677/legacy-authored-2024.pdf)이다. 보정이 읽은 이전 HWP의 Native·fresh WASM PNG는 보정이 만든 HWP 및 HWPX의 PNG와 각각 바이트 단위로 같았다. 저장 전 HWPX의 Print 대비 두 실행 모두 1쪽 100.00%였다.

### 추가 대조에서 확인한 현상

- 용지 기준으로 고정한 비인라인 도형을 셀에 넣으면 일반 여백 1500(20px)이 해당 도형 원점에 반영되지 않는다. 같은 HWPX를 기준 `devel`과 보완 `7e5cd4fc1d`로 열면 영향 영역의 SVG 래스터 픽셀과 도형 좌표가 같다. 각각 한컴 Print와 차이가 있다. 전체 Native 88.57% 결과는 이 비인라인 대조군에 해당한다.
- 단일 셀이 쪽 전체보다 큰 대조군에서 한컴은 첫 쪽을 비우고 뒤쪽으로 표를 옮긴다. rhwp는 기준과 보완 모두 첫 쪽에 5개, 다음 쪽에 2개 도형을 배치한다. 같은 현상은 한컴 2024 재저장 원본에서도 확인했다. 여러 행이 쪽을 넘어가는 위 8행 표의 결과와 구분한다.

중간 증거는 `output/pr-review/pr9677/focus-cell-lines/`, `cell-lines-probe/`, `cell-lines-generated-probe/`와 `focus-base-diagnostic/`에 있다. 감지된 정본 하한 차이는 같은 글꼴 공급의 최신 devel 대조 후 판정한다.

## #9680 병합 반영과 재검증

검증 중 [#9680](https://github.com/edwardkim/rhwp/pull/9680)이 병합돼 `devel`이 `623fdeafe9986864a235f12deed7b4c52d908314`로 바뀌었다. 원 PR 커밋을 보존한 상태로 병합했으며 후보 소스는 `4a4e48cdfe2878a026910805006282a3d0f943e9`다. 병합 tree `c4af6d0204c3f3740ce20b57648cd21e32594bc8`에서 충돌과 diff check 오류가 없다. #9680의 보호 하한 상향 130쪽을 포함한 새 manifest를 사용한다.

앞선 후보의 Native 대조에서 편람 HWP·HWPX 각각 248쪽과 sample16 HWP 2022 저장본 8·41쪽의 수치가 기준보다 낮았다. 줄 구성기의 기존 도형 폭을 현재 도형 자체의 폭으로 덮어쓴 변경을 제거하고, 일반 여백과 그림자 몫을 공유하도록 했다. 최신 병합 후보의 재실행에서 네 쪽이 모두 앞서 고정한 devel 실행의 수치·PNG 해시를 회복했다. 새 devel 자체와의 별도 실행도 대조한다.

같은 병합 후보, Native 96 DPI·한컴 2024 비교의 실측은 다음과 같다.

| 범위 | 쪽수 | 최저 실루엣 |
| --- | ---: | ---: |
| 원 PR 도형·그림자 HWP/HWPX | 6 | 100.00% (반올림 전 99.99699%) |
| 표 셀의 도형·본문, 그림자 없음·일반 여백 없음 대조 | 5 | 100.00% |
| 이전 rhwp HWP·HWPX 및 한컴 재저장 HWPX의 여러 행 | 6 | 100.00% |

이전 HWP 행 검증은 동일한 일반 여백이 명시된 저장 전 HWPX의 독립 Print와 대조했다. 그림자 물리 여백을 누락한 옛 HWP를 한컴에서 직접 열었을 때의 위치는 따로 기록했다. 목표 셀 표본에는 각 쪽의 도형과 그림자가 자기 행에 있으며 8행 표는 5행·3행이 차례로 두 쪽에 표시된다.

`output/pr-review/pr9677/`의 `after-9680-body/native/`, `after-9680-visual/native/` 및 `protected-after-9680-priority/native/compare.tsv`에 전쪽 결과와 실행 해시를 보존했다. 이전 중간 단계에서 공용 Cargo 타깃이 다른 작업공간의 CLI와 같은 해시를 반환한 실행은 폐기했다. 재빌드에서 소스 SHA, Cargo의 실제 컴파일과 CLI 해시를 기록했다.

## 용지 기준 도형과 한 쪽보다 큰 단일 셀의 보완

용지·쪽 기준 글 앞뒤 도형은 일반 여백과 틀 밖 그림자가 포함된 바깥 상자로 정렬한다. 왼쪽·위 정렬은 앞쪽 여백을 더하고, 가운데와 끝 정렬에는 양쪽 여백과 그림자의 전체 폭·높이를 반영한다. 그림자에 따른 본체 이동은 공통 그리기 단계에서 처리한다. 셀의 독립 도형은 쪽 그리기 순서에 합류하고 편집 주소는 셀에 남는다. 한컴 2024 인쇄로 용지·쪽 기준, 글 앞뒤 순서, 가운데와 오른쪽 아래 정렬, 여백 0을 확인했다.

한컴에서 셀 단위 나눔을 지정하면 도형 4·5개는 첫 쪽에 들어가고 6·7개를 담은 큰 셀은 온전히 둘째 쪽으로 이동한다. 행 내부 나눔을 지정하면 7개가 5개와 2개로 나뉜다. 큰 셀을 둘러싼 문장 두 개는 첫 쪽에 함께 남는다. 셀을 통째로 배치하는 경우 마지막 개체가 인쇄 경계 밖에 있어도 저장 내용에는 남는다. 글자만 있는 큰 셀과 한컴이 직접 저장한 HWP·HWPX에서도 같은 쪽 배정을 확인했다.

이전 rhwp가 저장한 HWPX는 한 줄의 높이 `11000`에 그림자 `600`이 빠졌고, 첫 문단의 줄간격도 `0`이었다. 연속한 저장 원점과 단일 도형이 줄을 소유한다는 조건으로 확인된 셀만 공통 조판 함수로 다시 짠다. 재구성한 줄은 `11600 HWPUNIT`이고 줄간격은 `600 HWPUNIT`다. 쪽 이월 판정과 실제 배치가 이 줄들을 공유하고, 다음 본문은 이월 전에 같은 쪽의 가능한 공간에 배치한다.

중간 후보 `abbca47bc0`의 추가 Native 검증은 18개 문서·27쪽 모두 한컴 인쇄 대비 100.00%였다. 이 후보의 HWP → HWPX 저장 과정에서 복구된 줄이 내부 조판용 태그로 분류되어 내보내기에서 빠지는 것을 확인했다. 후속 보정 `ed4703f0cf`는 이미 확인된 단일 줄의 기존 저장 태그를 유지한다. 후속 보정의 Native에서 추가 27쪽, 기존 인라인 대조 11쪽, HWP 및 HWPX 왕복 저장본 각 2쪽이 모두 100.00%였다. 이전 파일과 두 왕복 저장본을 한컴으로 인쇄한 결과도 쪽별 래스터 픽셀의 SHA-256이 모두 같다. 도형 7개와 `11600 / 600 HWPUNIT`의 줄은 두 재열기 경로에 보존됐다. #9680의 검증 입력 두 파일 8쪽은 최신 `devel`과 Native PNG 해시가 모두 같다. 같은 소스의 최적화 WASM을 실제 Chrome에서 실행했다. 추가 27쪽, 기존 인라인 대조 11쪽, 두 저장 형식의 왕복 대조 4쪽은 모두 100.00%였다. 두 본문 고정 도형 대조군도 양쪽 렌더러 2쪽 모두 100.00%였다. 브라우저의 원본과 왕복 저장본에서 각 2쪽, 셀 문단 7개, 앞뒤 문장의 첫 쪽 배치 및 본문·셀의 일반 여백과 그림자 속성 보존을 확인했다. `getPageTextLayout`으로 읽은 실제 텍스트 배치는 인쇄와 일치했다. `getPageText`는 소스 문단의 연속 구간을 조회해 이 표본의 뒤 문장을 둘째 쪽 구간으로 반환한다. 전체 회귀와 보호 검증 후 최종 판정을 갱신한다.

전체 한컴 인쇄 자료와 출력은 `output/pr-review/pr9677/print/`, `extended-savable-final-native/`, `extended-savable-rt/`에 있다. 각 문서의 `silhouette.tsv`에는 96 DPI의 쪽별 2px 실루엣 값이 기록되어 있다.


`a979db9ce1`에 두 회귀 검사와 독립 Print를 등록했다. 쪽 내 셀 도형의 편집 주소와 겹침 순서, 두 저장 형식의 큰 셀 소유, 뒤 문장과 인쇄 경계 밖 개체 보존을 검사한다. 최소 글꼴 환경에서 도형 두 모듈 16건이 통과했다. 최종 Native 보호 2,023쪽 중 하한 미달 181쪽의 수치와 PNG SHA-256은 정확한 `devel` `623fdeafe9` 출력과 모두 같다. 두 편람은 각각 383쪽 모두 하한을 충족했다.

## #9626 병합 반영과 보호 검증

새 기준은 `ded4a8391f`이다. #9626은 독립 Print 증거와 쪽수 기준을 추가했다. 보정 브랜치에 병합한 `eed5d9a13b`의 제품 소스 트리와 WASM 실행 스크립트는 기존 검증 후보와 같다. 새 쪽수 기준 두 건은 각각 3쪽과 1쪽으로 devel·후보·한컴 Print가 일치했다. 인쇄 영수증 검사 12건과 공식 Native Skia 검사 4,231건이 통과했다. 기존 무시 검사는 12건이다. 초기 로컬 Skia 실행에서 희소 체크아웃에 빠진 `template/`을 복원한 뒤 같은 공식 검사를 전체 재실행했다.

정본 23개 문서의 Native와 WASM에서 각각 2,023쪽을 측정했다. 개요 번호·종합부동산세법의 한양신명조 분할 글꼴은 현행 매니페스트가 이미 허용한 작은 파일을 원래 순서로 공급했다. 각 파일 SHA-256과 브라우저의 선택 기록을 대조했고 개요 번호 9쪽 및 종합부동산세법 6쪽 모두 하한을 충족했다. sample10의 첫 WASM 측정은 연결 그림 세 개를 빠뜨려 폐기했다. 매뉴얼에 기재된 `oracle.gif`·`rdb02.gif`·`s1.jpg`를 공급한 새 실행은 첫 쪽 99.96%를 포함한 전 763쪽에서 하한을 충족했다.

`output/pr-review/pr9677/protected-savable-native-final.tsv`의 하한 미달 181쪽은 동일한 환경의 devel과 점수 및 PNG SHA-256이 같다. `protected-savable-wasm-final.tsv`의 하한 미달 34쪽도 독립 빌드한 devel과 수치·PNG SHA-256이 모두 같다. 대조는 `protected-savable-wasm-devel-final.tsv`에 기록했다. 중첩 표 8쪽은 한 쪽만 출력한 경우와 전쪽 출력의 쪽번호 래스터가 달랐다. 양쪽 소스의 전쪽 출력 17쌍은 모두 동일했고 양쪽에서 단독 출력한 8쪽의 PNG도 동일했다. Native와 WASM 모두 편람 HWP·HWPX 각 383쪽이 하한을 충족했다.

#9681이 추가된 기준 `0c4d41320c`와 그 이전 기준 `ded4a8391f`의 제품·빌드 소스, 보호 매니페스트 및 WASM 검증 스크립트는 같다. #9681의 빈 문단·중첩 표 표본 두 개를 새 기준의 한컴 2020 PDF로 확인했다. 기본 쪽수는 각각 1쪽이며 두 입력 모두 Native 및 브라우저 WASM에서 100.00%였다. 기준과 후보의 PNG도 양쪽 렌더러에서 같다. 영수증 확인 12개의 결과와 새 영수증 2행을 별도로 검증했다.

## #9412의 출력 순서 회귀 검사

전체 회귀의 첫 실행에서 기존 검사 한 건이 표의 세로 괘선과 도형이 렌더 트리의 같은 부모에 있는지 검사해 실패했다. 독립 한컴 2020 Print 세 문서와 실제 출력을 재검증했다. Native와 fresh WASM 각 6쪽 모두 소수 둘째 자리 100.00%였고 최신 devel과 PNG 12쌍이 일치했다. #9352에서 보존한 대로 흰 도형이 글 앞으로 배치된 쪽에서는 괘선이 가려지고, 글 뒤로 배치된 쪽에서는 괘선이 흰 채움 위에 보인다. `output/pr-review/pr9677/pr9412-candidate-layer-side-by-side.png`의 확대 비교와 `pr9412-layer-diagnostic/`의 각 쪽 TSV를 근거로 삼는다.

검사는 인쇄 SVG에서 도형을 위아래로 가로지르는 실제 괘선의 순서를 비교한다. 둘째 쪽에 같은 도형이 다시 그려지지 않는 기존 검사도 유지한다. 이 보완은 회귀의 관측 방법을 바꾸며 제품 소스는 동일하다. 희소 체크아웃으로 빠진 스킬·검증 파일은 해당 커밋에서 채웠으며 이를 적용한 전체 회귀를 다시 검증한다.

## 로컬 검증 완료

최신 `upstream/devel` `0c4d41320c`를 반영한 `819b3da7d1`에서 최소 글꼴 5종을 노출해 전체 회귀를 재실행했다. 55개 바이너리의 14,365건이 통과했고 기존 건너뜀은 45건이다. #9412의 보완 검사와 #2063의 대형 CellBreak 표 검사도 통과했다. 공식 Native Skia 4,231건, Native·WASM Clippy, workspace 빌드와 전체 타깃 Clippy, 포맷 및 48개 통합 타깃을 확인하는 테스트 구성 검사를 통과했다. 결과는 `output/pr-review/pr9677/extended-final-rust/`에 보존했다.

보호 4,046행은 모두 측정했다. 정본 하한 미달 Native 181쪽(최저 98.64%)과 WASM 34쪽(최저 99.71%)의 점수와 PNG는 동일 조건의 devel과 일치한다. 이 후보의 새 하한 미달은 확인되지 않았다. 원 PR과 동일 브랜치의 수정 허용 설정, 원 기여 head의 조상 관계 및 fast-forward dry-run을 확인했다. 보호값에 대한 이번 PR의 결정과 원격 작업 승인을 받은 뒤 해당 head의 CI와 일반 병합을 진행한다.

## #9682 병합 반영

2026-12-01 KST에 `upstream/devel` `ab6ed87847`이 전진했다. 기여 PR #9612·#9625·#9666·#9674·#9676을 포함한 #9682의 표 조판과 Windows 설치 글꼴 공급을 반영했다. 병합 시뮬레이션과 실제 병합이 충돌 없이 끝났으며 작업 후보는 `4f75b48f71`이다. 직전 `819b3da7d1`의 14,365건 통과 기록과 새 조판 코드의 검증 결과를 구분한다.

새 후보의 Native에서 비인라인·큰 셀 추가 사례 27쪽, 인라인 대조군 11쪽, 원 PR 표본 6쪽이 한컴 인쇄 대비 모두 100.00%였다. `test_visual_sweep_native_webfonts.py` 17건을 통과했다. WSL에서 Fontconfig가 없는 조건을 재현하고 실제 Windows 11 설치 글꼴 폴더를 공급해 Arial과 Times New Roman이 탐색되는 것을 확인했다. WSL의 Windows 실행 파일 호출은 Exec format error로 종료됐고 Windows Python 직접 실행은 #9682의 Windows 검증 기록을 참고한다.

새 기준과 후보의 빌드 SHA, #9682 출력 보존, 보호 전쪽 및 필수 검사 결과는 `output/pr-review/pr9677/after-9682-*/`와 대응 로그에 기록한다.

#9682 반영 뒤 브라우저 WASM의 추가 사례 27쪽·인라인 대조군 11쪽·원 PR 표본 6쪽도 한컴 인쇄 대비 모두 100.00%였다. 브라우저에서 본문과 셀의 원래 일반 여백을 유지했다. 큰 셀의 첫 쪽 앞뒤 문장과 둘째 쪽 일곱 문단의 소속은 HWP·HWPX 왕복 저장 후에도 같았다.

#9682의 공개 독립 인쇄 입력 6개에서 최신 devel과 후보의 Native PNG 28쌍, fresh WASM PNG 28쌍을 쪽별로 확인했다. 전부 같았다. 이 대조에는 로고와 앞 간격이 있는 문단의 이월, 빈 앵커 뒤 표, 상주시 표, 반복 머리행, 장식 표, 회전한 중첩 묶음이 포함된다.

정본 Native·WASM 각각 2,023쪽을 전부 다시 측정했다. Native 181쪽 및 WASM 34쪽의 하한 미달은 최신 devel과 수치 및 PNG가 전부 같다. 두 편람은 양쪽의 각 383쪽에서 하한을 충족했다. sample10은 연결 그림 세 개를 공급한 WASM 763쪽이 모두 하한을 충족했다. 중첩 표는 양쪽에서 같은 전쪽 캡처로 확인해 17쪽 모두 동일했다. 수치와 해시는 `after-9682-protected-candidate/`, `after-9682-protected-native-crosscheck.log`, `after-9682-protected-wasm-base-final.tsv`에 보존했다.

후보 `4f75b48f71`의 전체 Rust 회귀 14,379건을 통과했고 기존 건너뜀은 45건이다. 공식 Native Skia 라이브러리와 21개 통합 모듈의 4,231건도 통과했다. Native·WASM Clippy, workspace 빌드와 전체 타깃 Clippy, 포맷 및 테스트 구성 검사까지 통과했다. 전체 명령의 종료 코드와 로그는 `after-9682-full-rust/`에 있다. 이 검토 기록을 포함한 최종 커밋은 검증한 제품과 테스트 소스를 유지하며, 최신 devel과의 병합 시뮬레이션에서 충돌이 없다.

## 병합 확인

- [원 PR #9677](https://github.com/edwardkim/rhwp/pull/9677) · [승인 리뷰](https://github.com/edwardkim/rhwp/pull/9677#pullrequestreview-6122301489) ·
  [병합 커밋](https://github.com/edwardkim/rhwp/commit/69ec365cf5810c30a85a5eabd6d4624c1132ccae)
- 병합 직전 기준 `ab6ed8784793ca1b741574fb865a3af4f568d73b`, 원 PR head `0eaed32af22448578de72c6de5fe3767698943e7`, 병합 tree `f30e952b2d5a3e520b903990d37d73363f508162`.
- 원 기여 커밋의 조상 관계와 기여자의 fork 브랜치 유지 여부를 원격에서 확인했다.
- 작업지시자는 2026-12-01 KST에 기존 보호값 차이 215행의 한정 수용과 기존 PR 일반 병합·후속 처리를 승인했다.
  새 하락·누락과 검사 실패에 예외를 적용하지 않았다.
- 작업 시간 자료 갱신은 성공했고 묶음 B–E의 검증된 시간 자료를 `ci-metrics/nextest-target-durations`의 `f8b664012a`에 게시했다. [실행](https://github.com/edwardkim/rhwp/actions/runs/46535537855)
- GitHub에 자동 종료 대상으로 연결된 이슈는 없다.

| GitHub 검사 | 결과 |
| --- | --- |
| Build & Test | [성공](https://github.com/edwardkim/rhwp/actions/runs/46529318923/job/142259796046) |
| Native Skia tests | [성공](https://github.com/edwardkim/rhwp/actions/runs/46529318923/job/142239718360) |
| Lint (fmt, clippy, WASM check) | [성공](https://github.com/edwardkim/rhwp/actions/runs/46529318923/job/142239718356) |
| Frontend package gates | [성공](https://github.com/edwardkim/rhwp/actions/runs/46529318923/job/142239718549) |
| Canvas visual diff | [성공](https://github.com/edwardkim/rhwp/actions/runs/46529318623/job/142238825855) |
| CI Impact Policy | [성공](https://github.com/edwardkim/rhwp/actions/runs/46535414194) |
| Analyze (rust) | [성공](https://github.com/edwardkim/rhwp/actions/runs/46529318815/job/142239746568) |
| Analyze (actions) | [성공](https://github.com/edwardkim/rhwp/actions/runs/46529318815/job/142239746497) |
| Analyze (python) | [성공](https://github.com/edwardkim/rhwp/actions/runs/46529318815/job/142239746473) |
| Analyze (javascript-typescript) | [성공](https://github.com/edwardkim/rhwp/actions/runs/46529318815/job/142239746554) |
| adapter inter-diff | [성공](https://github.com/edwardkim/rhwp/actions/runs/46529318952/job/142239136788) |
| prop roundtrip | [성공](https://github.com/edwardkim/rhwp/actions/runs/46529318748/job/142239153066) |

## Merge 후 contributor PR comment 계획

semanticist21님의 HWP 그림자 몫과 기울인 외곽 계산 기여에 감사하고 원 PR의 일반 병합 결과를 전달한다.
기존 HWP 여백 손실을 막기 위해 파일의 여백 출처를 보존하고, 셀의 인라인 높이·비인라인 용지 좌표와
큰 단일 셀 이월을 독립 한컴 Print를 근거로 보완했다는 점을 설명한다.

원 기여의 한컴 그림자·전단 및 크기·기울인 외곽 HWP/HWPX 6개 각각의 1쪽을 Native Skia 검토·overlay
두 이미지씩 표시한다. [비교 목록](../assets/pr9677/README.md)과 [실측 TSV](../assets/pr9677/pages.tsv)를
연결한다. 브라우저 WASM과 추가 두 대조군의 이미지도 같은 목록에서 볼 수 있다. 원 표본 6쪽의
raw 표시값은 양쪽 100.00%이며, 내용 픽셀 자동 보조값은 raw 실루엣과 구분한다. 표본 쪽수와
그림자 방향, 도형 좌표, 여백과 후속 문단의 쪽 소속을 직접 판독했다. 보호 4,046행의 판정과 이번
PR 한정 수용 215행을 기록한다. PNG는 자산을 담은 운영 기록 커밋으로 고정한다.
