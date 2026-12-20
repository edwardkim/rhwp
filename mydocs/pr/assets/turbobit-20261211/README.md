# #10211·#10214 통합 검증 증거

기준은 #10213을 포함한 `devel` `d131c6af67d80621cbc141bc0643f5a6aaf32165`다. 제품 검증 커밋은 `6abbd704f74c68ec2b689b75eafdf02f149812a7`이고, 병합 시뮬레이션 결과는 트리 `d866bcce21ab891ba38553b30be7c1af070bf3fc`다. 두 원 기여의 제출 커밋을 조상으로 보존했다.

## 목표 동작

| 범위 | Native | 브라우저 WASM | 기준과 후보 대조 |
| --- | ---: | ---: | --- |
| 정상 용지·그림 어울림·이월 | 36쪽 | 36쪽 | 점수·PNG·배치 트리 동일. [전쪽 TSV](geometry-comparison.tsv) |
| 미주 문서와 대조군 | 91쪽 | 91쪽 | 점수·PNG·배치 트리 동일. [전쪽 TSV](endnote-comparison.tsv) |
| #10213 KLI 표·뒤 출처 본문 | 1쪽 | 1쪽 | 독립 Print 대비 100.00%, PNG 동일. [TSV](kli-comparison.tsv) |
| 편람 HWPX | 383쪽 | 383쪽 | 점수·PNG 동일, 최저 Native 99.97%·WASM 99.96%. [WASM TSV](handbook-comparison-wasm.tsv) |

최적화 WASM에서 용지 치수와 미주 편집을 HWP·HWPX로 저장하고 재열기를 16회 확인했다. 두 빌드의 각 단계 기록이 같았다. Native CLI에서 미주 문서 4종을 각각 7회 교대로 열었을 때 시간 중앙값이 7.35~9.91% 줄었다. 별도의 최대 RSS 중앙값은 문서별로 72~1,868 KiB(0.09~2.60%) 늘었다. [용지 편집 저장](roundtrip-geometry.json) · [미주 편집 저장](roundtrip-endnote.json) · [시간](endnote-timing.tsv) · [메모리](endnote-rss.tsv)

9월 교육 HWPX의 독립 PDF는 한컴 2024 `13.0.0.4225`의 한컴 PDF 프린터로 인쇄한 23쪽이다. SHA-256은 `1ee09c325a5cbe2fcc1d72ea61e333612e1a4e449af5e37942a6c2200addfa4c`다. 기존 90% 미달 7·9·13·16·19·20·21쪽은 두 소스의 쪽별 점수와 PNG가 렌더러별로 모두 같아 승인한 한정 수용 조건을 충족했다. [기준 Print](../../../../pdf/issue10177/sep-2022-hwpx-hancom2024-print.pdf) · [20쪽 비교](endnote-sep2022-p20.png)

기존 98% 미달은 그림 어울림 문서 6쪽, 10월 교육 HWPX 11쪽, 9월 교육 HWPX의 다른 6·14·22쪽, 미주 간격 HWP 7·21·22쪽에도 확인됐다. 각 페이지는 두 소스의 점수와 출력이 같다. [그림 어울림 비교](geometry-portrait-square-p06.png) · [미주 전쪽 TSV](endnote-comparison.tsv)

## 빌드와 측정 조건

WSL Linux의 Native Skia와 새로 빌드한 브라우저 WASM을 사용했다. 같은 원본과 독립 Print에서 조판 세대·글꼴·96 DPI·색상 경계 보정 전 2px 실루엣 측정 조건을 맞췄다. 그림 어울림과 9월 교육의 대표 비교는 직전 검증과 기준 Print 및 rhwp PNG 해시가 모두 같은 쪽의 확대 그림이다.

| 산출물 | 기준 SHA-256 | 후보 SHA-256 |
| --- | --- | --- |
| Native | `5a5edeee34c6011fba673c761ea4614bc5439bc1c1b2633eb8c1d063eb7245fe` | `81d6c3ad98a355d22548b442e7dfcd4edf63d51b883bcc86930c097bc55f13eb` |
| 최적화 WASM | `b66f556e76d1ada570034ca928bcf64b3ca97a2228d5d1268964f2268be12ff8` | `921b8a2dd5f85a457152d9ae441876d38af95246cad10ce2e82ac56b58384033` |

직전 비교 기준 `aa5cfd86f9`에서 #10201·#10210과 이어 반영된 수식 글리프 동작을 172쪽 확인했다. 이 결과는 그때의 기준에 귀속한다. [직전 기능 보존 TSV](new-devel-comparison.tsv)

## 정본 보호

[공식 보호 TSV](../visual-protected-baseline/final.tsv)의 SHA-256은 `db73d2a0ef0535ee68cb169d99314687166c2edd04c715edd75646d30c377eca`다. 최신 두 빌드에서 문서 24종, Native와 WASM 각 2,632쪽을 측정했다. 5,264개 비교에서 쪽 누락과 두 소스 사이 점수·PNG 차이가 모두 0건이다. 48개 문서·렌더러 조합의 측정 영수증을 빌드마다 검증해 같은 원본, 독립 PDF, 정확한 커밋과 렌더러, 반올림 전 수치 및 글꼴의 순서를 확인했다. [측정 요약](comparison-summary.json) · [공급 파일 해시](protected-supplied-file-checks.tsv)

| 공급 조건 | Native | WASM | 동일하게 재현된 정본 하한 미달 |
| --- | ---: | ---: | ---: |
| 지정 글꼴을 공급한 23종 | 2,023쪽 | 2,023쪽 | Native 223행, WASM 27행 |
| 농업직업교육 보고서의 대체 공급 | 609쪽 | 609쪽 | Native 223행, WASM 203행 |

농업직업교육 보고서의 지정 `MG.TTF`(`7a91c5c5bca026d7a8c4889622e9693ab95faa85794875b3b6c9d4d4a8377ffd`)를 확보하지 못했다. 두 빌드에 `MunhwaGothicStd-Regular.otf`(`2a21cc8f1ec413efbdc5dfbc792724d14bc9345b8ab3e6e39de903ff68de9c62`)를 같은 순서로 공급한 진단의 최저는 Native 92.67%와 WASM 92.55%다. 정본의 기존 하한 미달 676행은 직전 검증과 행별 수치·PNG가 같다. 작업지시자는 2026-12-12 KST에 이 통합에 한해 두 소스에서 같았던 정본 미달 676행과 나머지 목표 미달 8쪽, 농업 보고서의 대체 글꼴 공급을 수용했다. 적용 근거는 두 소스의 해당 쪽 점수·PNG 일치다. [지정 글꼴 전쪽 대조](protected-comparison.tsv) · [대체 공급 전쪽 대조](agri-font-diagnostic.tsv) · [기존 미달 전체](protected-existing-below.tsv) · [목표 98% 미달 전쪽](target-below-98.tsv)

## Rust 검사

후보의 `release-test` 회귀는 14,976건을 실행해 모두 통과했고, nextest가 51건을 건너뛰었다. 집중 검사 9건, `fmt`, 테스트 수집과 단위 테스트 정책, Native·WASM Clippy, workspace build와 all-target Clippy도 통과했다. CI와 동일한 `release-test` Native Skia 라이브러리 58건과 21개 통합 모듈의 220건이 통과했다. [Native Skia 모듈별 건수](native-skia-results.tsv)
