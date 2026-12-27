# 입력과 대조표의 출처

기여자 제출본은 `c8326ef40750b15b3ebb418c40c07dd1e25f9e9f`이며 [쪽별 비교](pages.tsv)의 원 PR 열은 아래 제출 TSV에서 읽었다. 반도체 포럼은 원 PR의 전쪽 제출표가 없어 두 인쇄본의 실측값을 따로 기록하고 원 PR 대비 차이는 N/A로 표시했다.

## 실행물

| 구분 | 코드 SHA | 파일 | SHA-256 |
| --- | --- | --- | --- |
| base | `6bd5ec7e85958a73eb64086b8624e3a4d6e680b6` | `rhwp` | `ac2e85c05623ef434a784ee5edcfeb4eb0ced611b8ed3b96fba3f248971fa33b` |
| base | `6bd5ec7e85958a73eb64086b8624e3a4d6e680b6` | `rhwp.js` | `0290d87f74ab328d4ad45d2b57f15e5837d0cebb190f5a4f72d142e4330ed169` |
| base | `6bd5ec7e85958a73eb64086b8624e3a4d6e680b6` | `rhwp_bg.wasm` | `9a154eefb188f5531bf9407e980a0f0493979acf9f795c89f4b7c2eb3dcbaaf1` |
| candidate | `f6c071c43d161d68b77876be982bd470f93eb013` | `rhwp` | `029352fddaa921f96c71761eb52dda01a8fbee34dd9f18ad26fbaad713fc3b5b` |
| candidate | `f6c071c43d161d68b77876be982bd470f93eb013` | `rhwp.js` | `c0462c4e9fb5364c101731097f4868f9797e291ecb50f49068938141ce069fe7` |
| candidate | `f6c071c43d161d68b77876be982bd470f93eb013` | `rhwp_bg.wasm` | `36261ad9db9c2ac771307837f9b10607f84419f9d66ce669b1b089a1b0a104db` |

## 입력 원본과 한컴 인쇄본

| 대상 | 파일 | SHA-256 |
| --- | --- | --- |
| 10970 | `samples/issue10970/picture-line-over-control-line.hwp` | `665afd46d84257f493d5c8f4e6041d005d95bd27a84534105072c0a90b978ed7` |
| 10970 | `pdf/issue10970/picture-line-over-control-line-2020.pdf` | `9287196cbfb823ef5bca4c91c52b23f8466834cf7b2f82ee7c64e959c5397355` |
| 10971 | `samples/issue10970/oversized-table-after-zero-height-line.hwp` | `6d75d2a5cf7f27a76ac64926a5b5253a89953c6e98ec6c12f59812808896ed80` |
| 10971 | `pdf/issue10970/oversized-table-after-zero-height-line-2020.pdf` | `3586d567c52d637f3da2095f6ecef0d63643928c5c06cfe42a1292d8ae6b43e1` |
| 10972 | `samples/issue10970/overlap-allowed-shape-behind-table.hwp` | `ad42ab800ed7c23334527a85cce8a7a427d180dba448f9ae3f45716ceeaf451c` |
| 10972 | `pdf/issue10970/overlap-allowed-shape-behind-table-2020.pdf` | `bcaa854225434b1c8a768fa3acd8afa1e994b0bdac0d49c410d65d560eb16644` |
| 6928-2024 | `samples/issue6928/148769979_274 반도체포럼 개최(이귀남 최종).hwp` | `111eaf0265a19735feb904cea544235a2046bf891d9b16b886f24cb56798457f` |
| 6928-2024 | `pdf/issue10970/148769979_274 반도체포럼 개최(이귀남 최종)-2024.pdf` | `185bde150c5061dbe93e6072ccb96e9136f4f2d7989dcf34757a7f74cf7d49d0` |
| 6928-2020 | `samples/issue6928/148769979_274 반도체포럼 개최(이귀남 최종).hwp` | `111eaf0265a19735feb904cea544235a2046bf891d9b16b886f24cb56798457f` |
| 6928-2020 | `pdf/issue10970/148769979_274 반도체포럼 개최(이귀남 최종)-2020.pdf` | `5e3488866f419591c37b29f43054477b806cf37be1a8fbac8f403780642661a6` |

| 대상 | 제작 제품 | 인쇄 드라이버 | PDF 버전 | 쪽수 |
| --- | --- | --- | --- | --- |
| 10970 | Hwp 2020 11.0.0.9172 | Hancom PDF 1.3.0.550 | 1.4 | 1 |
| 10971 | Hwp 2020 11.0.0.9172 | Hancom PDF 1.3.0.550 | 1.4 | 1 |
| 10972 | Hwp 2020 11.0.0.9172 | Hancom PDF 1.3.0.550 | 1.4 | 3 |
| 6928-2024 | Hwp 2024 13.0.0.4225 | Hancom PDF 1.3.0.550 | 1.4 | 5 |
| 6928-2020 | Hwp 2020 11.0.0.9172 | Hancom PDF 1.3.0.550 | 1.4 | 5 |

## 쪽별 대조에 사용한 TSV

기준판은 세 견본에서 PDF보다 한 쪽 많고, 반도체 포럼에서만 쪽수가 일치했다. 기준판은 견본의 추가 쪽을 수치 비교에서 제외하되 쪽수 불일치로 판정했다. 후보는 모두 PDF와 같은 쪽수였다. 각 인쇄본에서 1쪽부터 마지막 쪽까지 같은 쪽끼리 비교했다.

| 대상 | 출력 | 기여자 제출 | 기준판 | 통합 후보 | 글꼴 목록 |
| --- | --- | --- | --- | --- | --- |
| 10970 | native | [제출](../../issue_10970/native/picture-line-over-control-line_silhouette.tsv) | [2쪽](base/native/10970/silhouette.tsv) | [1쪽](candidate/native/10970/silhouette.tsv) | direct |
| 10970 | wasm | [제출](../../issue_10970/wasm/picture-line-over-control-line_silhouette.tsv) | [2쪽](base/wasm/10970/silhouette.tsv) | [1쪽](candidate/wasm/10970/silhouette.tsv) | direct |
| 10971 | native | [제출](../../issue_10970/native/oversized-table-after-zero-height-line_silhouette.tsv) | [2쪽](base/native/10971/silhouette.tsv) | [1쪽](candidate/native/10971/silhouette.tsv) | direct-noto |
| 10971 | wasm | [제출](../../issue_10970/wasm/oversized-table-after-zero-height-line_silhouette.tsv) | [2쪽](base/wasm/10971/silhouette.tsv) | [1쪽](candidate/wasm/10971/silhouette.tsv) | direct |
| 10972 | native | [제출](../../issue_10970/native/overlap-allowed-shape-behind-table_silhouette.tsv) | [4쪽](base/native/10972/silhouette.tsv) | [3쪽](candidate/native/10972/silhouette.tsv) | headline-noto |
| 10972 | wasm | [제출](../../issue_10970/wasm/overlap-allowed-shape-behind-table_silhouette.tsv) | [4쪽](base/wasm/10972/silhouette.tsv) | [3쪽](candidate/wasm/10972/silhouette.tsv) | headline |
| 6928-2024 | native | 해당 없음 | [5쪽](base/native/6928-2024/silhouette.tsv) | [5쪽](candidate/native/6928-2024/silhouette.tsv) | forum |
| 6928-2024 | wasm | 해당 없음 | [5쪽](base/wasm/6928-2024/silhouette.tsv) | [5쪽](candidate/wasm/6928-2024/silhouette.tsv) | forum |
| 6928-2020 | native | 해당 없음 | [5쪽](base/native/6928-2020/silhouette.tsv) | [5쪽](candidate/native/6928-2020/silhouette.tsv) | forum |
| 6928-2020 | wasm | 해당 없음 | [5쪽](base/wasm/6928-2020/silhouette.tsv) | [5쪽](candidate/wasm/6928-2020/silhouette.tsv) | forum |

## Raw 실루엣 점수와 미일치 픽셀

최종 비교에는 Visual Sweep의 소수 둘째 자리 표시값을 사용했다. 아래 표의 점수는 미일치 위치 진단을 위해 여섯 자리까지 표시했다. 허용 이웃 반경은 2px다.

| 대상 | 출력 | 쪽 | 기준(%) | 미일치 / 합집합 | 후보(%) | 미일치 / 합집합 |
| --- | --- | --- | --- | --- | --- | --- |
| 10970 | native | 1 | 13.425620 | 725134 / 837585 | 100.000000 | 0 / 803250 |
| 10970 | wasm | 1 | 13.425620 | 725134 / 837585 | 100.000000 | 0 / 803250 |
| 10971 | native | 1 | 0.000000 | 69320 / 69320 | 100.000000 | 0 / 71236 |
| 10971 | wasm | 1 | 0.000000 | 69320 / 69320 | 100.000000 | 0 / 72706 |
| 10972 | native | 1 | 99.998070 | 2 / 103863 | 99.998070 | 2 / 103863 |
| 10972 | native | 2 | 100.000000 | 0 / 100685 | 100.000000 | 0 / 100685 |
| 10972 | native | 3 | 99.872140 | 370 / 289374 | 100.000000 | 0 / 288624 |
| 10972 | wasm | 1 | 99.998090 | 2 / 104613 | 99.998090 | 2 / 104613 |
| 10972 | wasm | 2 | 100.000000 | 0 / 102042 | 100.000000 | 0 / 102042 |
| 10972 | wasm | 3 | 99.872280 | 370 / 289695 | 100.000000 | 0 / 288945 |
| 6928-2024 | native | 1 | 52.039650 | 77361 / 161302 | 99.819650 | 219 / 121428 |
| 6928-2024 | native | 2 | 99.894480 | 67 / 63496 | 99.894480 | 67 / 63496 |
| 6928-2024 | native | 3 | 100.000000 | 0 / 43523 | 100.000000 | 0 / 43523 |
| 6928-2024 | native | 4 | 99.995610 | 4 / 91155 | 99.995610 | 4 / 91155 |
| 6928-2024 | native | 5 | 99.831860 | 198 / 117760 | 99.831860 | 198 / 117760 |
| 6928-2024 | wasm | 1 | 52.082370 | 77375 / 161475 | 99.808390 | 233 / 121601 |
| 6928-2024 | wasm | 2 | 99.895390 | 67 / 64050 | 99.895390 | 67 / 64050 |
| 6928-2024 | wasm | 3 | 100.000000 | 0 / 43545 | 100.000000 | 0 / 43545 |
| 6928-2024 | wasm | 4 | 99.995630 | 4 / 91564 | 99.995630 | 4 / 91564 |
| 6928-2024 | wasm | 5 | 99.832660 | 198 / 118319 | 99.832660 | 198 / 118319 |
| 6928-2020 | native | 1 | 52.007590 | 77358 / 161188 | 99.819470 | 219 / 121312 |
| 6928-2020 | native | 2 | 99.894480 | 67 / 63496 | 99.894480 | 67 / 63496 |
| 6928-2020 | native | 3 | 100.000000 | 0 / 43523 | 100.000000 | 0 / 43523 |
| 6928-2020 | native | 4 | 99.995610 | 4 / 91155 | 99.995610 | 4 / 91155 |
| 6928-2020 | native | 5 | 99.831860 | 198 / 117760 | 99.831860 | 198 / 117760 |
| 6928-2020 | wasm | 1 | 52.050370 | 77372 / 161361 | 99.808210 | 233 / 121485 |
| 6928-2020 | wasm | 2 | 99.895390 | 67 / 64050 | 99.895390 | 67 / 64050 |
| 6928-2020 | wasm | 3 | 100.000000 | 0 / 43545 | 100.000000 | 0 / 43545 |
| 6928-2020 | wasm | 4 | 99.995630 | 4 / 91564 | 99.995630 | 4 / 91564 |
| 6928-2020 | wasm | 5 | 99.832660 | 198 / 118319 | 99.832660 | 198 / 118319 |

## 공급 글꼴

글꼴 파일의 SHA-256이 양쪽에서 같은지 대조했다. 웹 대체 글꼴이 추가된 목록은 따로 표기했다.

| 목록 | 파일 | SHA-256 |
| --- | --- | --- |
| headline-noto, headline | `H2HDRM-variant-2.TTF` | `e50c7200521c3ea59840e5dd42e79708905a74a607f2300ed862fe2491caf831` |
| direct, direct-noto, forum | `H2HDRM.TTF` | `a3f57b4cb4292977479c1511b52997daadaf04c37f180ff05ab152c4d12ccaf5` |
| direct, direct-noto, headline-noto, forum, headline | `HANBatang.ttf` | `c5d544769d832477d48b7318222b9c3c2eced25455f7ba9acb23060dcecac104` |
| direct, direct-noto, headline-noto, forum, headline | `HANBatangB.ttf` | `0d355f9766ffd1c7ec7648260611ddea9e12ea3c610423e552d52b921fc0f29f` |
| forum | `HANDotum.ttf` | `1d0437906d52e96af36943008f144ad74d6e994493df3a4210a9761e077ea898` |
| forum | `HANDotumB.ttf` | `5b0b9fa5f3ba2f7b2e3576c6c2e2f2a7a92f68c98f8270e10791ceb363ce1e51` |
| direct, direct-noto, headline-noto, forum, headline | `HBATANG.TTF` | `35f84328500fc2c3ee0b148aa75de0ed384bf9eee8dee9148c01b0a11a27fe05` |
| forum | `HGSMJ.otf` | `15c7548e28a7f572397045167197a81d4a31724b4e19761f86683e0d64d717db` |
| forum | `HMEPO.otf` | `404f15c157d9c499aa6896e850c28c220b92d042bff4bdb635f956407b5684d9` |
| direct, direct-noto, headline-noto, forum, headline | `HMKMM_MAC.TTF` | `c7e500aa94e50829339db9d37ca81dae66e663234abed7178d1ee941d0c82e2f` |
| forum | `SPJGT.otf` | `d3ca0cd148c7191669cb599cb4bb5602261810750114d5d1dd7b5a44b2745f2c` |
| forum | `SPMJ.otf` | `bb971d01e852991e2971677c54072d34583f5e8025fdfa09bc47d48393aade90` |
| direct, direct-noto, headline-noto, forum, headline | `batang.TTC` | `84b0ba79a5d1c6012bbccf8d364ddc04a0c8b135d227a159196c558225cf1d89` |
| direct, direct-noto, headline-noto, forum, headline | `gulim.ttc` | `4b9ac63e8920ed1bae29c068025ed30493464c18ee18617887daa18e59189226` |
| direct, direct-noto, headline-noto, forum, headline | `malgun.ttf` | `0086c19e81d293a542e7d75564c645fb58070cc850aefebf8fa1c397858e510c` |
| direct, direct-noto, headline-noto, forum, headline | `malgunbd.ttf` | `a541834fb9cdde9bd6d2c3ff1565cb0bb5ccf7a15e4e9daf2cb58d9b1cf282aa` |
| direct-noto, headline-noto | `native.ttf` | `af6268b76ab738e0d8a7ffaa149480d949898443dc11560f9262c3d3c1893834` |
| direct-noto, headline-noto | `source.woff2` | `d1bf8649914a4fe9477a8735bf056383e44e466141fb3d61897252e06d900c1a` |

겹침 도형 문서에 공급한 HY헤드라인M의 원 파일은 `e50c7200521c3ea59840e5dd42e79708905a74a607f2300ed862fe2491caf831`이다. WASM의 실제 프로그램은 Visual Sweep의 `cmap-format4-terminal-notdef` 처리를 거쳐 `c956b7f4082859ac04b5d29b44951b49971ca2c28580d2d99379517e0bd5f248`로 등록됐다.
