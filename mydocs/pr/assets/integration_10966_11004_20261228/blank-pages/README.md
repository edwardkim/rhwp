# 빈 쪽이 생긴 세 문서와 주변 문서 검증

[원 PR #11004](https://github.com/edwardkim/rhwp/pull/11004)의 견본 3건과 반도체 포럼의 독립 인쇄본 2종을 비교했다. [쪽별 수치](pages.tsv)에는 견본 5쪽과 포럼 5쪽씩 두 인쇄본의 Native·WASM 결과 30행이 들어 있다. [검증 기록](verification.md)에는 입력·PDF·실행 파일·글꼴의 SHA-256과 원 PR·기준·후보 TSV, 쪽수와 반올림 전 점수를 기록했다.

| 문서 | 출처 | 대표 쪽 | Native 기준 → 통합(%) | WASM 기준 → 통합(%) |
|---|---|---:|---:|---:|
| 안내 줄과 그림 | [HWP](../../../../../samples/issue10970/picture-line-over-control-line.hwp) · [PDF](../../../../../pdf/issue10970/picture-line-over-control-line-2020.pdf) | 1 | 13.43 → 100.00 | 13.43 → 100.00 |
| 본문보다 큰 표 | [HWP](../../../../../samples/issue10970/oversized-table-after-zero-height-line.hwp) · [PDF](../../../../../pdf/issue10970/oversized-table-after-zero-height-line-2020.pdf) | 1 | 0.00 → 100.00 | 0.00 → 100.00 |
| 표 안에 겹치는 도형 | [HWP](../../../../../samples/issue10970/overlap-allowed-shape-behind-table.hwp) · [PDF](../../../../../pdf/issue10970/overlap-allowed-shape-behind-table-2020.pdf) | 3 | 99.87 → 100.00 | 99.87 → 100.00 |
| 반도체 포럼 2024 (공식) | [HWP](../../../../../samples/issue6928/148769979_274%20%EB%B0%98%EB%8F%84%EC%B2%B4%ED%8F%AC%EB%9F%BC%20%EA%B0%9C%EC%B5%9C%28%EC%9D%B4%EA%B7%80%EB%82%A8%20%EC%B5%9C%EC%A2%85%29.hwp) · [PDF](../../../../../pdf/issue10970/148769979_274%20%EB%B0%98%EB%8F%84%EC%B2%B4%ED%8F%AC%EB%9F%BC%20%EA%B0%9C%EC%B5%9C%28%EC%9D%B4%EA%B7%80%EB%82%A8%20%EC%B5%9C%EC%A2%85%29-2024.pdf) | 1 | 52.04 → 99.82 | 52.08 → 99.81 |
| 반도체 포럼 2020 (참고) | [HWP](../../../../../samples/issue6928/148769979_274%20%EB%B0%98%EB%8F%84%EC%B2%B4%ED%8F%AC%EB%9F%BC%20%EA%B0%9C%EC%B5%9C%28%EC%9D%B4%EA%B7%80%EB%82%A8%20%EC%B5%9C%EC%A2%85%29.hwp) · [PDF](../../../../../pdf/issue10970/148769979_274%20%EB%B0%98%EB%8F%84%EC%B2%B4%ED%8F%AC%EB%9F%BC%20%EA%B0%9C%EC%B5%9C%28%EC%9D%B4%EA%B7%80%EB%82%A8%20%EC%B5%9C%EC%A2%85%29-2020.pdf) | 1 | 52.01 → 99.82 | 52.05 → 99.81 |

## 인쇄본과 실행 조건

- 세 견본의 저장 제품 필드는 비어 있다. 원 PR의 독립 인쇄 기록과 세 PDF의 `Creator Hwp 2020 11.0.0.9172`, `Producer Hancom PDF 1.3.0.550`을 확인했다. 세 PDF의 전체 쪽수는 순서대로 1·1·3이다.
- 반도체 포럼은 저장 제품이 한컴 2010이다. 저장소의 기존 PDF 제작 제품이 2022라서 [기존 인쇄본 대체 규칙](../../../../manual/pr_review/visual_fixture_evidence.md)에 따라 한컴 2024로 다시 인쇄했다. 공식 판정에는 2024 인쇄본을 사용했다. 원본 저장 제품에 맞춘 2020 인쇄본은 별도 참고 대조다. 공식 변환 서비스가 각각 13.0.0.4225 및 11.0.0.9172의 `Hancom PDF` 한 면 인쇄를 완료했고 PDF 정보와 쪽수까지 대조했다.
- 기준 실행물은 `6bd5ec7e85958a73eb64086b8624e3a4d6e680b6`, 후보는 `f6c071c43d161d68b77876be982bd470f93eb013`에서 검증했다. 최종 WASM은 `8aa23e5d49`에서 빌드를 시작했고 이후 회귀 검사 보강으로 제품 소스·Cargo 설정이 바뀌지 않았음을 확인했다. 보존한 기준판 실행물로 새 견본을 읽었다. 각 실행의 입력·실행 파일 해시가 빌드 산출물과 일치하는지 확인했다.
- 두 실행물에 같은 글꼴 목록과 `scripts/visual_sweep.py --compat 2022 --dpi 96 --embed-fonts=full`을 사용했다. Native Skia와 새로 빌드한 WASM Canvas2D의 인쇄 프로필을 사용하고 같은 PNG 쌍을 `--silhouette-only --png-pair`로 채점했다. 쪽수 차이가 있는 기준판은 PDF 마지막 쪽까지만 비교하고 추가 쪽은 별도 실패로 기록했다.
- 같은 순서로 `--rhwp-bin <빌드>/rhwp --file-target <키> <HWP> <PDF> --pages <범위> --font-path <글꼴 목록> --page-workers 1`을 지정했다. WASM에만 `--wasm-pkg <빌드>/pkg`를 추가했다. 범위는 `1`, `1`, `1-3`, `1-5`, `1-5`다. 원 검사는 기준판에서 10회 모두 종료 코드 1로 재검토를 요구했고, 통합 후보에서는 10회 모두 종료 코드 0으로 통과했다. 생략한 쪽은 없다.
- 겹침 문서 첫 쪽의 둘째 제목 줄은 `H2hdrM`으로 인쇄됐다. 같은 이름의 Mac 설치본을 비교했다. `H2HDRM.TTF`에서는 첫 쪽 WASM의 77픽셀이 제목 줄 위쪽에 남았다. PDF에 포함된 ‘가’와 두 파일의 합성 요소를 풀어 얻은 윤곽 좌표가 같았다. `H2HDRM-variant-2.TTF`의 ‘가’는 글리프 상자와 문자 매핑 표가 다르며 이 설치본을 쓴 기준판은 미일치가 2픽셀이었다. 두 빌드 모두 이 파일을 사용했다. [기록](verification.md)의 글꼴 목록에서는 설치본 `e50c7200521c3ea59840e5dd42e79708905a74a607f2300ed862fe2491caf831`와 Visual Sweep 글꼴 로더가 cmap 끝 항목을 정리한 프로그램 `c956b7f4082859ac04b5d29b44951b49971ca2c28580d2d99379517e0bd5f248`을 구분했다. 글꼴은 첨부하지 않았다.

## 직접 대조

| 문서 | 기준 Native | 기준 WASM | 통합 Native | 통합 WASM |
|---|---|---|---|---|
| 안내 줄과 그림 1쪽 | [review](base/native/10970/review_001.png) · [overlay](base/native/10970/overlay_001.png) | [review](base/wasm/10970/review_001.png) · [overlay](base/wasm/10970/overlay_001.png) | [review](candidate/native/10970/review_001.png) · [overlay](candidate/native/10970/overlay_001.png) | [review](candidate/wasm/10970/review_001.png) · [overlay](candidate/wasm/10970/overlay_001.png) |
| 본문보다 큰 표 1쪽 | [review](base/native/10971/review_001.png) · [overlay](base/native/10971/overlay_001.png) | [review](base/wasm/10971/review_001.png) · [overlay](base/wasm/10971/overlay_001.png) | [review](candidate/native/10971/review_001.png) · [overlay](candidate/native/10971/overlay_001.png) | [review](candidate/wasm/10971/review_001.png) · [overlay](candidate/wasm/10971/overlay_001.png) |
| 표 안에 겹치는 도형 3쪽 | [review](base/native/10972/review_003.png) · [overlay](base/native/10972/overlay_003.png) | [review](base/wasm/10972/review_003.png) · [overlay](base/wasm/10972/overlay_003.png) | [review](candidate/native/10972/review_003.png) · [overlay](candidate/native/10972/overlay_003.png) | [review](candidate/wasm/10972/review_003.png) · [overlay](candidate/wasm/10972/overlay_003.png) |
| 반도체 포럼 2024 (공식) 1쪽 | [review](base/native/6928-2024/review_001.png) · [overlay](base/native/6928-2024/overlay_001.png) | [review](base/wasm/6928-2024/review_001.png) · [overlay](base/wasm/6928-2024/overlay_001.png) | [review](candidate/native/6928-2024/review_001.png) · [overlay](candidate/native/6928-2024/overlay_001.png) | [review](candidate/wasm/6928-2024/review_001.png) · [overlay](candidate/wasm/6928-2024/overlay_001.png) |
| 반도체 포럼 2020 (참고) 1쪽 | [review](base/native/6928-2020/review_001.png) · [overlay](base/native/6928-2020/overlay_001.png) | [review](base/wasm/6928-2020/review_001.png) · [overlay](base/wasm/6928-2020/overlay_001.png) | [review](candidate/native/6928-2020/review_001.png) · [overlay](candidate/native/6928-2020/overlay_001.png) | [review](candidate/wasm/6928-2020/review_001.png) · [overlay](candidate/wasm/6928-2020/overlay_001.png) |

도형 견본에서 글꼴 공급을 대조한 첫 쪽이다.

| 쪽 | 통합 Native | 통합 WASM |
|---:|---|---|
| 1 | [review](candidate/native/10972/review_001.png) · [overlay](candidate/native/10972/overlay_001.png) | [review](candidate/wasm/10972/review_001.png) · [overlay](candidate/wasm/10972/overlay_001.png) |

그림은 안내 줄 뒤 y=45.6px에서 시작해 아래까지 잘리지 않고 한 쪽에 들어갔다. 큰 표는 빈 첫 쪽이 사라졌다. 본문 끝인 y=1,014px 아래까지 이어지는 마지막 행도 인쇄본과 같이 보였다. 겹침 견본은 제목과 본문 줄 나눔이 유지되고 3쪽 분할 칸과 오른쪽 아래의 로고 두 개가 제자리에 남았다. 2px 이웃에서 반올림한 100.00%에도 바깥 선의 한 픽셀 차이와 글자 획의 차이는 보인다. 도형 1쪽은 두 경로 모두 미일치 2픽셀로, 원 PR의 WASM 99.99%에서 100.00%로 올라갔다.

반도체 포럼 첫 쪽은 보도자료 머리 그림의 위끝이 Native 기준 y=5px에서 후보 y=97px로 내려와 인쇄본 y=97px와 맞았다. 원 PR은 첫 쪽 51.67%에서 99.54%로 개선됐다고 보고했다. 새 인쇄본은 기준 PDF가 달라 같은 파일의 재현 점수로 간주하지 않았다. 2024 인쇄본 첫 쪽은 Native 99.82%, WASM 99.81%였다. 2쪽 이후에는 링크 줄, 행사장 약도, 반도체 도식 및 행사 일정표의 위치를 비교했다. 남은 차이는 첫 쪽 본문 글자 획과 자간에 흩어져 있었다.

## 추가 확인

[두 반례의 WASM 쪽수와 위치](variants.md)에서 추가 전·기여자 원안·메인터너 보정 후를 대조했다.

원 PR의 편람 HWPX Native 전쪽과 [보호 검증에서 다시 얻은 383쪽](handbook.tsv)을 쪽별로 대조해 하락 0쪽, 상승 0쪽을 확인했다. 편람 검사는 같은 실행의 TSV를 재사용했다. 135쪽은 HWPX Native, HWPX WASM에서 기준판과 후보의 RGB 픽셀이 모두 같았다.

[추가 표본](adjacent_7333.tsv)인 `samples/issue7333/aaaaaa.hwp`는 전후 모두 50쪽이다. Native의 `rhwp export-png --profile print --compat 2022 --dpi 96`에 포럼 목록과 Book Antiqua를 공급했다. 같은 글꼴 프로그램이 선택되었고 50쪽의 RGB 픽셀이 모두 같았다. fresh WASM에서 렌더 트리의 직렬화 결과는 6쪽에서 달랐고, 인쇄 SVG는 50쪽 모두 바이트가 같았다. 40·41·42·43·44·47쪽에서 달라진 부분은 쪽마다 본문이 없는 `TextRun` 두 개의 영역이다.

기여자가 언급한 공개 견본 외 원본 8건은 로컬에서 Native·WASM 쪽수와 일부 렌더 트리만 확인했다. 지목된 원본 6건은 두 경로 모두 36→35 두 건, 249→248, 14→13, 17→16, 4→3이었다. 나머지 2건은 쪽수가 유지됐다. 이 원본들의 시각 점수와 1,152건 말뭉치 전체는 이번 측정에 포함하지 않았다. 기여자가 남은 차이로 언급한 별도 문서 7쪽의 50.70%는 이번 변경으로 해결했다고 판단하지 않았다.
