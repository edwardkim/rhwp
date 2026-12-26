# PR #10841 검토 — 호환 PDF 내보내기 메모리 절감

## 최종 판정

**메인터너 보정 후 수용 가능**

원본에 쪽별 변환과 낱말 공백 보존을 함께 반영한 `eb418a9c66`을 검증했다. 이 코드를 포함하는 [기여자의 PR](https://github.com/edwardkim/rhwp/pull/10841)에 검토 기록을 추가하고 최종 커밋의 필수 검사와 병합 가능 여부를 다시 확인한다.

- [코드 CI](https://github.com/edwardkim/rhwp/actions/runs/51878706748/attempts/2)에서 [Archive A 빌드](https://github.com/edwardkim/rhwp/actions/runs/51878706748/job/160443950303)의 체크아웃은 2분 20초 만에 끝났다. [Archive A 테스트](https://github.com/edwardkim/rhwp/actions/runs/51878706748/job/160447617002)와 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/51878706748/job/160452447452)가 통과했다.
- [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/51878706732), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51878706761), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/51878706781), [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/51878706775), [정책 검사](https://github.com/edwardkim/rhwp/actions/runs/51897738423)가 통과했다. PR 검사 33건 성공, 8건 생략, 병합 상태는 `CLEAN`이었다. 별도 관리용 `pull_request_target` 실행 두 건은 공개 저장소 정책으로 시작되지 않았다. 저장소 권한이나 정책은 변경하지 않았다.
- 검증 중 기준 브랜치에 [#10872](https://github.com/edwardkim/rhwp/pull/10872)의 HWP 변경 이력 처리와 문서 갱신이 들어왔다. 합성 HWP는 ViewText 없이 BodyText를 쓰며 나머지 두 입력은 HWPX다. 쪽별 PDF 처리와 겹치지 않아 기존 산출물을 재사용했다. `c44858e66a`를 기준으로 테스트 묶음과 단위 테스트 분류를 다시 확인했다.

## 기여 내용과 보정 이유

[dicebattle님의 첫 기여](https://github.com/edwardkim/rhwp/pull/10841)에서 호환 PDF 내보내기가 쪽마다 SVG를 PDF 조각으로 변환한다. 선택한 쪽의 유효성을 먼저 확인하고, 책갈피·링크를 수집한 뒤 해당 쪽의 트리 참조를 놓는다. 모든 SVG를 끝까지 모으지 않아도 된다. 최종 조립에 필요한 PDF 조각과 쪽별 보고서는 계속 보관한다.

- 원본은 `51c0f12c7ff7f478fcf542948232caa629493df7`이며 [#10409](https://github.com/edwardkim/rhwp/issues/10409)를 참조한다. 검증 방법에 관한 논의와 [후속 PR #10848](https://github.com/edwardkim/rhwp/pull/10848)은 이번 검토 범위에서 제외했다.
- 원본의 [Archive A](https://github.com/edwardkim/rhwp/actions/runs/51769806266/job/160055001751)는 12월 25일 10시 49분 38초(UTC)에 검사용 병합본을 체크아웃하기 시작했다. 11시 49분 35초에 60분 제한으로 취소되어 컴파일에 도달하지 못했고 [결과 집계](https://github.com/edwardkim/rhwp/actions/runs/51769806266/job/160078368066)도 실패했다. 체크아웃이 지연된 세부 원인은 로그로 특정할 수 없다.
- 별도로 최신 `devel`의 [#10818](https://github.com/edwardkim/rhwp/pull/10818)과 `rendering.rs` 한 곳이 충돌했다. 일반 SVG 호출로 충돌을 해소하면 PDF의 문자층에서 낱말 사이의 공백을 잃을 수 있다. `1cf7a265372d02032eac68b10815a66ea4937837`에서 최신 기준과 쪽별 변환을 병합했다. 검토자 jangster77이 [보정 커밋](https://github.com/edwardkim/rhwp/commit/eb418a9c662af0929ba0f3a84b7c568ce67af49c)에서 변환 직전의 호출을 `render_layer_tree_svg_for_pdf`로 바꿨다. CI 설정은 그대로 유지했다.
- 실패한 쪽을 건너뛰어도 요청 순번을 보고서 길이로 추적하므로 뒤따르는 링크와 도착지의 기준이 유지된다. 글꼴 관측 경로에서는 계속 누락을 오류로 돌려준다.

## 호환 PDF와 메모리

macOS에서 기준 `23039c5b2673d7497ff39391a42128abc3108c78`과 후보 `eb418a9c662af0929ba0f3a84b7c568ce67af49c`를 따로 빌드했다. 각 실행 파일로 `export-pdf --backend svg --profile print`를 실행하고, `/usr/bin/time -l`의 최대 상주 메모리와 `cmp` 결과를 대조했다.

| 입력 | 조판 세대 | 쪽수 | 기준 → 후보 최대 상주 메모리 | 출력 |
| --- | --- | ---: | --- | --- |
| [합성 HWP](../../../tests/fixtures/issue_10409_pdf_export/issue10409-long-text.hwp) | 2022 | 384 | 388.9 → 255.1 MiB (3회 중앙값) | 3회 모두 동일 |
| [한컴 인쇄 원본 HWPX](../../../tests/fixtures/issue_10409_pdf_export/issue10409-long-text-reference.hwpx) | 2022 | 384 | 391.3 → 231.1 MiB | 동일 |
| 2025 행정업무운영 편람 HWPX | 2024 | 383 | 926.1 → 713.1 MiB | 동일 |

합성 HWP와 HWPX의 PDF SHA-256은 모두 `ccf13cfb011de1b3355e95d0886c940a157989054d70eb85b41baf6557ec8e53`이다. 추출한 문단 9,216개의 쪽 번호와 줄 번호, 띄어쓰기가 모두 맞았다. 편람 PDF SHA-256은 두 실행 모두 `f6c90cc36d53e2d2b2d86b13cdd5443694475b518260cd57d1050ac0e7e534ee`였다. 일반 내보내기에서 웹글꼴 5개를 준비하지 못했다는 메시지와 배치 진단은 양쪽에서 같았다. 기여자의 이전 기준 `dd02c9d02b92115294c81d1a57dc735cced24d2e`에서 생성한 PDF와 해시가 달라 같은 Mac에서 빌드한 기준판과 후보를 대조했다.

빌드와 병행한 HWP 세 번의 소요 시간은 각각 144.68 → 187.51초, 211.74 → 241.19초, 137.65 → 88.34초였다. 빌드와 테스트가 끝난 후 후보를 먼저 실행한 단독 측정에서는 기준 78.43초·391.1 MiB, 후보 73.92초·253.4 MiB였다. 최대 상주 메모리가 35.2% 감소했다. 실행 시간을 일반화할 만큼 반복한 실험은 아니다.

## 회귀 검사

- macOS에서 사용자 글꼴을 차단하고 기본 한글 표시를 확인했다. 포맷, 테스트 묶음과 단위 테스트 분류, Native·WASM Clippy, 워크스페이스 빌드·전체 타깃 Clippy를 통과했다. 문서 테스트는 8건 통과, 3건 제외다.
- 집중 검사 29건이 통과했다. `pdf_word_spaces`는 PDF에 공백 문자가 남고 일반 SVG가 바뀌지 않음을 확인한다. 링크·책갈피, 부분 글꼴 오류 격리, 글꼴 관측과 쪽 선택도 검사했다.
- 전체 nextest 16,127건이 통과했고 기존 제외는 43건이다. Native Skia `rhwp` 라이브러리 3,855건과 CI에 지정된 통합 모듈 21개 220건을 통과했다. `native-skia-ci.mjs verify`로 누락 여부도 확인했다.

## 시각 검증

다음은 빌드와 입력을 구분하기 위한 SHA-256이다. 합성 HWP의 해시는 `ed36b6e8fe2ef47b0fe04703a513861b07ad3afc8a7c4545aaa552f633ee0289`다.

| 실행 파일 | 기준 | 후보 |
| --- | --- | --- |
| Native | `8bcbeed4c415792af4d672700fe270906bb1f68b2dfc9210ddeb0828ef8ae583` | `326067dddcaa9fdd3bf1d84056aa256dd40d3a19acea61bcc809016e5d604f32` |
| WASM | `e694d3a909dccf234bd38bcc2cbcf40a31e6f1a6c45e16048db6b6b9ee809f33` | `81d746b91f8e855af85185eeb85ad93cb61d6855647d59d18471fd3eddac8c73` |

두 빌드에서 다음 명령을 실행했다. `BIN`은 해당 빌드의 실행 파일이고 `OUT`은 경로별 결과 디렉터리다. WASM은 같은 빌드의 `--wasm-pkg`를 추가했다.

```sh
venv/bin/python scripts/visual_sweep.py \
  --file-target long tests/fixtures/issue_10409_pdf_export/issue10409-long-text-reference.hwpx pdf/issue10409-long-text-reference-2020.pdf \
  --compat 2022 --dpi 96 --rhwp-bin "$BIN" --out "$OUT" --silhouette-only --page-workers 2
```

[독립 대조 PDF](../../../pdf/issue10409-long-text-reference-2020.pdf)의 생성기는 Hwp 2020 11.0.0.9172, 출력기는 Hancom PDF 1.3.0.550이다. 기여자가 데스크톱 한컴에서 A4 한 면에 한 쪽씩 인쇄한 384쪽을 사용했다. 입력 HWPX와 PDF의 SHA-256은 각각 `0397a3d2e2ff6ff12304f4cf649b4876e1aa3ec048584710d5279fa77193794d`, `bb3621ccd0a7370f12923756023a408a7066c4ab3e65b2506abe8766a172853f`다.

- Visual Sweep에서 조판 세대 2022, 96 DPI, 인쇄 프로필, 같은 로컬·웹 글꼴 목록과 2px 이웃 조건을 사용했다. Native Skia와 새로 빌드한 WASM Canvas2D를 각각 대조했다. WASM은 Mac에서 로컬 빌드한 뒤 wasm-opt 130으로 최적화했다.
- [원 PR의 두 전쪽 TSV](https://github.com/edwardkim/rhwp/pull/10841)와 기준·후보 네 TSV의 내용이 일치했다. 각 TSV의 SHA-256은 `9571483c9a5ee01d23776be359d8dca066544615b50264eff1c7632b1d2b13ca`다. 양쪽 모두 1~384쪽 각각 100.00 → 100.00%, 하락 0.00%p다. 미측정·누락·98% 미만·2%p 초과 하락은 0쪽이다.
- 전쪽 수치 외에 1·192·384쪽을 양쪽에서 상세 검사했다. 두 경로 모두 판정 통과, 자동 검토 후보는 0쪽이다. 첫 쪽의 픽셀 일치율과 보조 지표는 Native 98.47587%와 48.02282%, WASM 98.47867%와 48.15027%였다. 글자 가장자리의 색 차이는 남지만 한 쪽에 24줄씩 번호와 줄 배치가 유지됐다. 기여자의 1쪽 자료를 [Native 비교](../assets/issue_10409_pdf_export/issue10409-long-text-reference-p001-native-review.png)와 [WASM 겹쳐 보기](../assets/issue_10409_pdf_export/issue10409-long-text-reference-p001-wasm-overlay.png)에서 확인할 수 있다.
- 공통 보호문서 4종 8개 경로 모두 통과했다. 편람 HWPX 258쪽은 정본 글꼴 48개의 해시를 맞춰 재검증했다. 두 Native 출력이 모두 공식 하한 100.00%이며 PNG도 바이트까지 동일했다. 대체 글꼴 선택 기록이 없어 가운뎃점의 개별 서체는 특정하지 않았다. 변경은 Native 호환 PDF 조립 경로에 한정되며 조판·페인트·글꼴 선택에는 변경이 없어 나머지 보호문서 전체를 반복 실행하지 않았다.

## Merge 후 contributor PR comment 계획

> dicebattle님, 첫 기여에 감사드립니다. 쪽별 변환으로 384쪽 HWP 단독 실행의 최대 상주 메모리가 35.2% 감소했습니다. 최신 코드와 병합하면서 복사·검색에 필요한 낱말 공백이 사라지지 않도록 PDF 전용 SVG 호출 한 줄을 보정했습니다.
>
> [Visual Sweep 가이드](https://github.com/edwardkim/rhwp/blob/devel/mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라 한컴 2020의 Hancom PDF 인쇄본과 대조했습니다. Native와 새로 빌드한 WASM 모두 1~384쪽의 raw 실루엣이 각각 100.00%로 유지됐습니다. 1·192·384쪽 상세 검사에서 자동 검토 후보는 두 경로 모두 0쪽이었습니다.
>
> | 쪽 | Native 픽셀 일치율 / 보조값 | WASM 픽셀 일치율 / 보조값 |
> | ---: | ---: | ---: |
> | 1 | 98.47587% / 48.02282% | 98.47867% / 48.15027% |
> | 192 | 98.51886% / 49.30654% | 98.52032% / 49.37594% |
> | 384 | 98.48193% / 49.18273% | 98.48507% / 49.30128% |
>
> 픽셀 일치율(`pixel_match`)과 내용 픽셀 중심 보조값(`visual_accuracy_proxy_percent`)은 자동 지표입니다. 직접 비교한 결과 글자 가장자리의 색에는 차이가 있지만, 쪽마다 24줄의 번호와 배치가 유지됐습니다.

병합 후 `devel`에서 병합 SHA와 검토 문서, 독립 PDF, 아래 1쪽 증적 4개의 형식과 해시를 확인한다. 병합 커밋과 코드·문서 CI 링크, 위 결과와 이미지를 `--body-file`로 게시하고 API에서 본문과 표시된 이미지를 다시 점검한다. [#10409](https://github.com/edwardkim/rhwp/issues/10409)는 참조로 유지하며 기여자 브랜치는 보존한다.

- `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/issue_10409_pdf_export/issue10409-long-text-reference-p001-native-review.png`
- `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/issue_10409_pdf_export/issue10409-long-text-reference-p001-native-overlay.png`
- `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/issue_10409_pdf_export/issue10409-long-text-reference-p001-wasm-review.png`
- `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/issue_10409_pdf_export/issue10409-long-text-reference-p001-wasm-overlay.png`
