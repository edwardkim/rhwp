# PR #10884 · 반복 그림 PDF 검증

[입력·빌드 식별](provenance.json) · [실행별 시간과 해시](runs.tsv) · [쪽수·제목·그림 구조·바이트 비교](results.json) · [전쪽 비교](comparison.tsv) · [요약](summary.json) · [1·3·24쪽 불일치 좌표 통계](details.json)

내보내기는 `RHWP_WEBFONT_OFFLINE=1 rhwp export-pdf <입력> --backend svg --profile print --compat <세대> --output <PDF>`로 실행했다. 편람은 2024, 나머지는 2022다. 실행 순서는 매번 교대로 바꿨다. 다른 검증과 병행한 시간·최대 상주 메모리는 참고용이다.

[공식 인쇄 기록](../../../issue_10409_raster/receipts.json)은 HWPX 원본의 Hancom 2020 Print 24쪽이다. HWP5는 변환한 추가 관계 검사에만 사용했다. Native 및 fresh WASM Canvas는 독립 Print, 96 dpi, 2022 호환 세대에서 직접 PNG를 생성했다. SVG 호환 PDF는 양쪽 PDF를 각각 PDFium으로 래스터화했다. 파일의 `installed_sha256`은 설치본의 해시이며 모든 글리프의 실제 선택을 뜻하지 않는다.

| 경로 | 원 제출 | 기준 | 후보 | 첫 그림 쪽 | 무그림 쪽 | 마지막 그림 쪽 |
|---|---|---|---|---|---|---|
| native | [원 PR](../../../issue_10409_raster/candidate/native-silhouette.tsv) | [기준](native/base.tsv) | [후보](native/candidate.tsv) | [나란히](native/review-001.png) · [겹침](native/overlay-001.png) | [나란히](native/review-003.png) · [겹침](native/overlay-003.png) | [나란히](native/review-024.png) · [겹침](native/overlay-024.png) |
| wasm | [원 PR](../../../issue_10409_raster/candidate/wasm-silhouette.tsv) | [기준](wasm/base.tsv) | [후보](wasm/candidate.tsv) | [나란히](wasm/review-001.png) · [겹침](wasm/overlay-001.png) | [나란히](wasm/review-003.png) · [겹침](wasm/overlay-003.png) | [나란히](wasm/review-024.png) · [겹침](wasm/overlay-024.png) |
| svg | [원 PR](../../../issue_10409_raster/svg-export-silhouette.tsv) | [기준](svg/base.tsv) | [후보](svg/candidate.tsv) | [나란히](svg/review-001.png) · [겹침](svg/overlay-001.png) | [나란히](svg/review-003.png) · [겹침](svg/overlay-003.png) | [나란히](svg/review-024.png) · [겹침](svg/overlay-024.png) |

## 병행 부하와 처리 시간

[실행별 자원 사용](cpu.tsv)은 macOS `/usr/bin/time -l`의 초 단위 값이다. `user`는 사용자 모드 시간, `sys`는 시스템 모드 시간이다. `CPU`는 같은 실행의 두 시간을 더한 뒤 중앙값을 냈다. `wall`은 해당 도구 자체가 보고한 경과 시간이고 `runs.tsv`에는 호출자가 관찰한 전체 경과 시간을 따로 담았다.

| 입력 | 실행/판 | wall | user | sys | CPU |
|---|---:|---:|---:|---:|---:|
| repeat | 6 | 8.905→10.000 | 0.495→0.380 | 1.120→1.095 | 1.610→1.475 |
| hwp | 1 | 9.770→10.860 | 0.480→0.350 | 1.000→1.010 | 1.480→1.360 |
| handbook | 1 | 593.210→169.710 | 60.640→33.390 | 131.230→70.640 | 191.870→104.030 |
| text | 1 | 132.190→160.190 | 26.110→32.550 | 85.360→92.920 | 111.470→125.470 |

Studio 호환 내보내기의 반복 그림 HWPX 6쌍에서 CPU 소비 중앙값은 줄었지만 이 장비의 경과 시간 중앙값은 늘었다. 컴파일·회귀·인쇄 검증이 동시에 실행되어 CPU를 기다린 시간과 파일 입출력이 포함된다. 제출자의 벽시계 단축 비율을 이 환경에서도 재현했다고 해석하지 않는다.

`handbook`의 `LAYOUT_OVERFLOW` 경고는 각각 52·52건이다. 경고의 순서와 내용이 같다. 양쪽에서 웹폰트 준비 경고가 같았다. -윤고딕120, -윤명조120, -윤명조140, Dinbol, Yoon가변 윤명조 120_TT. 이 측정은 같은 입력에서 캐시 변경 전후의 내보내기 비교에만 사용한다.

`text`의 `LAYOUT_OVERFLOW` 경고는 각각 0·0건이다. 경고의 순서와 내용이 같다. 이 측정은 같은 입력에서 캐시 변경 전후의 내보내기 비교에만 사용한다.

첫 시도의 편람 내보내기는 측정 래퍼의 1,200초 한도를 넘겨 집계에서 제외했다. 반복 그림 HWP·HWPX의 성공한 14회는 해시를 확인해 재사용하고 편람·장문만 따로 실행했다. 편람은 각 1회로 속도 개선을 추정하지 않았다.
