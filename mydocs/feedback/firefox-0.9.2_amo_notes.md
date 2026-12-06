# Firefox AMO — 0.9.2 제출 초안

표와 그림의 저장 후 재열기, 메모 편집과 PDF 가져오기 호환성이 개선됐습니다. 0.9.1 manifest 대비 버전만 변경됐습니다. [0.9.2 전체 변경과 기여자](../release/release_notes_v0.9.2.md)

## 심사용 소스 재빌드

확장 ZIP과 같은 릴리즈 소스의 AMO ZIP을 제출합니다. 재빌드에는 Node 24.15.0, `rust-toolchain.toml`의 Rust 1.93.1 및 wasm32 target, wasm-pack 0.15.0을 사용합니다. 소스 ZIP에는 공개 재배포 자원과 lockfile을 포함합니다.

```sh
cd rhwp-source
npm --prefix rhwp-studio ci
npm --prefix rhwp-firefox ci
sh scripts/wasm-pack-locked.sh --target web --release
npm --prefix rhwp-firefox run build
```

패키지의 SHA-256과 Firefox 동작 확인은 제출할 ZIP을 확정한 뒤 배포 기록에 남깁니다.
