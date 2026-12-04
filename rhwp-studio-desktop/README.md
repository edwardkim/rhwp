# rhwp-studio-desktop

rhwp-studio 편집기를 브라우저 없이 쓰는 Windows 데스크톱 앱(Tauri 2 + WebView2)입니다.

- 탐색기에서 `.hwp` / `.hwpx` / `.hml` 더블클릭으로 열기, 같은 파일에 저장
- 열기·다른 이름으로 저장은 studio 의 파일 대화창(File System Access API) 그대로 사용
- 저장하지 않은 변경이 있으면 창을 닫을 때 확인

## 빌드

필요: rustup(저장소의 `rust-toolchain.toml` 이 1.93.1 고정), wasm-pack 0.15, Node.js,
Visual Studio C++ Build Tools.

```powershell
powershell -ExecutionPolicy Bypass -File rhwp-studio-desktop\build.ps1
```

WASM 은 이미 `pkg/` 에 있으면 `-SkipWasm` 으로 건너뛸 수 있습니다.
설치 파일: `rhwp-studio-desktop\target\release\bundle\nsis\rhwp_<version>_x64-setup.exe`
(현재 사용자 설치, 관리자 권한 불필요).
