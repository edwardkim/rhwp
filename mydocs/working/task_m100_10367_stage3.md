# #10367 3단계 · Vulkan 호스트와 Skia 버전

기존 독립 probe의 0.156.0 고정과 루트 0.158.0 요구가 충돌해 Cargo가
`links` 대상 두 개를 선택하지 못했다. 루트의 선택 기능
`native-skia-vulkan`으로 Ganesh·Vulkan을 켠다. 기본 CPU 빌드와 루트
잠금 파일은 유지한다. probe도 같은 버전으로 고정했다. bindgen 및
prettyplease가 각각 Syn 2와 3을 선택하면 bindgen에서 E0277이 발생하므로
루트처럼 두 의존성이 같은 Syn 3을 사용하도록 probe의 잠금을 맞췄다.

Rust 1.93.1, Linux x86_64, Mesa lavapipe의 RGBA8888 한도는 4였다.
기본값과 1·2·4 요청은 각각 내부 색, 호스트 변환·클립 보존, 잘못된
옵션 거부 후 바이트 보존을 통과했다. 0과 3은 인자 검사에서, 8은
장치 상한 검사에서 거부했다. 매 회 검증용 호스트 읽기는 2번이다.
반환된 백엔드 타깃은 세 요청 모두 단일 샘플로 관측했다. 이 값으로
내부 렌더링의 실제 샘플 수를 판정할 수 없다. 물리 GPU·화면 게시와
GL·Metal·D3D 앱의 MSAA는 미측정이다.

```bash
cd tools/skia-surface-probe
cargo build --locked
for count in 1 2 4; do
  cargo run --locked -- --samples "$count"
done
cargo clippy --locked -- -D warnings
```

Vulkan 장치·큐와 동기화는 호스트가 소유한다.
[선택 기능, 실행 환경과 출력 필드](../tech/native_skia_host_surface.md)를 따른다.
