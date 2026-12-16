# #10362 5단계 · 출력 대조

Linux x86_64, Rust 1.93.1, Skia 0.158.0, Poppler 22.12.0을 썼다.
같은 Native 개발 빌드 설정으로 #10361과 비교했다. 공개 HWPX
`samples/issue2470/36382471_masked.hwpx`의 전체 쪽을 선택하고
`DirectPdfExportOptions::default()`의 `font_paths`에 저장소의
`ttfs/opensource`를 추가했다. 시스템·사용자 글꼴을 숨기고 웹폰트를
비활성화한 상태에서 `render_pages_pdf_direct_native_with_options`를 호출했다.

| 항목 | 변경 전 | 변경 후 |
| --- | ---: | ---: |
| 쪽 수 | 2 | 2 |
| 원문 한글 완성형·영문·숫자 | 182 | 182 |
| 추출 글자 중 같은 범위 | 116 | 182 |
| 누락 | 66 | 0 |

`pdftotext -enc UTF-8` 결과의 문자별 빈도를 비교했다. 같은 글자가
나오는 순서나 문장부호까지 일치한다고 보장하지 않는다.
`pdftoppm -r 96`의 쪽별 PPM은 `cmp`로 비교했고 SHA-256이 아래와 같았다.

| 쪽 | 변경 전후 공통 SHA-256 |
| --- | --- |
| 1 | `35bf715cca2aed0aa596232a91e6adaa0f7e2364859489c6600e1f5de1c90cbc` |
| 2 | `2f71acbf837e3191fe42969dde4f2fd519b004b1051ebcae9bda795c36d35b27` |

일반 글꼴 및 합성 굵기 4건, 본문 구조 3건, 리소스 검사 2건,
날짜 및 XMP 4건이 통과했다. 재현할 때는 저장소의 테스트 목록을 준비하고
아래 명령으로 모듈별로 실행한다.

```sh
node scripts/rust-test-suite-manifest.mjs --prepare
for name in issue_10362_bold issue_10362_tags issue_10362_resources issue_10362_metadata; do
  node scripts/run-rust-test.mjs --cargo-test "$name" -- --profile release-test --features native-skia
done
```
