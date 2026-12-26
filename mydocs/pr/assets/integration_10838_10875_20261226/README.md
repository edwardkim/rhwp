# 선택 영역과 표·문자·그림 인쇄 통합 검증

| PR | 작성자 | 검토 판정 | 검토 범위 |
| --- | --- | --- | --- |
| [#10838](../../archives/pr_10838_review.md) | anthem82 | 승인 | 저장 줄보다 길게 그려지는 본문을 양방향으로 선택하면 그려진 줄 전체를 강조하고 복사 범위도 유지한다. |
| [#10870](../../archives/pr_10870_review.md) | planet6897 | 메인터너 보정 후 수용 가능 | 인라인 표 다음의 줄과 양각 글자에 대한 기여를 반영했다. 전쪽 대조 중 발견한 기호 폭, 저장 줄, 전화망 그림과 차트의 차이를 추가로 보정했다. |
| [#10871](../../archives/pr_10871_review.md) | jwgo | 메인터너 보정 후 수용 가능 | 다른 문단을 편집할 때 앞 표의 저장 위치를 보존한다. 표 앞에 줄을 넣고 HWPX로 저장할 때 빈 줄 간격을 두 번 더하던 경로도 고쳤다. |
| [#10873](../../archives/pr_10873_review.md) | planet6897 | 메인터너 보정 후 수용 가능 | 이어진 병합 칸이 처음 여는 행의 높이를 보존했다. 추가로 23쪽의 좁은 칸에서 음수 여백이 최소 폭을 넓혀 다섯 줄이 세 줄로 합쳐지던 문제를 고쳤다. |
| [#10875](../../archives/pr_10875_review.md) | planet6897 | 승인 | 글상자 안의 인라인 사진 8장과 표 뒤의 본문이 각각 칸 정렬과 실제 점유 높이를 따른다. 두 문서 모두 별도 코드 보정 없이 통과했다. |
| [#10876](../../archives/pr_10876_review.md) | planet6897 | 메인터너 보정 후 수용 가능 | 제목을 다음 본문과 함께 넘기는 원 변경을 반영했다. 두 인쇄본의 목차, 각주 앞 간격, 제목 기호와 서명선의 잔여 차이를 함께 보정했다. |

코드는 `ea5ea3ba2784ec74f8772f3d6a2db9b094fb9148`에서 측정했다. 원 PR별로 [측정한 코드와 바이너리 SHA-256](builds.tsv)을 고정했다. 최초 devel은 `87049403ba32bc0957f747955f3feed39730cb74`, 리베이스 기준은 `55b98d26fb3a56e394f838d21b570ae1662c2e66`다. [메인터너 분석](analysis.md)은 원인이 확인된 순서로 기록했다.

## 쪽별 판정

| 출력 | 검사한 쪽 | 최저 | 100% | 상승 | 하락 |
| --- | --- | --- | --- | --- | --- |
| native | 1145 | 98.04% (gne 1쪽) | 786 | 207 | 0 |
| wasm | 1145 | 98.06% (gne 1쪽) | 791 | 208 | 0 |

[쪽별 비교](pages.tsv) · [문서별 최저와 해시](claim-summary.tsv) · [입력과 PDF](documents.tsv) · [TSV 원본·크기·생성자](tsv-provenance.tsv) · [비교 이미지](images.tsv) · [대표 쪽 측정값](panel-metrics.tsv)

31개 비교 조합을 Native와 새로 빌드한 WASM에서 측정했다. 같은 문서의 두 인쇄본과 편람 HWPX 383쪽 대조를 포함한다. 이 중 편람은 보호문서 측정을 그대로 썼다. 평균으로 판정하지 않고 96dpi PDFium의 2px 이웃 raw 실루엣 일치율을 쪽별로 소수점 둘째 자리까지 표시했다. 최종값은 전쪽 실행 결과다. RGB 또는 벡터의 완전 일치를 뜻하지 않는다.

- `submitted`는 제출 TSV에 실제로 있는 값이다. `original`은 원 PR을 같은 입력·인쇄본·글꼴 조건으로 다시 측정한 값이며 `candidate`는 통합 후 값이다. `base`는 최초 비교용 devel 빌드다. 별도 최초 빌드가 없는 편람은 그 칸을 비웠다.
- [제출표보다 낮은 76건](submission-differences.tsv)을 따로 검토했다. 같은 환경의 원 PR과 통합 후보끼리 비교한 결과 72건은 [RHWP PNG의 SHA-256](identical-inputs.tsv)까지 같았다. 쪽별 하락은 없었다. [설계용역 21쪽의 글꼴 비교](design/all.tsv)에서는 각 조건의 전쪽 결과를 분리했다.
- 전쪽 실행과 달리 발췌 검사에서는 작업자별로 공급되는 글꼴 구성이 달라질 수 있다. [설계 6쪽과 주간업무 4·10쪽](wasm-selection-delta/README.md)은 각각 전쪽 측정값을 채택했다. 검출 항목은 별도 상세 검사의 결과로 대표 60건 모두 0개였다. 색상과 글자 가장자리의 차이는 오버레이를 함께 보아야 한다.

최초 devel 측정값보다 낮은 2행은 [쪽별 대조](pages.tsv)의 base와 candidate 열로 구분했다. 최대 차이는 0.01%p다.

## 검증 입력

- [인쇄본 16개](print-references.tsv)는 지정한 MCP의 데스크톱 한컴 PDF 프린터로 한 쪽씩 인쇄한 8개(2020)와 8개(2024)다. 기존 Creator Hwp 2022의 인쇄본을 교체할 때는 2024를 썼다. interview는 2010 저장본에 맞게 2020으로 다시 만든 인쇄본으로 대조했다. 편집 HWP 6개는 버전 확인 뒤 2020으로 인쇄했다. 내보내기 호환 값 2022는 인쇄 제품명이 아니다.
- 검증에 쓴 저장소 원본과 PDF는 [경로와 SHA-256](documents.tsv)으로 대조한다. 인쇄본, 편집본과 [선택용 HWPX 9종](selection-inputs.tsv) 중 합성한 6종은 코드 측정 후 증적 커밋에 추가했다. [편집본 인쇄와 측정 파일의 연결](form-evidence/sources.tsv)을 포함해 입력 파일과 증적의 Git 바이트를 확인한다.
- 전쪽 TSV는 `claims/<문서 키>/<native 또는 wasm>/` 아래 `base.tsv`, `original.tsv`, `silhouette.tsv`다. [기호 공급 설정](environments/)은 fin·w24·toc에 사용했다. 일반 실제 사용자 글꼴 환경에서 시각 검증을 수행했다. 최소 글꼴 격리는 회귀 테스트에만 적용했다.

## #7091 전화망 그림

`tests/fixtures/issue_7091/pr7091-sample11-candidate-hancom.hwpx`는 공식 보호문서 24종과 별도로 검사했다. 50쪽에는 직전 묶음 그림의 회전한 사각 그라데이션이 다음 줄 반각 연결선 문자 이미지와 겹치는 부분이 있다. 한컴 2020 인쇄 경로만 이 교차 영역을 그리도록 바꿨다. 2024 인쇄와 화면은 바꾸지 않았다. [회귀 검사](../../../../tests/cases/issue_7091_collapsed_group_frame.rs)에서 네 영역과 경계를 확인한다.

| 출력 | 원 PR | 중간 보정 | 최종 | 151쪽 최저 | 보정 후 |
| --- | ---: | ---: | ---: | ---: | --- |
| Native | 81.55% | 97.22% | 100.00% | 98.33% | [비교](claims/pr7091/native/review_050.png) · [오버레이](claims/pr7091/native/overlay_050.png) |
| WASM | 81.54% | 97.20% | 100.00% | 98.31% | [비교](claims/pr7091/wasm/review_050.png) · [오버레이](claims/pr7091/wasm/overlay_050.png) |

[모뎀 아래 네 영역의 채움 픽셀](7091-check.tsv) · [중간 Native](7091-before-native-overlay.png) · [중간 WASM](7091-before-wasm-overlay.png). 중간 보정본과 비교하면 양쪽 모두 50쪽만 달라졌다.

## 편집과 실제 화면

- [#10838 선택과 복사](selection-evidence/README.md)는 Node 54/63 → 63/63, Studio 드래그 22/28 → 28/28이었다. Chrome에서 로컬 글꼴 감지 후 세 문서의 6개 쪽을 Canvas2D와 CanvasKit으로 각각 열어 [요청과 실제 출력 경로](selection-evidence/studio-renderers.tsv)를 대조했다.
- [#10871 표 위치](form-evidence/README.md)는 원 PR과 열기·입력 취소 44행, 편집본 6개 21쪽의 Native·WASM 42행, 두 차례 연속 저장 80건을 검사했다. 편집 직후와 재열기의 점수 차이는 0행이다. 별도로 [HWPX 형식 전환](format-conversion/cross-format.tsv)에서 첫 쪽 Native 60.53 → 100.00%, WASM 60.63 → 99.99%를 확인했다.
- [#10881 PDF 대조](pdf-preservation.tsv)는 리베이스 기준과 통합 후보에서 호환 2022의 SVG 인쇄 경로로 출력했다. 여섯 PDF 총 2,607쪽의 파일 해시와 추출한 텍스트 해시가 각각 동일했다.

## 보호문서와 회귀

[공식 기준](../visual-protected-baseline/final.tsv) SHA-256 `ee6024fe67c8054d9e68d0156bb074f9e9d55ee2fa2c15cef32c2af77432172a`와 [대조](protected/all.tsv)한 24종 × 두 출력 경로, 총 5,264행 중 하락 0건, 상승 0건이었다. [문서별 집계](protected/summary.tsv)와 전쪽 측정 TSV를 함께 보존했다. sample10의 WASM 연결 그림 세 개를 공급했다. 편람은 보호문서와 별개로 중복 실행하지 않았다. 기여자 공통 검사 4종 × 2경로 모두 통과했다.

- macOS에서 검토용 target을 분리했다. `scripts/wasm-pack-locked.sh --target web --out-dir <빌드 디렉터리> --no-opt`와 `wasm-opt -O`를 사용한 로컬 빌드다. Docker 빌드는 실행하지 않았다.
- `scripts/visual_sweep.py --file-target <키> <원본> <PDF> --rhwp-bin <빌드> --compat <호환> --dpi 96 --silhouette-only`로 전쪽을 검사했다. WASM에서는 `--wasm-pkg`를 지정했다. 쪽과 경로마다 [문서별 집계](claim-summary.tsv)의 호환 설정과 글꼴 공급을 사용했다.
- 격리된 macOS에서 최초에는 상위 ttfs 디렉터리 메타데이터 조회까지 차단해 PDF 글꼴 공유 검사가 실패했다. 번들 글꼴의 경로 확인을 허용한 뒤 같은 바이너리로 실패 원인을 분리했다. 개인 글꼴은 차단하고 다시 검사했다.
- `cargo nextest run --locked --cargo-profile release-test --tests --test-threads 5 --no-fail-fast`로 집중 120건 및 전체 16,178건이 통과했고 전체 실행에서 43건을 건너뛰었다. Native Skia와 워크플로 목록 대조, Rust fmt·Clippy 세 경로·워크스페이스 빌드·문서 테스트·release 빌드 및 라이브러리 검사도 통과했다. Studio는 후보와 소스가 동일한 시점의 타입 검사·테스트 결과를 재사용했다. 3,079건 통과, 2건 건너뜀.
