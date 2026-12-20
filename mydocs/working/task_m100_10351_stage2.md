# #10351 2단계 · 실제로 연결한 코어의 기능 확인

C ABI v1 세션의 기존 JSON에 `pdfImportSupport`를 추가했다. 코어의
`pdf_import_support()`에서 값을 얻는다. 같은 빌드에서 여러 패키지가 코어의
기능을 합치는 경우 바인딩 자체의 기능만으로는 PDF를 열 수 있는지 알 수 없다.

## 검증

`pdf/hwp_table_test-hwp-2020.pdf`를 C ABI로 직접 열었다. 기본 구성에서는
페이지가 있는 세션을 반환했다. 가져오기를 제외하면 `documentError`에
`PDF_IMPORT_DISABLED`가 포함됐고 핸들은 없었다. 이어서 새 문서를 열고 닫았다.
기본 라이브러리에 잘못된 기대값 `--pdf-import disabled`를 적용한 음성 대조는
첫 번째 기능 검사에서 실패했다. 패키저가 읽어 온 기본 빌드 기능도 확인했다.

세 번째 구성에서는 바인딩의 기본 기능을 끈 상태에서 같은 빌드의 다른 패키지가
코어의 네 기능을 켜도록 했다. Cargo 의존성 그래프에서 두 패키지가 같은 rhwp에
연결됨을 확인했다. 이 빌드에서는 가져오기와 네 세부 기능이 모두 켜지고 실제
입력도 열렸다.

```sh
features=rhwp/pdf-import,rhwp/pdf-icc,rhwp/pdf-jbig2,rhwp/pdf-jpeg2000,rhwp-native-ffi/native-skia
cargo tree --locked -p rhwp-native-ffi -p rhwp --no-default-features --features "$features" -e features -i rhwp
cargo build --locked --profile release-test --lib -p rhwp-native-ffi -p rhwp --no-default-features --features "$features"
python3 -B bindings/Native/tests/native_pdf_import_contract.py --library "$CARGO_TARGET_DIR/release-test/librhwp_native_ffi.so" --pdf-import enabled
```
