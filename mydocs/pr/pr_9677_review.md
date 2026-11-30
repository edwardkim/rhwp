# PR #9677 검토 — HWP 도형 그림자 몫과 바깥 여백

## 판정

**머지 보류.** 원 제안에서 확인한 기존 rhwp HWP의 바깥 여백 손실은 로컬에서 보완했다. 셀 내 글자처럼 취급하는 도형의 여백·그림자가 행을 늘리는 규칙도 반영했다. 최신 devel을 반영한 후보에서 기존 HWP·HWPX 셀 저장본의 Native 검증을 완료했다. 같은 후보의 fresh WASM, 정본 보호 문서 및 필수 회귀를 검증 중이다.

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

[HWP 5.0 사양 표 69](../tech/한글문서파일형식_5.0_revision1.3.md#표-69-개체-공통-속성)는 이 필드를 네 방향 바깥 여백으로 정의한다. 한컴 표본은 오른쪽·아래 그림자 몫 883을 해당 필드에 저장한다. 후보의 [HWP 읽기 판정](../../src/model/shape/shadow.rs#L287)은 저장 여백이 계산한 그림자 몫 이상이면 이미 몫이 포함됐다고 판단한다. 사용자가 일반 여백에 1500을 입력한 기존 rhwp HWP도 이 조건을 만족해 [HWPX 쓰기](../../src/serializer/hwpx/shape.rs#L1648)가 883을 뺀다. [개체 속성 표시](../../src/document_core/commands/object_ops/common.rs#L351)도 같은 값을 사용한다.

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

이 HWP를 한컴에서 직접 열면 저장 헤더에 그림자 몫이 들어 있다고 해석한다. 사용자가 원래 설정한 1500을 비교할 기준은 HWP 저장 전 HWPX와 그 [한컴 2024 Print](../../pdf/pr9677/legacy-authored-2024.pdf)이다. 보정이 읽은 이전 HWP의 Native·fresh WASM PNG는 보정이 만든 HWP 및 HWPX의 PNG와 각각 바이트 단위로 같았다. 저장 전 HWPX의 Print 대비 두 실행 모두 1쪽 100.00%였다.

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
