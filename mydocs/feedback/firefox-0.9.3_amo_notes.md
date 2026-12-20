# Firefox AMO — 0.9.3 변경 사항

긴 문서에서 한글 입력과 다음 쪽 갱신을 개선했습니다. 표 손잡이로 크기를 조절하고 글상자를 그린 뒤 바로 입력할 수 있습니다. 0.9.2 manifest 대비 버전만 변경됐습니다. [0.9.3 전체 변경과 기여자](https://github.com/edwardkim/rhwp/blob/v0.9.3/mydocs/release/release_notes_v0.9.3.md)

## 심사용 소스 재빌드

확장 ZIP과 같은 릴리즈 소스의 AMO ZIP을 제출합니다. 재빌드에는 Node 24.15.0, `rust-toolchain.toml`의 Rust 1.93.1 및 wasm32 target, wasm-pack 0.15.2를 사용합니다. 소스 ZIP에는 공개 재배포 자원과 lockfile을 포함합니다.

Linux에서 아래와 같이 `unzip`으로 압축을 풀어 심볼릭 링크를 보존하세요. 링크를 일반 텍스트 파일로 풀면 Firefox가 사용하는 공통 JavaScript 파일 5개에 경로만 남습니다. 빌드 전에 아래 두 명령으로 링크가 유지됐는지 확인하세요.

```sh
unzip rhwp-source-0.9.3-amo.zip
cd rhwp-source
test -L rhwp-studio/public/fonts || exit 1
test "$(find rhwp-firefox/sw -type l | wc -l)" -eq 5 || exit 1
npm --prefix rhwp-studio ci
npm --prefix rhwp-firefox ci
sh scripts/wasm-pack-locked.sh --target web --release
npm --prefix rhwp-firefox run build
```

패키지의 SHA-256과 Firefox 동작 확인은 제출할 ZIP을 확정한 뒤 배포 기록에 남깁니다.
