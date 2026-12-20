# #6805 쪽 제한 자리차지 그림의 저장 띠 원점 복원

## 원인과 변경

[단계 1 분석](../working/task_m100_6805_stage1.md)에서 확인한 바와 같이, 같은 저장 띠 원점을 계산할 때 음수 세로 오프셋을 가진 그림을 제외했다. 쪽 영역 안에 제한하는 개체의 실제 paint는 해당 음수 오프셋을 0으로 소비한다. `stored_own_band_first_line_origin_hu`에서 기존 `body_para_topbottom_vertical_offset_hu`를 재사용한다. 이번 입력은 문단 11부터 실제 저장 쪽 되감김을 따르게 되며 그림이 원래 2쪽에 배치된다.

## 독립 시각 비교

공개 익명화 원본과 한컴 2020 Hancom PDF Print 6쪽은 [영수증 및 전쪽 증적](../pr/assets/issue6805/README.md)에 기록했다. Native/fresh WASM 전쪽 최저 99.96%, 1·2쪽 모두 100.00%. 기존 정상인 나머지 쪽도 동일하다. 독립 PDF 이미지 bbox 96 DPI 환산값 ±1px 고정 검사로 페이지 소속과 위치를 잠갔다.

권위 있는 정본 보호 TSV 전 24종을 Native 및 fresh WASM에서 검사했다. 48 데이터셋·5,264쪽 모두 공식 표시값 동일, 상승 0, 하락 0, 누락 0. 기여자 공통 보호 4문서 × 두 backend 모두 100.00%. [보호 비교](../pr/assets/issue6805/protected/comparison.json), [기여자 공통 검사](../pr/assets/issue6805/contributor-gate/comparison.json).

## 회귀와 환경

최종 제품 변경 및 신규 fixture 진단 등록 후 최소 글꼴 Mac 환경에서 release-test 전체 15,445 PASS / 0 FAIL / 46 skip. 격리는 CoreText 추가 설치 사용자·공유 글꼴 접근 및 font service 조회를 제한하고 시스템 글꼴은 보존하는 sandbox-exec 프로필로 확인했다. 새 HWPX 원본을 `RHWP_SECURITY_SWEEP_SAMPLES_JSON`에 명시해 보안 코퍼스 검사도 실제 실행했다.

첫 전체 실행에서 새 원본의 기존 진단 때문에 실패한 두 래칫을 독립 기준판에서 재측정했다. 두 판의 실제 진단 위치·bbox·건수는 완전히 동일하고 4쪽 실제 글자는 한컴 Print에서 용지 안에 있다. 원인 없는 증가 차폐 없이 신규 입력의 두 진단 행(각1건)과 독립 정답지 6/6을 등록했다. [진단 증적](../pr/assets/issue6805/layout-anomaly-comparison.json).

Native Skia 라이브러리와 CI의 release-test 통합 모듈 21개 모두 실행 결과 4,257 PASS / 0 FAIL / 12 ignored. Mac fresh WASM `CARGO_TARGET_DIR=target/pr-review CARGO_BUILD_JOBS=8 scripts/wasm-pack-locked.sh --target web --out-dir pkg --no-opt` 성공. GitHub Docker 최적화 빌드는 CI에서 별도로 확인한다.

fmt, Native·WASM Clippy, workspace build 및 all-target Clippy, suite manifest, diff check 모두 exit 0. [최종 실행 결과](../pr/assets/issue6805/validation.json).
