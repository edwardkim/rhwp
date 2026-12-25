# 테스트와 Studio 빌드의 임시 경로 정리 결과

2026년 12월 25~26일 · [#10852](https://github.com/edwardkim/rhwp/issues/10852) · 담당자 `edwardkim`

[구현 계획](../plans/task_m100_10852_impl.md) · [수정 전 재현과 변경 근거](../working/task_m100_10852_stage1.md)

기준은 `15a3eb77d2b487ac5af96bdea0e809982eb4d738`이고, Rust 검사 수정은 `36330a7d0e`,
Studio 검사와 빌드 수정은 `ddd6de918e`이다. Linux에서 검사와 빌드가 소유한 파일을 대상으로
생성 전후의 임시 폴더를 비교했다. 정상 종료, 오류 반환, 병렬 실행에서 새로 남은 항목은 0개였다.

## Rust 반복 실행

한 임시 폴더에 잠금 파일, 과거 검사가 쓰던 고정 파일명, 심볼릭 링크와 빈 폴더를 먼저 만들었다.
각 모듈을 실행한 뒤 경로 목록과 inode, 파일 내용, 입력 표본의 SHA-256을 대조했다.
같은 모듈을 두 프로세스에서 동시에 실행하는 검사도 추가로 수행했다.

| 모듈 | 첫 회차 통과 | 둘째 회차 통과 | 병렬 실행 통과 | 새 잔여 항목 |
| --- | ---: | ---: | ---: | ---: |
| `doclang_export` | 5 | 5 | 5 + 5 | 0 |
| `issue_3587_import_plan` | 8 | 8 | 8 + 8 | 0 |
| `issue_3587_template_plan` | 5 | 5 | 5 + 5 | 0 |
| `run_plan_cas_contract` | 14 | 14 | 14 + 14 | 0 |
| `issue_6757_pdf_font_observation` | 1 | 1 | 1 + 1 | 0 |
| 합계 | 33 | 33 | 66 | 0 |

- 다섯 모듈에 존재하지 않는 자식 실행 경로를 주면 모두 검사 실패로 종료했다.
  실제 PDF 두 개를 쓴 직후 실행기가 오류를 반환한 경우도 두 번 확인했다.
  두 경우 모두 검사 프로세스는 종료 코드 101을 유지했고 임시 항목을 남기지 않았다.
- debug 빌드의 잠금 검사 15건이 통과했다. 동시 쓰기 검사를 별도로 두 번 반복해 두 자식 중
  한쪽만 저장하고 다른 쪽은 종료 코드 3을 반환하는지 확인했다. 실행을 마친 뒤 기존 잠금은 유지됐다.
- 실제 CLI에 대해서는 문서의 정규 경로에 해당하는 잠금을 먼저 잡고 심볼릭 링크를 통해 호출했다.
  자식이 기다리는 동안 같은 잠금 파일을 열었는지 확인한 뒤 잠금을 풀었다. 정규 경로로도 다시 실행했다.
  debug와 release-test 모두 두 호출이 입력 해시 불일치로 종료 코드 3을 반환했다.
  같은 잠금 하나가 유지됐고 입력은 그대로였으며 출력은 생성되지 않았다.
- #6494의 선택적 비공개 원본이 없어 본문 검사 3건은 위 수에 포함하지 않았다.
  공개 표본 `samples/exam_kor.hwp`를 격리된 작업 폴더에 연결해 5쪽 렌더 트리 JSON이 실제로 생기는지
  확인했다. 파일 생성 후 CLI가 정상 종료하거나 오류를 반환해도 출력 폴더와 JSON이 남지 않았다.
  이 대조의 검증 범위는 파일 생성과 정리까지다.

## Studio와 배포 파일

- Studio의 `npm test`는 3,080건 모두 통과했다. 처음에는 Node용 WASM을 찾지 못한 두 건이 있었다.
  `scripts/wasm-pack-locked.sh --target web --out-dir pkg`로 웹 빌드를 새로 만들고 같은 Rust 출력에
  wasm-bindgen 0.2.127의 Node 바인딩을 생성한 뒤 전체 검사를 다시 실행했다. 최종 건너뜀과 새 잔여물은 모두 0개였다.
- 새 정리 검사 두 건은 기준 빌드에서 모두 실패하고 수정 후 Node 22.18.0과 24.15.0에서 각각 통과했다.
  컴파일러 부재, 모듈 로드 실패, 출력 경로 위반을 각각 유도하니 관련 모듈 두 개가 실패 상태를 반환했고
  임시 폴더는 모두 정리됐다. 정상 경로 35건도 통과했다. 기존 파일·링크·폴더와 잠금의 inode는 유지됐다.
- TypeScript 검사와 빌드 보조 코드의 별도 타입 검사, 배포 채널 정책 검사 25건이 통과했다.
  작은 두 프로젝트를 같은 임시 폴더에서 병렬로 빌드해 결과 파일 5개씩이 같은지 확인했다.
  데스크톱 설정 대조군에는 지정한 공개 파일과 HTML만 있고 서비스 워커가 생성되지 않았다.

수정 전 Vite 설정과 수정 후 설정에서 같은 최적화 WASM을 사용했다. 각 실행은 기존 파일이 있는 별도 임시 폴더로
`TMPDIR`, `TMP`, `TEMP`를 지정했다. 파일 수 비교에서 Node의 컴파일 캐시를 구분하기 위해
`NODE_DISABLE_COMPILE_CACHE=1`을 사용했다. 배포 폴더 아래 모든 파일의 상대 경로와 SHA-256을 대조했다.

| 실행 명령 | 대조한 파일 | 달라진 파일 | 수정 전 남은 임시 항목 | 수정 후 |
| --- | ---: | ---: | --- | ---: |
| `npm run build` | 129 | 0 | 폴더 1개와 sw.js 1개 | 0 |
| `npm run build:no-hwpctrl` | 128 | 0 | 폴더 1개와 sw.js 1개 | 0 |
| `npx --offline vite build --base=/rhwp/` | 129 | 0 | 폴더 1개와 sw.js 1개 | 0 |

Pages 설정의 배포용 `sw.js`는 두 빌드 모두 `7cc52fbac347b52370b0b96b7d251134ceb9699a6bb69129c4c0fe235d09c819`였다.
Chrome 159.0.8154.59의 새 프로필에서 로컬 `/rhwp/`로 접속해 서비스 워커 활성화와 사전 캐시 76개를 확인했다.
최초 요청에서 32,679,510바이트의 WASM이 HTTP 200으로 로드됐고 런타임 캐시에 들어갔다.
오프라인으로 전환한 뒤 다시 로드해 같은 새 문서 편집 화면이 열리고 페이지 오류가 없음을 확인했다.

## 로컬 검증과 재현

- `cargo fmt --all -- --check`, 호스트·WASM32·워크스페이스 전체 타깃 Clippy와
  `cargo build --locked --workspace`가 통과했다. 검사 코드를 변경했으며 제품의 조판·저장·CLI는 그대로다.
- 테스트 소스 3,114개, 통합 타깃 48개와 단위 검사 4,091개·모듈 295개의 정책 대조가 통과했다.
  테스트 배정과 단위 검사 분류에 대한 정책 검사 36건도 통과했다.
- `cargo nextest list`의 선택 목록 33건이 두 회차의 통과 목록과 각각 일치했다. 로컬 nextest 0.9.137은
  권장 버전 0.9.140보다 낮아 실행 시간 관측 프로필의 JUnit 설정 한 항목에 대해 경고했다.
  검증에 사용한 프로필은 기본값이다. 목록에서 제외된 다른 검사는 통과 수에 합산하지 않았다.
- 변경 문서 4개의 상대 링크와 공백 검사가 통과했다. 저장소의 문서 검사에서 확인한 기존 링크 오류 1건과
  메타데이터 오류 96건은 기준 커밋과 항목별로 일치했다. 추가된 오류는 없다.

Linux에서 `node scripts/rust-test-suite-manifest.mjs --prepare`로 테스트 묶음을 생성한 뒤
아래 코드를 저장소 루트에서 실행하면 매 회차의 잔여 경로와 대조 파일을 확인할 수 있다.
검증 환경에서는 저장소의 공개 글꼴 5개를 노출하고 PDF 관측에 필요한 함초롬 웹폰트 두 개를
검증된 캐시에서 읽도록 했다. 캐시는 검사 대상 폴더 밖에 두었다.

```python
from pathlib import Path
import json, os, subprocess, tempfile

modules = {'doclang_export', 'issue_3587_import_plan', 'issue_3587_template_plan',
           'run_plan_cas_contract', 'issue_6757_pdf_font_observation'}
suites = json.loads(Path('tests/suites/manifest.json').read_text())['suites']
args = ['cargo', 'nextest', 'run', '--locked', '--cargo-profile', 'release-test',
        '--test-threads', '6', '--no-fail-fast']
selected = set()
for target, sources in suites.items():
    found = {Path(s).stem for s in sources} & modules
    if found:
        args.extend(['--test', target])
        selected |= found
assert selected == modules
args.extend(['-E', 'test(/(^|::)(' + '|'.join(sorted(modules)) + ')::/)'])
with tempfile.TemporaryDirectory() as d:
    root = Path(d)
    keep = root / 'keep.lock'
    keep.write_bytes(b'keep')
    inode = keep.stat().st_ino
    for attempt in (1, 2):
        subprocess.run(args, env=dict(os.environ, TMPDIR=d, TMP=d, TEMP=d), check=True)
        assert list(root.iterdir()) == [keep]
        assert keep.stat().st_ino == inode and keep.read_bytes() == b'keep'
        print('attempt', attempt, 'unchanged, remaining=0', flush=True)
```

Studio의 신규 검사는 `rhwp-studio`에서 `node --test tests/build-temp-lifetime.test.ts`로 재현할 수 있다.
이번 검증은 각 실행이 직접 생성한 임시 파일에 한정했다. 실행 중인 다른 프로그램의 파일, 실제 CLI의
잠금 파일과 기존 캐시는 삭제하지 않았다. 강제 종료나 전원 중단 후의 일괄 정리도 범위에서 제외했다.
