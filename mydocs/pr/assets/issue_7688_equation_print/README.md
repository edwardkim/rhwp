# 수식 글꼴 수정 후 최신 개발 버전과의 비교

[이슈 #7688](https://github.com/edwardkim/rhwp/issues/7688) · [원인과 수정 전후 판독](../../../report/task_m100_7688_report.md) · [인쇄 창 비교](../../../report/assets/issue7688-equation-print/comparison.png)

## 실행 조건

[기준 소스](https://github.com/edwardkim/rhwp/commit/69efa5927189d0601b3902212e0664fe220eaad8)와 [보완 소스](https://github.com/edwardkim/rhwp/commit/8952315c6e8e01ab9a49f328b46cde1c2806db32)를 Linux에서 각각 빌드했다. [입력과 독립 인쇄본](datasets.tsv)은 경로와 SHA-256으로 식별한다. 각 행에 조판 세대, 쪽수, 최저값이 나온 첫 쪽, 원본 TSV 해시를 기록했다.

| 빌드 | 기준 `69efa59271` | 보완 `8952315c6e` |
| --- | --- | --- |
| Native Skia | `0c482c37916ea364d4886705c4a96afb741156474fdf07210d34fcd0d7c45ecb` | `b5617125a2b0cd7517aaa2eea32c6f1614b694731a8c0004aee0408f0353cae6` |
| 최적화 WASM | `9ff8398f1a03c90ba87ebca4ad62c9face61ac88dc44641cee065a9a8ef5569c` | `0276d53a1819c5357b712a39311216ed76fe908aa205a2041d12b90708423ac5` |
| WASM 바인딩 | `c933b48a4d48d422388873e349fea34c64889f9d3671495afe5ebf0792526184` | `c933b48a4d48d422388873e349fea34c64889f9d3671495afe5ebf0792526184` |

Native는 `cargo build --locked --profile release-test --features native-skia --bin rhwp`로 빌드했다.
WASM은 Docker Compose의 `wasm` 서비스에서 release 프로필, 코드 생성 단위 16개와 `wasm-opt`를 사용했다. Chrome 159.0.8154.59에서 실제로 불러온 패키지를 확인했다.
`scripts/visual_sweep.py --silhouette-only --dpi 96`에 문서별 `--file-target`, `--compat`, `--rhwp-bin`, `--font-path`를 전달했다. WASM 검사는 `--wasm-pkg`와 지정된 연결 그림을 추가했다. 인쇄 프로필의 색상 경계 보정 전 2px 실루엣을 비교했다. 원본과 PDF의 쪽수, 출력 순서, 반올림 전 점수와 두 자리 표시값, 각 쪽의 PNG를 별도로 확인했다.

## 직접 PNG와 Studio의 차이

한컴 PDF와 대조한 [Native 원문](direct-native-raw.tsv)과 [WASM 원문](direct-wasm-raw.tsv)은 각 입력 TSV에 문서 키를 붙여 합쳤다. [직접 출력 대조](direct.tsv)의 12종 479쪽은 각 렌더러에서 기준과 보완본의 점수·PNG가 전부 같다. [직접 출력용 글꼴](direct-fonts.tsv)은 공급 순서로 기록했다. 브라우저에서는 32 MiB를 초과하는 파일을 제외했다.

| 문서 | 전체 쪽 | Native 최저와 쪽 | WASM 최저와 쪽 |
| --- | ---: | ---: | ---: |
| [10832-2024](../../../../samples/issue9213/labor-survey-2022h1-caption-ladder.hwpx) · [한컴 인쇄](../../../../pdf/issue9213/labor-survey-2022h1-caption-ladder-2024.pdf) | 32 | 99.35% (8쪽) | 99.35% (8쪽) |
| [10843-2020](../../../../samples/issue10791/regulatory-impact-analysis.hwp) · [한컴 인쇄](../../../../pdf/issue10791/regulatory-impact-analysis-2020.pdf) | 40 | 99.50% (13쪽) | 99.43% (13쪽) |
| [equation-inline](../../../../samples/eq-01.hwp) · [한컴 인쇄](../../../../samples/issue7688/reference/equation-inline-2020.pdf) | 1 | 100.00% (1쪽) | 100.00% (1쪽) |
| [fin](../../../../samples/issue8677/1411000-201000007_final_report.hwp) · [한컴 인쇄](../../../../pdf/integration_10838_10875_20261226/1411000-201000007_final_report-2024.pdf) | 111 | 99.38% (109쪽) | 99.38% (109쪽) |
| [image-crop](../../../../samples/pic-crop-01.hwp) · [한컴 인쇄](../../../../samples/issue7688/reference/image-crop-2020.pdf) | 1 | 99.95% (1쪽) | 99.95% (1쪽) |
| [paragraph-basic](../../../../samples/lseg-05-tab.hwp) · [한컴 인쇄](../../../../samples/issue7688/reference/paragraph-basic-2020.pdf) | 1 | 100.00% (1쪽) | 100.00% (1쪽) |
| [paragraph-line-basic](../../../../samples/lseg-01-basic.hwp) · [한컴 인쇄](../../../../samples/issue7688/reference/paragraph-line-basic-2020.pdf) | 1 | 100.00% (1쪽) | 100.00% (1쪽) |
| [pol](../../../../samples/docs1262/police_gender_equality_plan.hwp) · [한컴 인쇄](../../../../pdf/docs1262/police_gender_equality_plan-2020.pdf) | 264 | 99.41% (17쪽) | 99.72% (20쪽) |
| [quote](../../../../tests/fixtures/equation-font-metrics/equation-prime-width-diagnostic-2020.hwp) · [한컴 인쇄](../../../../pdf/equation-font-metrics/equation-prime-width-diagnostic-print-2020.pdf) | 3 | 99.96% (1쪽) | 99.99% (2쪽) |
| [shape-group](../../../../samples/group-drawing-02.hwp) · [한컴 인쇄](../../../../samples/issue7688/reference/shape-group-2020.pdf) | 1 | 100.00% (1쪽) | 100.00% (1쪽) |
| [table-core](../../../../samples/hwp_table_test.hwp) · [한컴 인쇄](../../../../samples/issue7688/reference/table-core-2020.pdf) | 3 | 98.72% (2쪽) | 98.72% (2쪽) |
| [wk](../../../../samples/docs1264/weekly_work_plan.hwpx) · [한컴 인쇄](../../../../pdf/docs1264/weekly_work_plan-2020.pdf) | 21 | 99.17% (2쪽) | 99.17% (2쪽) |

수식 1쪽의 [Native 비교](eq-01-p001-native-review.png)와 [겹침](eq-01-p001-native-overlay.png), [브라우저 비교](eq-01-p001-wasm-review.png)와 [겹침](eq-01-p001-wasm-overlay.png)은 모두 100.00%였다. [Skia 인쇄](eq-01-p001-skia.png), [Studio Canvas2D](eq-01-p001-canvas2d.png)와 [CanvasKit 소프트웨어](eq-01-p001-canvaskit.png)에서 등호·숫자·백분율·분수의 위아래 관계를 확인했다.

직접 출력만으로는 별도 창에 글꼴을 전달하지 못한 문제를 검출할 수 없다. 파일 메뉴의 미리보기와 PDF 프레임에서는 수식 글꼴 공급 시 98.90%에서 99.86%로 개선됐다. 수정 후 글꼴 공급 여부에 따른 PDF 추출 텍스트 차이는 없다. 화면 배율 100%·DPR 1에서 다시 측정한 Studio 42쌍과 인쇄 창·PDF 4쌍은 [앞선 판독](../../../report/task_m100_7688_report.md)의 수정 전후 결과를 각각 재현했다. Studio 42쌍 중에는 수식 글꼴을 제공한 Canvas2D 인쇄 1건에서만 기준과 2,676픽셀이 달랐다. 서로 다른 렌더러의 잉크량 차이와 인용 문자 복원은 해당 보고서에서 구분했다.

## 보호 문서 24종

| 경로 | 비교한 쪽 | 과거 하한 미달 | 하한 초과 | 최저 | 기준과 다른 점수·PNG |
| --- | ---: | ---: | ---: | ---: | ---: |
| [Native](protected-native.tsv) · [측정값](protected-native-raw.tsv) | 2,632 | 419 | 28 | 97.27% | 0 |
| [브라우저 WASM](protected-wasm.tsv) · [측정값](protected-wasm-raw.tsv) | 2,632 | 197 | 10 | 98.82% | 0 |

[공식 정본](../visual-protected-baseline/final.tsv)의 SHA-256은 `ee6024fe67c8054d9e68d0156bb074f9e9d55ee2fa2c15cef32c2af77432172a`다.
[판정 입력](reviewed-pages.json)은 [선행 고정 좌표 검사 목록](../issue_10416_character_lines/reviewed-pages.json)의 1,590행을 포함한다. 이번 변경에서는 절대 위치를 새로 고정하지 않았다. `venv/bin/python -m scripts.visual_sweep_review`에 두 소스 SHA, 두 측정 루트와 판정 입력을 주었다. 글꼴별 하한 조정은 적용하지 않았다.

[공식 판정](numeric-review.json)은 `re_review_required`(종료 코드 1)다. 과거 하한보다 낮은 616행이 전부다. [전체 비교](protected-summary.json)에서 5,264행 모두 두 자리 표시값, 정밀값, PDF 및 렌더링 PNG 해시가 쪽별로 같았다. 새 하락·쪽 누락·90% 미달과 고정 좌표 대상의 98% 미달은 없다. [시행령 13쪽](decree-p013-native-compare.png)의 표에서 글머리표와 괄호 사이가 좁고 본문이 가늘다. [겹침](decree-p013-native-overlay.png)에서 표와 다음 제목의 쪽 소속은 같다. 기준과 보완본의 Native는 모두 97.27%다.

메인테이너는 이번 #7688에서 기준과 점수·PNG가 같은 기존 차이만 수용했다. 정본값과 허용 목록을 유지했다. 공식 조건의 전쪽 하한을 재현하지 못한 실행이므로 하한을 넘은 38행도 새 정본으로 채택하지 않았다.

### 글꼴 공급과 관측 범위

[문서별 글꼴 공급 조건](../../../verification/protected-font-supply/README.md) 1,784건 중 1,704건은 지정 해시, 78건은 허용 해시로 확인했다. [실제 공급 순서와 해시](protected-fonts.tsv)에는 Native가 자동으로 추가한 웹폰트도 포함했다. 두 버전에서 프로그램 목록과 적용된 환경의 해시를 비교했다. `sample10`의 WASM은 연결 그림 3개도 확인했다.

농업직업교육 보고서 두 경로의 52번째 프로그램만 `MG.TTF`(`7a91c5c5bca026d7a8c4889622e9693ab95faa85794875b3b6c9d4d4a8377ffd`) 대신 메인테이너가 허용한 `MunhwaGothicStd-Regular.otf`(`2a21cc8f1ec413efbdc5dfbc792724d14bc9345b8ab3e6e39de903ff68de9c62`)를 사용했다. [이 문서의 로컬 설정](agri-local.json)을 양쪽에 동일하게 적용했다. 각 609쪽의 최소 일치율은 Native 99.28%, 브라우저 99.29%로 기준과 보완본이 쪽마다 같았다.

[대표 쪽 관측 48쌍](probe-audit.tsv)의 공급·등록·관측 기록은 각각 일치했다. Native 자동 웹폰트로 구성된 환경, 지정 글꼴의 대체, 대체 글꼴 기록이나 Canvas 글자 요청이 없는 경우는 공식 관측기가 수용하지 않은 사유를 그대로 남겼다. 관측 0건은 글자별 선택을 확인했다는 의미가 아니다. 과거 차이가 모두 글꼴에서 발생했다고 단정하지 않는다.
