# 인라인 CASES의 인쇄 원점과 열별 배치

한컴 Print PDF를 기준으로 HWP 원본과 같은 수식의 용지 설정 편집본 네 개를 비교했다. 원본은 저장소의 [HWP](../../../../../samples/issue-505-equations.hwp)와 [한컴 2022 PDF](../../../../../pdf/issue-505-equations-2022.pdf)이다. 편집본은 HWPX에 용지 정의 네 개를 유지하면서 오른쪽 여백을 다르게 둔 문서(varied), 가로 방향과 왼쪽 여백 7087 HU를 적용한 문서(landscape), 주석 속성을 고친 문서(notes), 바탕쪽을 추가한 문서(master)이다. 편집본 PDF는 한컴 2020 11.0.0.9172에서 별도 전처리 없이 인쇄했다.

[입력과 PDF의 SHA-256](inputs.tsv), [빌드와 CI 산출물](builds.tsv), [공급 글꼴](fonts.tsv), [글꼴 환경](font-environment.json)에서 실행 조건을 확인할 수 있다. 원본 HWP와 PDF는 저장소 루트 기준, 편집본은 이 문서 기준으로 경로를 기록했다.

## 전쪽 결과

Debian 12 x86_64에서 Native Skia와 새 WASM Canvas2D를 각각 Print 프로필, 2022 호환 모드, 96 dpi로 렌더링했다. Chromium 158.0.8127.18과 PDFium 153.0.7999.0을 사용했다. 모든 실행이 한컴 4쪽과 rhwp 4쪽을 대조한다. 아래 값은 쪽 순서대로 2px 이웃 허용 실루엣의 이진화 원 점수(%)이며 표의 각 링크는 Visual Sweep이 기록한 원본 TSV다.

| 입력 | 변경 전 Native | 변경 후 Native | 변경 전 WASM | 변경 후 WASM |
|---|---|---|---|---|
| [원본](../../../../../samples/issue-505-equations.hwp) [PDF](../../../../../pdf/issue-505-equations-2022.pdf) | [61.65 / 98.42 / 45.82 / 46.28](base/native/orig_silhouette.tsv) | [99.65 / 98.42 / 98.90 / 99.74](head/native/orig_silhouette.tsv) | [61.14 / 98.51 / 46.72 / 47.17](base/wasm/orig_silhouette.tsv) | [99.03 / 98.51 / 98.16 / 99.05](head/wasm/orig_silhouette.tsv) |
| [varied](inputs/110-varied.hwpx) [PDF](reference/110-varied-hwpx-2020.pdf) | [61.65 / 98.42 / 45.82 / 46.28](base/native/varied_silhouette.tsv) | [99.65 / 98.42 / 98.90 / 99.74](head/native/varied_silhouette.tsv) | [61.14 / 98.51 / 46.72 / 47.17](base/wasm/varied_silhouette.tsv) | [99.03 / 98.51 / 98.16 / 99.05](head/wasm/varied_silhouette.tsv) |
| [landscape](inputs/110-landscape.hwpx) [PDF](reference/110-landscape-hwpx-2020.pdf) | [61.63 / 98.50 / 45.92 / 46.47](base/native/landscape_silhouette.tsv) | [99.73 / 98.50 / 98.91 / 99.74](head/native/landscape_silhouette.tsv) | [60.92 / 98.59 / 46.52 / 47.56](base/wasm/landscape_silhouette.tsv) | [99.10 / 98.59 / 98.33 / 99.31](head/wasm/landscape_silhouette.tsv) |
| [notes](inputs/110-notes.hwpx) [PDF](reference/110-notes-hwpx-2020.pdf) | [61.65 / 98.42 / 45.82 / 46.28](base/native/notes_silhouette.tsv) | [99.65 / 98.42 / 98.90 / 99.74](head/native/notes_silhouette.tsv) | [61.14 / 98.51 / 46.72 / 47.17](base/wasm/notes_silhouette.tsv) | [99.03 / 98.51 / 98.16 / 99.05](head/wasm/notes_silhouette.tsv) |
| [master](inputs/110-master.hwpx) [PDF](reference/110-master-hwpx-2020.pdf) | [61.65 / 98.42 / 45.82 / 46.28](base/native/master_silhouette.tsv) | [99.65 / 98.42 / 98.90 / 99.74](head/native/master_silhouette.tsv) | [61.14 / 98.51 / 46.72 / 47.17](base/wasm/master_silhouette.tsv) | [99.03 / 98.51 / 98.16 / 99.05](head/wasm/master_silhouette.tsv) |

[첫 글자 기준선](baselines.tsv)과 [위첨자가 있는 행의 두 칸 기준선](conditions.tsv)은 PDFium과 Print SVG에서 얻은 96 dpi 좌표다. 실루엣 측정에는 각각의 PNG 전체를 사용했다. 각 폴더의 measurements.tsv는 원 점수, 색상 경계 대조 픽셀 수, 미대응 픽셀 수와 잉크 범위를 담는다. sources.tsv와 images.tsv로 TSV 및 대표 PNG의 SHA-256을 확인할 수 있다.

[같은 테스트 파일의 수정 전후 검사](tests.tsv)에서 기준은 기존 아홉 건이 성공하고 새 두 검사에서 실패했다. 후보는 열한 건을 모두 통과했다. 두 실행 모두 Rust 1.93.1로 tests/issue_505.rs를 Native Skia 라이브러리에 연결했다. 기준 라이브러리는 wasm-api, native-skia, native-webfont-download를 명시했고 후보는 기본 기능과 native-skia를 사용했다. 위의 시각 비교에는 양쪽 모두 기본 기능과 native-skia를 켠 CLI를 사용했다.

기준 WASM 소스는 기준 Native와 mydocs 이외의 내용이 같다. 후보 Native와 WASM은 모두 기존 통합 테스트에 새 검사를 추가한 커밋으로 빌드했다. WASM 경로의 CLI 해시는 주석 속성을 읽은 보조 실행 파일을 가리킨다. WASM의 PNG와 렌더 트리는 각각 해당 행의 WASM 패키지가 직접 생성했다.

## 3쪽 판독

원본에서 위첨자 3이 잘리고 첫 행이 위로 올라가던 현상이 [Native](head/native/orig-p3-native-review.png)와 [WASM](head/wasm/orig-p3-wasm-review.png) 양쪽에서 사라졌다. 기준선은 154.71px에서 162.21px로 이동했으며 한컴은 161.74px다. 왼쪽 식과 오른쪽 조건식의 기준선 차이는 0에서 1.23px가 됐고 한컴은 1.28px다. 가로 편집본의 [Native](head/native/landscape-p3-native-review.png)와 [WASM](head/wasm/landscape-p3-wasm-review.png)에서도 같은 두 줄을 확인했다. PDF에는 HyhwpEQ가 내장돼 있으며 검증 환경에는 해당 수식 글꼴이 없어 마이너스 부호와 부등호의 획 모양에는 차이가 남는다.
