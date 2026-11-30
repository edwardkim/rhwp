# PR #9677 검토 — HWP 도형 그림자 몫과 바깥 여백

## 최종 판정

**머지 보류.** 기존 rhwp가 기록한 HWP를 후보로 열고 HWPX로 저장하면 사용자가 지정한 오른쪽·아래 바깥 여백이 1500에서 617 HWPUNIT로 줄었다. 같은 파일에서 현재 `devel`은 네 방향의 값을 모두 유지했다. 원 PR의 한컴 저장본과 후보가 새로 만든 HWP는 각각 의도한 바깥 여백으로 돌아왔다.

## 접수와 검토 기준

| 항목 | 확인값 |
| --- | --- |
| 원 PR·기여자 | [#9677](https://github.com/edwardkim/rhwp/pull/9677) · semanticist21 |
| 원 커밋 | `29820219b77192bd66842b0e4a870e491acdc3c2` |
| 기준 `upstream/devel` | `2a507e9b823c01585782ec2a3433ffa3ec189a38` |
| 로컬 병합 후보 | `d1758f690a6b704a32f1a7bd11b80673c714067a` |
| 병합 시뮬레이션 | 충돌 없음. 병합 tree `ce6d9b5a54a6cdab185c450b4b2d384bb29dea18`. `git diff --check` 통과 |
| 원 PR 상태 | 2026-11-30 KST에 Open, `edwardkim` 리뷰 요청 지정과 같은 head를 확인. 직접 연결된 자동 종료 이슈 0건 |
| 원 PR CI | 확인 시 성공 29개, 대기 4개, 건너뜀 5개. [검사](https://github.com/edwardkim/rhwp/pull/9677/checks) |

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

보완 범위는 한컴 저장본의 그림자 몫과 기존 rhwp에서 입력한 일반 여백을 함께 보존하는 읽기·쓰기 계약이다. 기존 파일의 수치만으로 여백의 출처를 추정하면 두 경우가 겹친다. 한컴 원본과 기존 rhwp HWP를 각각 읽고, 편집과 HWP·HWPX 반복 저장에서 원래 여백을 유지하는지 검증해야 한다. 본문과 표 셀의 속성 편집도 검증 대상이다. 후보의 재계산 호출이 본문 쪽에만 추가되어 있는 점을 코드에서 확인했으며 셀 경로의 실행 결과는 미검증이다.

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
- 전체 Native Skia·fresh WASM Visual Sweep, 편람과 보호 문서 검증은 미완료다. 검증 증거로 사용한 두 소스의 SHA, 인쇄 영수증 요약, 재현 스크립트와 실측은 기본 저장소의 `output/pr-review/pr9677/`에 보존했다. `print/print-comparison.tsv`, `legacy-roundtrip.log`, `legacy-roundtrip/hwp-record-margins.tsv`, `focused.log`에서 각각 확인할 수 있다.
