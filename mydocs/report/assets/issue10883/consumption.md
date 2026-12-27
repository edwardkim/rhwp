# #10883 외부 소비와 기능별 검사 재현

[설치 재현 절차](README.md)와 같은 프로필을 사용한다. 먼저 [입력 목록](inputs.tsv)에서 두 문서의 해시를 확인한다.
각 실험의 설치에 사용한 로컬 레지스트리를 유지하되 워크스페이스 밖에 별도의 소비 프로젝트를 만든다.
아래 예제의 실험 버전은 같은 이름의 정식 패키지와 구분한다.

## 패키지 경계 확인

세 구성 모두 [저장소의 소스 사전 검사](../../../../scripts/crates_io_source_preflight.py)를 사용한다.
현행에는 저장소 정책을 그대로 쓴다. A와 B에는 [패치 적용 후](../../../working/task_m100_10883_stage1.md) 다음 코드를 복제본 루트에서 실행해 임시 입력을 만든다.
등록 대상은 `rhwp-cli`와 B에만 있는 두 제품 패키지다. 비게시 도구는 등록하지 않는다.

```python
from pathlib import Path
import json

policy_dir = Path("packaging/crates-io")
policy = json.loads((policy_dir / "source-policy.json").read_text())
runtime = json.loads((policy_dir / "runtime-files.json").read_text())
prefix = "packaging/lab-rhwp-cli/"
docs = []
for item in runtime["files"]:
    if item["consumer"] == "src/mcp_serve.rs":
        docs.append(item["path"])
        item["consumer"] = prefix + item["consumer"]
        item["path"] = prefix + item["path"]
assert len(docs) == 11
root, = (p for p in policy["packages"] if p["source"] == ".")
root["include"] = [p for p in root["include"] if p not in docs]
for folder in sorted(Path("packaging").glob("lab-rhwp-*")):
    name = folder.name.removeprefix("lab-")
    main = name == "rhwp-cli"
    policy["packages"].append({
        "source": folder.as_posix(), "published_name": name, "version": root["version"],
        "include": ["Cargo.toml", "src/**", "LICENSE", "THIRD_PARTY_LICENSES.md"] + (docs if main else []),
        "extra_repository_files": {"Cargo.lock": "Cargo.lock"},
        "local_dependencies": ["rhwp", "rhwp-password-crypto"] if main else ["rhwp"]
    })
dest = Path("output/contract")
dest.mkdir(parents=True, exist_ok=True)
(dest / "policy.json").write_text(json.dumps(policy, indent=2))
(dest / "runtime.json").write_text(json.dumps(runtime, indent=2))
```

```sh
python3 scripts/crates_io_source_preflight.py --repo . \
  --policy output/contract/policy.json --runtime-files output/contract/runtime.json \
  --output-dir output/contract/packages
```

`source_check`와 `manifest_blockers`, 런타임 참조와 글꼴 자산 수를 [검사 원장](source-checks.tsv)과 비교한다.
CLI와 루트의 Git 압축본은 [실측 원장](packages.tsv)의 `source_sha256`에 맞아야 한다.
소스 검사에서 `publish_ready=false`는 게시 판단을 내리지 않았다는 뜻이다.

## 독립 프로젝트

`Cargo.toml`에 로컬 경로와 `[patch]`를 사용하지 않는다.

```toml
[workspace]
[package]
name = "external-probe"
version = "0.1.0"
edition = "2021"

[lib]
crate-type = ["cdylib", "rlib"]

[dependencies]
rhwp = { version = "=0.9.3", default-features = false }

[target.'cfg(target_arch = "wasm32")'.dependencies]
wasm-bindgen = "=0.2.127"

[features]
default = ["full"]
full = ["rhwp/default", "facade"]
facade = ["rhwp/wasm-api"]
```

`src/lib.rs`에서 읽기, 편집, 두 형식으로 저장한 뒤 본문의 최상위 문단 문자열을 확인한다.
문서 전체 객체의 속성·시각 일치 또는 저장 무손실을 판정하는 검사는 별도로 수행해야 한다.

```rust
use rhwp::model::document::Document;
use rhwp::{parse_document, serialize_document, serializer::serialize_hwpx, DocumentCore};

fn text(doc: &Document) -> Vec<&str> {
    doc.sections.iter().flat_map(|s| &s.paragraphs)
        .map(|p| p.text.as_str()).collect()
}

#[cfg_attr(target_arch="wasm32", wasm_bindgen::prelude::wasm_bindgen)]
pub fn verify(bytes: &[u8]) -> u32 {
    assert_eq!(rhwp::version(), "0.9.3");
    assert!(!rhwp::agent::AGENT_KERNEL_VERSION.is_empty());
    assert!(std::any::type_name::<rhwp::agent::Selector>().contains("Selector"));
    let support = rhwp::pdf_support::pdf_import_support();
    let expected = cfg!(feature = "full");
    assert_eq!([support.enabled, support.icc, support.jbig2, support.jpeg2000], [expected; 4]);
    let parsed = parse_document(bytes).unwrap();
    let mut core = DocumentCore::from_bytes(bytes).unwrap();
    let pages = core.page_count();
    assert!(pages > 0 && !text(&parsed).is_empty());
    let marker = "패키지 검사 10883 ";
    core.insert_text_native(0, 0, 0, marker).unwrap();
    for current in [&parsed, core.document()] {
        for data in [serialize_document(current).unwrap(), serialize_hwpx(current).unwrap()] {
            let reopened = parse_document(&data).unwrap();
            assert_eq!(text(current), text(&reopened));
        }
    }
    assert!(text(core.document())[0].starts_with(marker));
    pages as u32
}
```

`src/main.rs`에서는 입력별 쪽수를 남긴다.

```rust
fn main() {
    for path in std::env::args().skip(1) {
        let data = std::fs::read(&path).unwrap();
        println!("{path} pages={}", external_probe::verify(&data));
    }
}
```

```sh
cargo generate-lockfile
set -- hwp_table_test.hwp 143E433F503322BD33.hwpx
cargo run --locked --release -- "$@"
cargo run --locked --release --no-default-features -- "$@"
cargo run --locked --release --no-default-features --features facade -- "$@"
```

생성한 `Cargo.lock`에서 `rhwp`의 레지스트리 출처와 해당 실험의 실제 `.crate` 체크섬을 대조한다.
소비 프로젝트 외의 모든 패키지에 체크섬이 있고, 제품 CLI·개발 도구 패키지가 없어야 한다.
각 실행과 같은 기능·대상으로 `cargo tree --locked -e normal,build --prefix none --format '{p} {f}'`를 확인한다.
[외부 소비 결과](consumers.tsv)의 `rhwp_features`는 엔진의 실제 기능 목록이다. `-`는 해당 값이 없음을 나타낸다.
[저장 진단 원장](conversion-diagnostics.tsv)은 Rust 실행에서 `[hwp5]`로 시작하는 행과 ` pages=`를 포함한 행만 출력 순으로 골랐다.
각 행 끝에 LF를 붙여 UTF-8로 합친 뒤 SHA-256을 계산한다.

## 브라우저

같은 소비 프로젝트에서 `wasm-bindgen` 0.2.127과 Binaryen `wasm-opt` 130을 사용한다.
두 구성을 각각 생성한다. `CARGO_TARGET_DIR`은 공용 target의 절대 경로다.

```sh
build_consumer_wasm() {
    dest=$1
    shift
    cargo build --lib --locked --release --target wasm32-unknown-unknown --no-default-features "$@"
    wasm-bindgen "$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/external_probe.wasm" \
        --target web --out-dir "$dest"
    mv "$dest/external_probe_bg.wasm" "$dest/raw.wasm"
    BINARYEN_CORES=4 wasm-opt "$dest/raw.wasm" -O1 --enable-bulk-memory \
        --enable-nontrapping-float-to-int --enable-sign-ext --enable-multivalue \
        --enable-reference-types --enable-simd -o "$dest/external_probe_bg.wasm"
}
build_consumer_wasm wasm-minimal
build_consumer_wasm wasm-facade --features facade
```

각각의 `external_probe.js`, `external_probe_bg.wasm`과 입력 두 개만 루프백 HTTP 서버에서 제공한다.
Chrome의 새 프로필에서 다음 검사를 실행한다. `facade`는 `wasm-minimal`에서 `false`, `wasm-facade`에서 `true`다.

```js
async function verifyPackage(facade) {
    const docs = ["hwp_table_test.hwp", "143E433F503322BD33.hwpx"];
    const api = await import("/external_probe.js");
    await api.default();
    const names = Object.keys(api);
    if (names.includes("HwpDocument") !== facade || names.includes("version") !== facade)
        throw Error("Unexpected JS exports");
    const pages = [];
    for (const file of docs) {
        const data = new Uint8Array(await (await fetch("/" + file)).arrayBuffer());
        const count = api.verify(data);
        if (!count) throw Error("Empty document");
        if (facade) {
            const doc = new api.HwpDocument(data);
            if (doc.pageCount() !== count || api.version() !== "0.9.3") throw Error("Wrong version or count");
            for (const output of [doc.exportHwp(), doc.exportHwpx()]) {
                const reopened = new api.HwpDocument(output);
                if (reopened.pageCount() !== count) throw Error("Page count changed");
                reopened.free();
            }
            doc.free();
        }
        pages.push(count);
    }
    return {facade, pages, exports: names.sort()};
}
```

## CLI의 기능 전달

- `cargo tree --locked -p <제품 패키지> -e normal,build --prefix none --format '{p} {f}'`를 기본,
  `--no-default-features --features wasm-api`, `--features native-skia`, `--no-default-features` 조합으로 실행한다.
  [기능 목록](cli-trees.tsv)에서는 묶음 이름 `default`를 제외하고 실제 엔진 기능을 비교한다.
- 주 CLI를 `cargo install <제품 패키지> --locked --bin rhwp --root <빈 경로>`로 두 번 설치한다.
  PDF 제외판은 `--no-default-features --features wasm-api`, Native Skia판은 `--features native-skia`를 추가한다.
  두 실행 파일의 `info hwp_table_test.hwp --json`을 기본 설치와 대조한다.
  PDF 제외판은 `import-pdf icc-rgb.pdf without.hwpx --json`을 실행해 파일 미생성과 표준 오류를 확인한다.
- Skia판은 `export-png hwp_table_test.hwp --font-path HappinessSansVF.ttf -p 0 -o png`로 첫 쪽을 내보낸다.
  이 실험의 Linux용 Skia 사전 빌드 압축본 SHA-256은 `aeadf2de76ed97253df10cfd29a242d066cba5ca11fef8ff701565be2f6b38f1`이다.
- 개발 도구는 각 소스 작업 공간에서 `cargo build --locked --release --bin font-metric-gen --no-default-features --features dev-tools`로 빌드한다.
  A·B는 `-p font-metric-gen`을 추가한다. `font-metric-gen HappinessSansVF.ttf`의 출력은 두 스트림을 합해 해시로 남긴다.
  [기능별 실측](feature-checks.tsv)에 생성 결과, 진단, `info`와 PNG의 SHA-256을 기록한다.
