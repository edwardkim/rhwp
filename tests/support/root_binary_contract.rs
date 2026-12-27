// #7952, #10991 자동 발견, 이름·경로 교체와 개발 도구의 게시를 막는다.
fn assert_root_binary_contract(cargo: &str) {
    assert_binary_contracts(
        cargo,
        include_str!("../../crates/rhwp-cli/Cargo.toml"),
        include_str!("../../tools/font-metric-gen/Cargo.toml"),
    );
}

fn assert_binary_contracts(core: &str, cli: &str, dev: &str) {
    check_binaries(core, &[], true);
    check_binaries(
        cli,
        &[
            ("rhwp", "src/main.rs", "wasm-api"),
            ("rhwp-agent", "src/bin/rhwp-agent/main.rs", ""),
            ("rhwp-q", "src/bin/rhwp-q/main.rs", ""),
        ],
        true,
    );
    check_binaries(
        dev,
        &[(
            "font-metric-gen",
            "src/tools/font_metric_gen.rs",
            "dev-tools",
        )],
        false,
    );
}

fn check_binaries(cargo: &str, expected: &[(&str, &str, &str)], published: bool) {
    let mut publish = None;
    let mut autobins = None;
    let mut in_package = false;
    let mut bin = None::<std::collections::BTreeMap<String, String>>;
    let mut targets = Vec::new();
    // 현행 manifest의 name/path 문자열을 읽는다. 주석의 [[bin]]은 선언으로 세지 않는다.
    for line in cargo.lines().chain(std::iter::once("[end]")) {
        let line = line.trim();
        if line.starts_with('[') {
            if let Some(mut fields) = bin.take() {
                targets.push((
                    fields.remove("name").expect("bin name"),
                    fields.remove("path").expect("bin path"),
                    fields.remove("required-features").unwrap_or_default(),
                ));
            }
            in_package = line == "[package]";
            bin = (line == "[[bin]]").then(std::collections::BTreeMap::new);
            continue;
        }
        if line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let value = value.split('#').next().unwrap().trim();
        if in_package && key == "publish" {
            publish = Some(value);
        }
        if in_package && key == "autobins" {
            autobins = Some(value);
        }
        if let Some(fields) = bin.as_mut() {
            if key == "required-features" {
                let flags: Vec<String> =
                    serde_json::from_str(value).expect("required-features 목록");
                fields.insert(key.to_owned(), flags.join(","));
            } else if matches!(key, "name" | "path") {
                fields.insert(
                    key.to_string(),
                    serde_json::from_str::<String>(value).expect("bin 문자열"),
                );
            }
        }
    }
    assert_eq!(
        autobins,
        Some("false"),
        "승인되지 않은 bin의 자동 발견 금지"
    );
    targets.sort();
    assert_eq!(
        publish,
        Some(if published {
            r#"["crates-io"]"#
        } else {
            "false"
        })
    );
    let expected: Vec<_> = expected
        .iter()
        .map(|&(name, path, features)| (name.to_owned(), path.to_owned(), features.to_owned()))
        .collect();
    assert_eq!(targets, expected, "승인된 CLI 이름·진입점·기능 집합과 다름");
}
