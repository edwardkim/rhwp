---
kind: investigation
status: historical
canonical: mydocs/manual/pr_review/visual_fixture_evidence.md
last_verified: 2026-12-30
---

# 장기 이슈 3차 조판·편집 대조

조판 8건의 13개 문서 42쪽을 Native Skia와 새 WASM Canvas2D로 각각 대조했다.
한컴 인쇄본과 비교한 84건 중 36건의 점수가 올랐고 48건은 같았다. 최저는 #10859의 재현본 2쪽에서 Native 98.13%, WASM 98.12%였다.
편집 2건의 결과는 [연결 개체 이동](5890/README.md)과 [칸 블록 및 누름틀 명령](8992/commands.tsv)에 별도로 남겼다.

## 문서별 전쪽 최저 일치율

각 수치는 같은 원본과 같은 인쇄본에 대한 기준판 → 수정판의 최저값(%)이다. Visual Sweep의 raw 실루엣(2px 이웃)을 소수 둘째 자리로 표시한 값으로 쪽마다 판정했다.
[쪽별 전후 수치](pages.tsv)에서 출력 PNG와 PDF 래스터의 SHA-256을, [대표 그림 20쌍](figures.tsv)에서 두 경로의 나란히 보기와 오버레이를 찾을 수 있다.
픽셀 일치율과 색상 보정값은 원인 확인에만 사용했다.

| 분석 | 입력 | 쪽수 | Native | fresh WASM | Native 비교 그림 |
| --- | --- | ---: | ---: | ---: | --- |
| [#7666](../../../tech/investigations/oldest3_20261230/7666.md) | hwpx_no_lineseg_square_picture | 3 | [70.77 → 100.00](7666/hwpx_no_lineseg_square_picture/native/silhouette.tsv) | [70.78 → 100.00](7666/hwpx_no_lineseg_square_picture/wasm/silhouette.tsv) | [1쪽](7666/hwpx_no_lineseg_square_picture/native/review_001.png) · [2쪽](7666/hwpx_no_lineseg_square_picture/native/review_002.png) |
| [#7666](../../../tech/investigations/oldest3_20261230/7666.md) | hwpx_stored_lineseg_square_picture | 3 | [100.00 → 100.00](7666/hwpx_stored_lineseg_square_picture/native/silhouette.tsv) | [100.00 → 100.00](7666/hwpx_stored_lineseg_square_picture/wasm/silhouette.tsv) | 대조군 |
| [#10858](../../../tech/investigations/oldest3_20261230/10858.md) | 156436066 | 4 | [84.24 → 98.25](10858/156436066/native/silhouette.tsv) | [84.20 → 98.27](10858/156436066/wasm/silhouette.tsv) | 원문 수치만 공개 |
| [#10858](../../../tech/investigations/oldest3_20261230/10858.md) | widened-group | 1 | [92.92 → 100.00](10858/widened-group/native/silhouette.tsv) | [92.72 → 100.00](10858/widened-group/wasm/silhouette.tsv) | [1쪽](10858/widened-group/native/review_001.png) |
| [#10858](../../../tech/investigations/oldest3_20261230/10858.md) | height-only | 1 | [95.98 → 100.00](10858/height-only/native/silhouette.tsv) | [95.85 → 100.00](10858/height-only/wasm/silhouette.tsv) | 대조군 |
| [#10858](../../../tech/investigations/oldest3_20261230/10858.md) | vertical-scale | 1 | [74.72 → 100.00](10858/vertical-scale/native/silhouette.tsv) | [74.28 → 100.00](10858/vertical-scale/wasm/silhouette.tsv) | [1쪽](10858/vertical-scale/native/review_001.png) |
| [#10859](../../../tech/investigations/oldest3_20261230/10859.md) | title-band-hwp | 2 | [94.59 → 98.13](10859/title-band-hwp/native/silhouette.tsv) | [94.58 → 98.12](10859/title-band-hwp/wasm/silhouette.tsv) | [2쪽](10859/title-band-hwp/native/review_002.png) |
| [#10859](../../../tech/investigations/oldest3_20261230/10859.md) | title-band-hwpx | 2 | [94.59 → 98.13](10859/title-band-hwpx/native/silhouette.tsv) | [94.58 → 98.12](10859/title-band-hwpx/wasm/silhouette.tsv) | [2쪽](10859/title-band-hwpx/native/review_002.png) |
| [#11067](../../../tech/investigations/oldest3_20261230/11067.md) | 17669757 | 2 | [31.85 → 99.44](11067/17669757/native/silhouette.tsv) | [31.89 → 99.44](11067/17669757/wasm/silhouette.tsv) | [1쪽](11067/17669757/native/review_001.png) · [2쪽](11067/17669757/native/review_002.png) |
| [#11068](../../../tech/investigations/oldest3_20261230/11068.md) | 18281413 | 3 | [33.04 → 99.58](11068/18281413/native/silhouette.tsv) | [32.12 → 99.86](11068/18281413/wasm/silhouette.tsv) | [1쪽](11068/18281413/native/review_001.png) · [2쪽](11068/18281413/native/review_002.png) |
| [#11069](../../../tech/investigations/oldest3_20261230/11069.md) | 1690000-200900016 | 2 | [53.47 → 100.00](11069/1690000-200900016/native/silhouette.tsv) | [53.29 → 100.00](11069/1690000-200900016/wasm/silhouette.tsv) | 원문 수치만 공개 |
| [#11077](../../../tech/investigations/oldest3_20261230/11077.md) | 156528652 | 6 | [43.25 → 99.96](11077/156528652/native/silhouette.tsv) | [42.74 → 99.96](11077/156528652/wasm/silhouette.tsv) | 원문 수치만 공개 |
| [#11078](../../../tech/investigations/oldest3_20261230/11078.md) | 40174 | 12 | [52.95 → 98.56](11078/40174/native/silhouette.tsv) | [52.81 → 98.54](11078/40174/wasm/silhouette.tsv) | 원문 수치만 공개 |

## 공개 범위와 독립 재현

비교한 문서 13종 중 9종은 입력과 인쇄본을 함께 제공한다. #10858의 보도자료와 #11069·#11077·#11078의 원문은 연락처나 첨부물의 재배포 범위를 고려해 로컬에만 보관했다. 위 표에는 네 원문의 결과를 그대로 포함했다. 개별 분석에 출처와 공개 범위를 적었다.

#11069·#11077·#11078의 [별도 재현본 3종](reproductions/README.md)은 원문의 사진이나 연락처 없이 만들었다. 이 7쪽은 위 42쪽과 별도로 측정했다. Native와 새 WASM 모두 6쪽은 100.00%이고, #11078의 2쪽은 99.01%다. 회귀 검사는 원문과 같은 배치 조건을 이 재현본에서 확인한다.

## 확인한 차이와 한계

- #7666의 그림 여섯 개는 저장 줄 유무와 관계없이 본문이 좌우로 비켜 간다. 1·2쪽에서 어울림 경계 진단이 남는 위치는 저장 줄이 있는 대조군과 같다. 단 너비가 서로 다르면 첫 단 폭을 다른 단의 줄 나눔에 적용하지 않는다.
- #10858의 원문은 [과학기술정보통신부 보도자료](https://www.korea.kr/briefing/pressReleaseView.do?newsId=156436066)다. 공공누리 표시가 텍스트에 한정돼 원본, 인쇄본, 원문 화면을 제외했다. `local-only`는 이 세 자료를 검증한 로컬 입력의 표시다. 원문 4쪽 비교에는 원문을 사용했고, 공개 그림은 독립적으로 만든 예제에서 뽑았다.
- #10859는 두 재현본 모두 제목 띠 다음에 다른 그림의 높이까지 더하던 문제를 고쳤다. 본문 첫 글자가 인쇄본보다 19px 위에 남는다. [한글에서 다시 저장한 대조군](band-diagnosis.tsv)의 100.00%는 위 표에 사용하지 않았다. 제보자의 18쪽 원문은 파일을 특정하지 못해 7쪽을 확인하지 못했다.
- #11067은 앞 제어가 차지한 줄과 간격을 반영했다. ‘◦’ 뒤 첫 글자의 약 7.3px 가로 위치 차이는 남는다. #11068은 다단의 제목과 표 경계를, #11069는 칸 안 표의 세로 오프셋을 검사했다. #11077의 29번째 행은 5쪽에 남고, #11078의 안쪽 표는 이어지는 쪽에서 세로 오프셋을 다시 더하지 않는다.
- `layout-anomaly`에서 겹침 6건은 사라졌다. 빈 쪽, 용지 밖 이탈, 글자 겹침, 저장 줄 이탈은 양쪽 모두 0건이다. 본문 경계를 넘는 외곽 상자는 7건에서 6건으로 줄었다. [경계 좌표](final-edges.tsv)를 대조하면 그림과 표의 실제 오른쪽 잉크 끝은 PDF와 0~1px 차이다. #11067 1쪽의 빈 구간은 양쪽 모두 잉크가 없어 `-`로 적었다. [기준판](anomaly-base.tsv) · [수정판](anomaly-final.tsv)
- #5890은 본문 연결 개체 한 개를 방향키 명령으로 옮기고 취소한 사례를 확인했다. 5,000회 연속 이동은 이력 한도 시험이다. #8992는 표 크기 변경 12종과 필드 안 이동을 다뤘다. [자동 번호와 캡션, 필드 끝 삽입 등](../../../tech/investigations/oldest3_20261230/8992.md)은 계속 추적한다.

## 재현 조건

[실행 파일과 소스](builds.tsv) · [입력·인쇄본·공급 글꼴](inputs.tsv) · [공개 예제의 PNG 재채점](proof-pairs.tsv)

기준판은 `8929f26835`이며 Native, WASM과 Studio 모두 `e792a51024`에서 다시 검증했다. 수정 전 후보 `9251422cf4`와 전쪽 출력 84건 및 대표 그림 60장의 해시가 같았다. 이 중 원문 화면의 공개를 제한한 20장을 제외하고 40장을 수록했다.
[로컬 빌드와 공개 커밋 대응표](source-map.tsv)에서 빌드에 사용한 `e792a51024`의 제품 코드는 `a3f83c130c`와 같다. 공개용으로 테스트 입력, 회귀 검사, 증거와 문서를 교체하면서 커밋 ID가 바뀌었다. 두 이력의 각 단계에서 `src`, `crates`, `rhwp-studio`, `scripts`, Cargo 설정과 잠금 파일, `build.rs`의 Git 객체가 같음을 확인했다.

한글 2020(11.0.0.9172)에서 Hancom PDF(1.3.0.550)로 인쇄했다.
MCP에는 `--engine 2020`을 지정했다. `--compat 2022`는 rhwp의 조판 호환 설정이다.
기준판과 수정판에서 입력, 인쇄본, 해상도와 문서별 글꼴 목록을 고정했다.
자동 공급한 로컬·웹 글꼴은 1,075~1,076개다. 별도 공급한 글꼴은 156436066에서 1,048개, 17669757에서 1,055개, 40174에서 1,038개다. [세 가지 별도 공급 목록](fonts/)에는 파일명과 SHA-256만 담았다.

```sh
export CARGO_TARGET_DIR=target/pr-review
cargo build --locked -p rhwp-cli --bin rhwp --profile release-test --features native-skia
scripts/wasm-pack-locked.sh --target web --out-dir pkg --no-opt
key=title-band-hwp
for mode in native wasm
do
  set --
  if [ "$mode" = wasm ]; then set -- --wasm-pkg pkg; fi
  venv/bin/python scripts/visual_sweep.py --rhwp-bin "$CARGO_TARGET_DIR/release-test/rhwp" \
    --file-target "$key" "samples/issue10859/$key.hwp" "pdf/issue10859/$key-2020.pdf" \
    --compat 2022 --dpi 96 --page-workers 2 --out "output/oldest3/$mode" "$@"
done
```

WASM은 macOS에서 빌드한 `--no-opt` 결과다. 공개 원본 9종과 독립 재현본 3종은 각 빌드와 경로별로 같은 PNG 쌍을 `--png-pair`로 다시 채점했다.
실루엣 전용 manifest의 `not_evaluated`는 전체 PR 판정이 미실행된 상태를 가리킨다. 전쪽 실행 결과에 쪽별 98.00% 하한을 따로 적용하고 대표 그림 20쌍을 직접 확인했다. 재채점 단계에서는 다시 그리지 않으므로 생성 해상도와 실제 백엔드는 `inputs.tsv`에서 확인한다.

## 추가 대조

[기존 문서의 표와 글상자 대조](controls/README.md)에서 세 문서의 Native·WASM 252건을 확인했다. #7140 중첩 표 39쪽은 두 경로 모두 98.25%에서 100.00%로 올랐고 나머지 250건은 기준판과 PNG 해시가 같았다.

## 보호문서 전쪽 검증

[정본과 로컬 기준판, 최종판 비교](protected.tsv)에는 24종의 2,632쪽을 Native와 새 WASM으로 각각 측정한 5,264행이 있다. 정본과 두 빌드의 표시값이 모두 같고, 같은 경로에서 두 빌드가 만든 페이지 PNG의 SHA-256도 모두 같다. 정본의 글꼴 목록과 쪽별 하한은 유지했다.

- 정본은 [문서별 보호값](../visual-protected-baseline/)과 [공급 목록](../../../verification/protected-font-supply/manifest.json)을 사용했다. Native 최저는 98.81%, fresh WASM 최저는 98.82%였다.
- `scripts/visual_sweep.py`의 `--silhouette-only`로 문서별 지정 공급 조건, 호환 모드, DPI를 고정했다. 편람 HWPX의 Native 383쪽은 전쪽 결과에 포함되므로 같은 검사를 반복하지 않았다.
- `sample10`의 WASM에는 `--linked-image samples/oracle.gif --linked-image samples/rdb02.gif --linked-image samples/s1.jpg`를 추가했다. 1쪽에 로고와 그림 두 장이 있는지 확인했고 두 빌드에서 1쪽은 99.96%로 같았다. 전체 763쪽의 최저는 양쪽 경로에서 99.57%다.

## Studio에서 선택한 렌더러

Chrome의 일반 파일 열기로 42쪽에 대해 Canvas2D, CanvasKit 호환, CanvasKit 기본 모드를 요청했다. 캡처마다 실제 백엔드와 예외 사유, PNG 해시를 확인했다. 이 검사는 인쇄본과의 일치율과 따로 판정했다.

| 글꼴 환경 | Canvas2D | CanvasKit 호환 | CanvasKit 기본 | 각 CanvasKit 모드에서 Canvas2D로 전환 |
| --- | ---: | ---: | ---: | ---: |
| [로컬 글꼴 허용](standard-editor.tsv) | 42 | 39 | 39 | 3 |
| [로컬 글꼴 차단 대조](denied-control.tsv) | 42 | 15 | 15 | 27 |

두 빌드에서 요청별 실제 경로와 전환 사유가 같았다. 로컬 글꼴을 허용한 Chrome은 1,650개 글꼴과 1,316개 이름을 열거했다. 이 상태에서도 #11068의 3쪽에서는 `#신명조`와 `#태명조`를 확보하지 못했다. 화면이 나왔더라도 전환된 쪽은 CanvasKit 직접 실행 건수에서 제외했다. 글꼴 차단 대조군의 화면은 정본 판정에 사용하지 않았다.
