# #6565 같은 저장 줄의 인라인 표 배치 복원

## 원인과 변경

[단계 1 분석](../working/task_m100_6565_stage1.md)에서 확인한 같은 저장 줄의 세 표는 저장 줄의 높이와 폭을 공유한다. 기존 저장 TAC 계획은 동일 소유 줄을 거부하여 표의 높이를 개별 가산했고 마지막 표를 다음 쪽으로 밀었다. 유효한 저장 줄과 실제 표 외곽이 일치하는 경우에만 그룹을 수용하고 기존 정렬 규칙에서 그룹 전체 폭 및 개별 pen을 계산한다. 일반 재조판 대조군은 기준 및 후보의 Native PNG가 동일하다.

## 독립 시각 비교

같은 구조로 만든 합성 입력을 한컴 2020에서 재저장했다. 실제 제보 원본의 확보 범위와 독립 Print 영수증은 [증적 목록](../pr/assets/issue6565/README.md)에 기록했다. HWPX/HWP 두 형식에서 2쪽을 1쪽으로 복원했다. 비교 가능한 기준 1쪽의 Native 및 fresh WASM 10.98%가 각각 100.00%로 상승했다. HWPX의 독립 PDF 네 표 경계를 96 DPI로 환산하여 ±2px 고정 회귀를 등록했다. 새 입력의 layout-anomaly는 기준과 후보 모두 본문·용지 넘침과 글자 겹침이 0건이고 쪽수 원장에는 독립 Print 1쪽을 등록했다.

최신 base `aeab5b859e14029ab97ca4831d0ea242f253c485`에서 추가 반영된 #6805 원본 전 6쪽의 두 backend 공식 표시값을 보존했다. 보호문서 24종 Native 및 fresh WASM 48개 데이터셋 총 5,264쪽의 공식 두 자리 표시값은 모두 동일하며 상승·하락·누락 0쪽이다. 후보 전쪽 TSV는 현재 upstream/devel의 공식 원장과 SHA-256까지 동일하다. 공개 글꼴 공급으로 기여자 공통 보호 8/8에 통과했다. [보호문서 비교](../pr/assets/issue6565/protected/comparison.json) · [기여자 공통 검사](../pr/assets/issue6565/contributor-gate/comparison.json).

## 회귀와 환경

최소 글꼴 Mac 환경에서 release-test 전체 nextest 15,446 PASS / 0 FAIL / 46 skip. 추가 설치 사용자·공유 글꼴 파일 및 CoreText 글꼴 서비스 접근을 제한하는 sandbox-exec 프로필에서 시스템 기본 글꼴을 보존했다. CoreText 조회 결과는 일반 910 family, 격리 175 family다. 신규 독립 HWPX 입력을 보안 코퍼스 검사에 명시해 통과했다.

macOS 로컬 fresh WASM `CARGO_TARGET_DIR=target/pr-review CARGO_BUILD_JOBS=8 scripts/wasm-pack-locked.sh --target web --out-dir pkg --no-opt` 성공. Docker 최적화 패키지는 GitHub CI에서 확인한다.

Native Skia 라이브러리 및 CI의 release-test 통합 모듈 21개를 실제 실행한 합계는 4,257 PASS / 0 FAIL / 12 ignored다. fmt, Native·WASM Clippy, workspace build, workspace all-target Clippy, suite manifest 및 diff check 모두 exit 0. [검증 실행 결과](../pr/assets/issue6565/validation.json).
