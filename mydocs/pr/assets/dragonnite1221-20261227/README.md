# dragonnite1221-lgtm PR 7건 검토 근거

2026-12-27 KST. [PR별 SHA, 병합 트리와 CI](reviewed.tsv)와 [원본 해시](inputs.tsv)는 개별 검토서에서 함께 사용한다. `devel` 기준은 `5b180ce8d7772227a3bf285ff3c542149c748371`이고, 로컬 누적본은 `79d825022ccde820aa82ce9fce7105b20946894e`다. 기여자 커밋을 유지한 채 두 언어 카탈로그의 충돌만 정리했다. 원격 검사는 개별 head에만 적용된다.

GitHub의 PR 기준 필드에는 `69efa59271`이 남아 있었다. Git과 GitHub 브랜치 API로 확인한 `devel`에는 #10936이 추가됐다. 이 PR의 63개 변경 경로와 검토 대상 20개 경로는 겹치지 않았다. 검토 시점의 개별 병합 결과와 누적본에 `git diff --check`를 적용했다.

## 브라우저와 Studio

- 누적본에서 Docker로 빌드하고 `wasm-opt`를 실행한 웹 모듈의 SHA-256은 `21d54ccfa3b76a9adb9143a93fc06c115e77669c6cee082852af26604a5f3265`다. 브라우저에서 해당 모듈을 읽었는지 확인했다. Studio 소스를 비교할 때 기준·개별·누적 버전에 같은 누적본 모듈을 공급해 UI 동작만 분리했다. 개별 소스는 `devel`에 해당 원 커밋만 병합한 트리에서 꺼냈다.
- Node 24.15.0에서 같은 Rust 빌드의 Node 바인딩을 생성했다. Studio `npm test`는 3,101건 모두 통과했고 이 가운데 신규 4개 파일 15건도 별도로 통과했다. `tsc --noEmit`과 `npm run build`가 통과했다. 임시 구버전 바인딩에서 발생한 선언 누락 2건과 Node 모듈이 없어 건너뛴 검사 2건은 최종 빌드에서 사라졌다.
- [Chrome 159 동작별 결과](studio.tsv)에서 `False`는 사용자 입력과 기대 동작 사이의 불일치다. 같은 원인을 두 언어·저장·다시 열기로 여러 번 확인했으므로 결함 수는 원인별로 집계한다. #10929의 조회 실패는 잘못된 구역 번호를 주입한 대조다. 음수 여백은 실제 숫자 입력과 클릭을 사용했다. #10931의 확인 전후 검사는 변경을 요청하지 않은 경우에 원래 단 간격과 SVG가 유지되는지 확인했다.
- [#10932 전환 시점별 결과](replace.tsv)에서 `live`는 `document-swapped` 직후의 클릭이고 `control`은 열기 완료 후의 클릭이다. 두 시간 열은 문서 교체부터 클릭과 `document-replaced`까지의 실측값이다. 기존 기준에는 두 번째 이벤트가 없다. [직후 치환](replace-early.png)과 [열기 완료 후 대조](replace-control.png)에서 첫 단어를 비교한다.
- [#10933 여백 저장값](paper.tsv)에서 단위는 HWPUNIT다. [확인 버튼을 누르기 전 입력](negative.png)과 [저장 후 다시 연 결과](saved.png)를 대조했다. 기존 기준은 값을 바꾸지 않고 확인하는 검사를 먼저 실행해 시작값이 5,669였다.
- 문서의 시각 배치 알고리즘이나 글꼴 공급을 변경하지 않았다. 단·용지 설정은 기존 쓰기 API를 호출하는 시점과 인수 보존을 확인했다. 합성 API 검사와 UI 불변성 비교를 독립 한컴 인쇄 적합성 판정으로 사용하지 않았다. 프린트 출력이나 정본 점수를 변경하는 제출은 별도 검증이 필요하다.

## 파서와 저장

`CARGO_TARGET_DIR`은 기본 작업공간의 `target/pr-review`로 지정했다. Linux에서 시스템과 개인 글꼴을 차단하고 저장소의 `ttfs/opensource` 5개만 노출했다. Rust 1.93.1의 `release-test` 프로필로 집중 검사 55건이 모두 통과했다. 라이브러리 48건, #10927의 `regression_suite_006` 2건과 #10930의 `regression_suite_002` 5건이다. 전체 회귀 수와 구분한다. 같은 환경에서 `review_font_preflight.py isolated`의 굵은 글꼴 포함 검사 1건도 통과했다.

```sh
cargo nextest run --locked --cargo-profile release-test --target-dir "$CARGO_TARGET_DIR" \
  --lib --test regression_suite_002 --test regression_suite_006 --test-threads 4 --no-fail-fast \
  -E 'test(/parser::byte_reader::tests::|parser_utf16_length_overflow::|u16_paragraph_metadata_limit::|serializer::body_text::tests::/)'
```

[저장과 재열기 12회](roundtrip.tsv)는 저장소 공개 파일 세 개의 첫 문단 앞에 `첫머리 A😀한글`을 넣고 HWP와 HWPX로 각각 두 차례 저장하고 열었다. 각 단계에서 첫 문단 첫 100자 범위를 입력 직후와 대조했다. 비교 범위는 해당 텍스트와 쪽수에 한정한다.

## Safari 콘텐츠 스크립트

[WebKit 동작별 결과](webkit.tsv)에서 페이지 속성의 PNG는 60×45, 문서에 들어 있는 PNG는 800×600이다. `attr`은 페이지가 제공한 썸네일, `file`은 문서에서 추출한 썸네일, `cached`는 해당 문서를 다시 가리킨 경우다. 모의로 공급한 파일과 마우스 이벤트에 대해 macOS WKWebView가 실제 이미지를 디코딩했다. 확장 설치와 권한 처리는 검사에 포함하지 않았다.

## 문단 헤더의 실제 기록값

[독립 저장 검사 결과](storage.txt)는 검토본의 `release-test` 라이브러리를 연결해 측정했다. 본문과 메모에 글자 두 개와 동일한 범위 태그 배열을 공급했다. 일반 HWP 저장 결과의 첫 구역에서 각 문단 헤더의 14·16 바이트 위치에 있는 16비트 값을 읽고, 범위 태그 및 줄 레코드의 길이를 각각 12·36으로 나눠 실제 개수와 비교했다. `raw writer`는 같은 모델을 구역 직렬화기에 직접 넘긴 대조다. 오류를 반환해야 하는 경계와 기존 필터가 내보내지 않는 줄을 구분했다.
