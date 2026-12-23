# #10709 변경 추적 문단 형식 및 저장 조판 보존

[이슈 #10709](https://github.com/edwardkim/rhwp/issues/10709)의 실제 81쪽 서울특별시 도시생태현황도 운영지침 HWPX를 확인했다. 원본은 `samples/issue10709/urban-ecosystem-guidelines.hwpx`이며, 같은 원본을 Windows 데스크톱 한컴 2020 11.0.0.9172의 Hancom PDF로 인쇄한 81쪽을 `pdf/issue10709/urban-ecosystem-guidelines-hwpx-2020.pdf`에 보존했다. 96 DPI, 2022 조판 세대, raw 실루엣 2px 이웃으로 비교했다.

삭제된 문단 끝 표식으로 여러 문단이 이어질 때 살아 있는 마지막 문단의 문단 모양이 최종 문단 형식을 결정한다. 기존 HWP5 ViewText 및 HWPX 변경 추적 처리에서는 첫 가시 문단 모양이 남거나 삭제된 문단의 빈 run이 다음 문단에 남았다. 7쪽의 10pt 빈 문단에 이전 12pt run이 적용되어 다음 본문 위치가 밀렸다. 살아 있는 마지막 문단 형식을 적용하고 삭제된 경계에 남은 빈 run만 제거한다. 첫 문단의 구조와 보존해야 할 원문 run은 유지한다.

별도로 63~64쪽의 캡션이 붙은 1×1 표는 원본에 첫 물리 프레임 43799 HU, 전체 셀 81568 HU를 갖고 있다. 분할 시 저장된 프레임과 남은 셀의 가운데 정렬 공간을 사용해야 한다. 43쪽의 두 그림은 저장된 기준선 0에서 시작하며, 글자 없는 그림 전용 줄은 원래 위쪽 정렬을 유지해야 한다. 두 경우에 원본의 물리 저장 근거가 있는 경계를 복원했다.

## 실측 검증

| 쪽 | 체리픽 직후 Native | 보정 Native | 보정 WASM |
| ---: | ---: | ---: | ---: |
| 2 | 92.85% | 100.00% | 100.00% |
| 4 | 42.85% | 100.00% | 100.00% |
| 5 | 93.00% | 100.00% | 100.00% |
| 7 | 32.64% | 100.00% | 100.00% |
| 8 | 85.13% | 100.00% | 100.00% |
| 10 | 76.35% | 100.00% | 100.00% |
| 43 | 95.47% | 99.97% | 99.97% |
| 63 | 81.11% | 100.00% | 100.00% |
| 64 | 56.09% | 100.00% | 100.00% |

#10710의 OLE WMF 펜 폭 수정과 같은 최종 후보를 사용했다. 81쪽 모두 Native 및 fresh WASM 최저 99.74%이며, 표시값 100.00%는 각각 69쪽과 68쪽이다. 기준 Native보다 떨어진 쪽은 없었다. [Native 전후 TSV](../../../pr/assets/issues-oldest-batch26-20261224/10709-10710/native-before/silhouette.tsv) · [Native 후보 TSV](../../../pr/assets/issues-oldest-batch26-20261224/10709-10710/native-after/silhouette.tsv) · [WASM 후보 TSV](../../../pr/assets/issues-oldest-batch26-20261224/10709-10710/wasm-after/silhouette.tsv).

실제 한컴 2020에서 독립적으로 변환한 HWP·HWPX 2쪽 합성 입력을 추가했다. PDF는 `pdf/issue10709/tracked-format-hwp-2020.pdf`와 `tracked-format-hwpx-2020.pdf`다. 이전 Native 22.25%, 15.47%였던 두 쪽이 양 형식 모두 Native 및 fresh WASM 100.00%로 일치한다. `tests/cases/issue_5169_prefer_viewtext.rs`의 새 회귀에서 살아 있는 문단 모양, 81쪽 수, 7쪽 빈 문단 높이·다음 줄 위치, 두 그림 원점 및 64쪽 프레임 높이를 검사한다. 해당 모듈 및 OLE 집중 회귀 11건 전부 통과했다.

검증 Native 실행 파일 SHA-256 `fe55cc5a9b85a0858cc72724278b31881dc06dcaf1a4bbd7f61dbac30c9262b0`, 호스트 fresh WASM `b2220d86571929ef92ffb44a8f827a12bd0e6aa4ffa7c810ca815f5bd0db5740`. WASM에는 Native 실제 선택 프로그램 31개를 원본 파일·face index로 역추적하고 실제 부가 style을 포함한 47개 기존 파일을 공급했다. 동일 패밀리 전체판과 소형판 중복 공급으로 생긴 등록 제한을 해소했다.

최소 글꼴 전체 회귀에서 원본의 모아 찍기 선언 때문에 새 논리 쪽 기준의 검증 등록 누락을 검출했다. 원본·독립 한컴 Print PDF·Native 및 fresh WASM 전 81쪽 TSV의 SHA-256을 `tests/fixtures/oracle_page_count_verified_references.json`에 등록했다. 같은 전체 회귀 실행 파일과 격리 환경에서 partition 6을 재실행해 70/70개의 쪽수가 일치했다. 제품 구현과 시각 산출물에는 변경이 없다.

새 81쪽 원본의 29쪽에는 본문 영역보다 약 6.61px 높은 표 하단이 기존 렌더러와 후보 모두 똑같이 나타난다. 독립 한컴 Print의 마지막 가로선은 775.192pt(96dpi 환산 1033.589px)이며 후보의 표 하단 1034.653px와 1.064px 차이다. 해당 쪽은 기존 Native, 최종 Native 및 fresh WASM 모두 raw 100.00%다. 실제 인쇄가 보존하는 신규 표본의 기존 하단 경계 1건만 `body_overflow_baseline.tsv`에 등록한다. [실측 좌표와 비교](../../../pr/assets/issues-oldest-batch26-20261224/10709-10710/page29-bottom-print-proof.json).

## 기존 HWP ViewText 표 프레임 보존

전체 회귀에서 #7587의 2구역 9번 문단(표 슬롯 8개 단위와 CR만 있음)의 로컬 저장 줄 정보가 제거되는 것을 확인했다. 기존에는 `vpos=8200`, `lh=63098`, `bl=53633`인 저장 줄을 유지했다. 최종 살아 있는 CR의 문단 모양 ID가 달라졌다는 이유로 물리 프레임을 무효화할 필요가 없었다. 표 제어만 있는 문단은 종결자 교체 시 기존 저장 프레임을 유지하고, 실제 문자 결합이나 다른 구조의 형식 변경은 기존 보정대로 처리한다. #7587 기존 저장·재열기 2건과 #5169 및 이번 81쪽 관련 회귀를 포함한 최소 글꼴 집중 11건이 통과했다.

이 마지막 보정은 HWP5 변경 추적 투영만 변경한다. HWP5 DocInfo의 TRACK_CHANGE(96) 레코드에서 가시성 숨김 `INSERT`/`DELETE`가 있는지 실제 파일 바이트에서 확인했다. 정본 보호 24문서와 원 PR #10717 및 #10713 HWP에는 해당 숨김 레코드가 전부 0개이고, HWPX와 HWP3는 이 HWP5 투영 경로에 들어오지 않는다. [원본별 영향 검사](../../../pr/assets/issues-oldest-batch26-20261224/7587-regression/source-impact-inventory.json). 따라서 이전 제품 후보의 보호 문서 및 원 PR 시각 산출물은 코드 경로가 도달 불가능하다는 근거로 재사용한다. 실제 변경 경로인 #7587 HWP 두 파일과 #10709 합성 HWP의 최종 실행과 시각 비교를 별도로 검증한다.

최종 V4 Native `51301af655ba8a65d01a5f391daf281058e2878c76afedf5336c958046525d21`, 호스트 release no-opt WASM `194d24558ac32aebe223340257c922a8bc91c39f7199e96ec53dae91d5843241`로 #7587 실물과 독립 인쇄용 사본 2개를 각각 재출력했다. Native의 두 쪽은 99.84%·99.94%, WASM은 99.79%·99.94%이며 두 입력의 후보 8행 PNG 모두 이전 정상 출력과 바이트가 동일하다. 문단 모양 ID 0과 저장된 8200 HU 원점·63098 HU 줄 높이·53633 HU 기준선을 함께 보존했다. [최종 실제 출력](../../../pr/assets/issues-oldest-batch26-20261224/7587-regression/actual-visual-comparison.json). #10709의 합성 HWP 2쪽도 최종 Native 및 host release WASM 모두 100.00%다. [최종 합성 HWP](../../../pr/assets/issues-oldest-batch26-20261224/10709-10710/synthetic-v4-hwp/comparison.json).

최종 V4의 host release no-opt WASM으로 실제 HWPX 81쪽을 다시 출력했다. 이전 V3 fresh WASM의 81/81쪽과 raw 표시값 및 PNG SHA-256이 모두 같고 최저 99.74%다. [최종 81쪽 재검증](../../../pr/assets/issues-oldest-batch26-20261224/10709-10710/v4-release-page-comparison.json).
