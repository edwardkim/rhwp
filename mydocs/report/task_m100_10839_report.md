# Rust와 Studio 테스트의 임시 폴더 정리 결과

Issue: [#10839](https://github.com/edwardkim/rhwp/issues/10839) · 2026년 12월 25일 · 담당자 `edwardkim`

[구현 계획](../plans/task_m100_10839_impl.md) · [수정 전 재현과 소스별 변경 근거](../working/task_m100_10839_stage1.md)

## 반복 실행 결과

이슈에 기록된 24개 소스와 로컬에 보관했던 `threat_scan` 수정을 함께 검증했다.
기준은 `def3f766ef6a39df01d65184fea8bb56a32d8af9`, 코드 검증본은 `4e087a1d68b34d81e101daabb355505bcf308b48`이다.
각 검사 묶음을 같은 임시 경로에서 두 번씩 실행했다. 수정 후에는 미리 둔 대조 파일과 폴더의 내용을 확인하고 집계에서 제외했다.

| 빌드 | 회차 | 통과한 Rust·Studio 검사 | 누적 폴더 | 폴더 안 파일 | 루트 일반 파일 | 루트 잠금 파일 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 수정 전 | 1 | 132 + 1 | 81 | 408 | 9 | 1 |
| 수정 전 | 2 | 132 + 1 | 161 | 815 | 18 | 1 |
| 수정 후 | 1 | 132 + 1 | 0 | 0 | 0 | 0 |
| 수정 후 | 2 | 132 + 1 | 0 | 0 | 0 | 0 |

기존 두 회차에서 폴더 안에만 185.80 MiB가 남았다. 이슈 등록 시에는 `threat_scan`이 이미 로컬에서
수정돼 있었다. 이 차이를 빼면 폴더 수는 79개와 157개로 이슈의 측정과 일치한다.

## 정리 시점과 검증 근거

- Rust 24개 소스에서 `tempfile::TempDir`이 폴더를 소유한다. 자식 프로세스가 종료되고 파일을 확인할 때까지
  폴더를 유지한다. `tempfile`은 기존에 테스트에서 간접 의존하던 3.27.0을 개발 의존성으로 명시했다.
  Linux와 WASM에서 실행용·테스트용 패키지 이름 및 버전 목록이 모두 수정 전과 일치했다.
- Studio의 버전 고정 검사는 임시 저장소를 만든 직후 `t.after`에 정리를 등록한다.
  해당 모듈 22건을 두 차례 실행해 두 번 모두 통과했고 잔여 파일이 없었다.
- 격리한 실행 환경에서 스캔 검사의 HWP 입력을 잘못된 내용으로 가려 Rust의 단언 실패를 유도했다.
  Studio에서는 `Cargo.toml`을 쓴 직후 `Cargo.lock` 쓰기에 예외를 발생시켰다.
  두 검사가 의도한 위치에서 실패했고, 각 실행이 끝났을 때 대조 파일과 폴더만 남았다.
- 스캔 10건을 한 프로세스에서 스레드 8개로 세 번 실행했다. 기존 고정 경로에 동명 파일을 둔 채
  #1914 2건, 위협 검사 9건, 출처 검사 14건도 실행했다. 모든 검사가 통과했고 기존 파일의 내용과 inode가 유지됐다.
- 출처 검사의 자식 CLI에만 별도 임시 경로를 전달했다. 기존 경로 잠금을 잡고 검사한 뒤 같은 경로를 사용하는
  독립 CLI가 잠금 해제까지 대기함을 확인했다. 해제 후에도 입력 해시 불일치로 종료 코드 3을 반환했고
  출력 파일을 만들지 않았다. 기존 잠금 파일은 유지됐다.

## 재검증 방법

Linux의 전용 작업 트리에서 공개 글꼴만 노출하고 `node scripts/rust-test-suite-manifest.mjs --prepare`를 실행한다.
이번 비교에서는 노출된 다섯 파일의 SHA-256이 두 빌드에서 일치했다. 아래는 수정본의 잔여물을 검사하는 Python 3 코드다.
두 커밋을 포함한 저장소 루트에서 실행한다. 파일별 모듈 이름을 정확히 선택하고 `atomic_file` 검사를 위해 CLI 바이너리도 포함한다.
실제 측정에서는 `cargo nextest list`의 선택 목록과 실행된 132개 이름도 대조했다.

```python
from pathlib import Path
import json, os, subprocess, tempfile

files = subprocess.check_output([
    "git", "diff", "--name-only", "def3f766ef", "4e087a1d68",
    "--", "tests/", "src/atomic_file.rs",
], text=True).splitlines()
assert len(files) == 24
suites = json.loads(Path("tests/suites/manifest.json").read_text())["suites"]
targets = ["--bin", "rhwp"]
for name, members in suites.items():
    if set(files).intersection(members):
        targets.extend(["--test", name])
pattern = "|".join(Path(f).stem for f in files)
commands = [
    ["cargo", "nextest", "run", "--locked", "--cargo-profile", "release-test",
     "--test-threads", "10", *targets, "-E", f"test(/(^|::)({pattern})::/)"],
    ["node", "--test", "--test-name-pattern=a drifted or loose pin",
     "rhwp-studio/tests/subsecond-runtime.test.ts"],
]
for command in commands:
    with tempfile.TemporaryDirectory() as root:
        sentinel = Path(root, "unrelated", "keep.txt")
        sentinel.parent.mkdir()
        sentinel.write_text("keep")
        for _ in range(2):
            subprocess.run(command, env=dict(os.environ, TMPDIR=root), check=True)
            assert set(Path(root).rglob("*")) == {sentinel.parent, sentinel}
            assert sentinel.read_text() == "keep"
```

## 추가 검사와 한계

- 위 재검증 코드로 Rust 132건과 Studio 1건을 두 차례 더 실행했다. 두 회차 모두 대조 파일과 상위 폴더만 남았다.
  이름이 비슷해 선택 범위에 섞일 수 있는 미변경 `injection_scan_contract` 14건도 별도로 두 차례 통과했고 잔여물은 없었다.
  이슈 등록 당시의 실행 목록은 남아 있지 않아 당시 136건의 구성을 단정하지 않았다.
- Chrome에서 개발용 웹 WASM으로 일반 편집기를 열고 [공개 표본](../../samples/field-01.hwp)을 파일 선택 경로로 읽었다.
  대체 글꼴을 선택한 뒤 3쪽과 캔버스 3개를 확인했다. 조판이나 시각 기준값은 바뀌지 않았다.
- Linux에서 #6494의 외부 입력과 Swift 실행 도구는 확인하지 못해 두 경로를 통과 건수에 넣지 않았다.
  테스트가 강제 종료되거나 프로세스가 중단돼 정리 코드가 실행되지 않는 경우는 이번 검증 범위에 포함하지 않았다.
- 수정 전 테스트가 만든 잔여물은 격리 경로에서 집계한 뒤 정리했다. 호스트의 기존 임시 폴더는 보존했다.

## 빌드와 정책 검사

| 구분 | 결과 |
| --- | --- |
| Rust | `cargo fmt --all -- --check`, Native·WASM32·워크스페이스 전체 타깃 Clippy, `cargo build --locked --workspace` 통과 |
| 테스트 구성 | 원본 3,114개와 통합 타깃 48개, 단위 테스트 4,091건과 모듈 295개를 정책 기준으로 확인했다. 배정 정책 24건과 단위 테스트 분류 정책 12건이 통과했다. |
| Studio | 웹·Node용 개발 WASM 빌드, 단위 테스트용·앱용 TypeScript 검사, `npm run build` 통과 |
| Studio 단위 테스트 | 웹용 WASM만 있을 때 3,076건 통과, 2건 생략. Node용 WASM을 빌드한 뒤 `npm test`에서 3,078건 통과, 실패와 생략 모두 0건 |
| 문서 | 변경 문서 4개의 상대 링크가 정상이다. 전체 검사에서 발견한 기존 링크 오류 1건과 메타데이터 오류 96건을 기준 커밋과 항목별로 대조했다. 새 오류는 없다. |

첫 검사에서 이전에 생성한 Rust 테스트 묶음 28개가 최종 소스에서 계산한 배정과 달랐다.
생성기는 각 소스의 바이트 수와 테스트 수로 묶음을 결정한다. 최종 소스로 다시 생성해 배정 전후의 원본 3,094개가
동일하고 별도 타깃 20개가 유지되는지 확인했다. 다시 생성한 뒤 전체 타깃 Clippy와 배정·분류 검사를 통과했다.
최종 배정에서 관련 통합 테스트 묶음 18개와 CLI 바이너리를 선택했다. 두 회차 모두 같은 Rust 132건과
Studio 버전 고정 검사가 통과했고, 남은 항목은 대조 파일과 폴더뿐이었다.
최종 배정으로 실패와 병렬 실행, 잠금 보존도 다시 확인했다. 파생 파일은 커밋에서 제외했다.

로컬 nextest 0.9.137은 권장 버전 0.9.140보다 낮아 실행 시간 관측용 프로필의 JUnit 설정 한 항목을 인식하지 않았다.
이번에는 로컬 실행 목록과 통과 로그를 직접 대조했다. Studio 번들 빌드에서도 Browserslist 데이터 갱신 안내가 있었다.
