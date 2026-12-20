# #10346 네이티브 첫 화면 조판 결과

## 선택적 열기

기존 `workerOpen`은 전체 쪽 수가 확정되면 반환한다.
`workerOpenViewport`는 첫 쪽이 끝나면 준비된 범위를 반환하고 남은 부분은
worker가 입력을 기다리는 동안 조판한다. `info.pageCountComplete`가 거짓이면
`pageCount`는 준비된 범위다. 이때 전체 쪽 수를 표시할 자리는 물음표로 둘 수 있다.
완료 후에는 새 `layoutGeneration`의 화면을 요청한다.

- 전체 상태가 필요한 편집, 저장, 검색, 접근성 및 출력은 남은 조판을 먼저 끝낸다.
- 각 조판 묶음 사이에 취소를 확인한다. 이전 문서와 교체하는 순간부터 취소할 수 없다.
  이미 진행 중인 파서, 글꼴 공급 또는 개별 Skia 호출은 반환을 기다린다.
- 보호 문서는 기존 열기로 보낸다. 동기 열기와 같은 글꼴 공급을 유지한다.
  첫 화면용 글꼴만으로 좁혔을 때 뒤 문단의 측정 폭을 보장할 근거가 없었다.
- ABI v1 기능 플래그로 제공한다. Rust에서 worker 명령과 결과를 전부 열거하는 코드는
  `OpenViewport`, 프레임의 `layout_generation` 및 새 진행 필드를 확인해야 한다.

## 편람 측정

입력은 `samples/2025 행정업무운영 편람(최종).hwp`이다.
SHA-256은 `40d6d05eac4d55bdc4b0c62c42d93af104d5123b447581246f36fd15de7bd46f`다.
Linux 6.1.0-58-cloud-amd64 x86_64, glibc 2.36, Rust 1.93.1의
`release-test` 프로필에서 동일한 Native Skia 라이브러리로 실행했다.
라이브러리 SHA-256은 `7bb1a383af1d0931bd6977a9d56ddf8a2b811cfb2b60c72607f9493741f04751`다.
6쌍의 독립 프로세스에서 쌍마다 순서를 바꿨다. 아래 값은 [실행별 원본](task_m100_10346/navigation.tsv)의 중앙값이다.

| 항목 | 동기 열기 | 부분 열기 |
|---|---:|---:|
| 열기 응답(ms) | 1,448.18 | 445.44 |
| 첫 타일 복사 완료(ms) | 1,640.41 | 637.27 |
| 열기 응답 때 준비된 쪽 | 383 | 1 |
| 전체 쪽 수 확정 관찰(ms) | 1,448.18 | 1,853.94 |
| 프로세스 최대 RSS(B) | 241,440,768 | 250,458,112 |

시간의 원점은 입력을 준비한 뒤 worker를 만들기 직전이다. 첫 타일에는 요청, 렌더,
복사가 포함된다. 동기 경로는 열기 응답 시에, 부분 경로는 첫 타일을 받은 뒤 20ms 간격으로
상태를 조회해 완료를 확인했다. 첫 타일은 빨라졌고 전체 완료 관찰은 늦어졌다.
프로세스 최대 RSS 중앙값도 9,017,344 B 증가했다. 공유 호스트에서 측정한 값이다.
데스크톱 앱의 실제 표시 시점과 물리 GPU 지연은 미측정이다.

별도의 전쪽 검사에서 383쪽의 크기와 [RGBA 해시](task_m100_10346/pages.tsv)가 모두 일치했다.
최초 미리보기 타일도 이 문서에서는 확정 후의 첫 타일과 같았다. 모든 방문 쌍에서
같은 쪽을 다시 요청할 때 타일 재생 횟수는 0이었다. 타이밍을 테스트 통과 조건으로 사용하지 않는다.

## 재현

```sh
cargo build --locked --profile release-test -p rhwp-native-ffi --lib --features native-skia
lib="${CARGO_TARGET_DIR:-target}/release-test/librhwp_native_ffi.so"
probe=bindings/Native/examples/native_long_document_probe.py
doc='samples/2025 행정업무운영 편람(최종).hwp'
mkdir -p output/10346
for i in 1 2 3 4 5 6; do
  modes='sync viewport'
  if [ "$((i % 2))" = 0 ]; then modes='viewport sync'; fi
  for mode in $modes; do
    set --
    if [ "$mode" = viewport ]; then set -- --viewport; fi
    python3 -B "$probe" --library "$lib" "$@" "$doc" >"output/10346/$mode.$i.json"
  done
done
python3 -B "$probe" --library "$lib" --viewport --all-pages "$doc" >output/10346/viewport.json
python3 -B "$probe" --library "$lib" --all-pages "$doc" >output/10346/sync.json
jq -se 'length == 2 and all(.[]; .pageCount == 383 and (.finalPages|length) == 383) and (.[0].finalPages == .[1].finalPages)' output/10346/sync.json output/10346/viewport.json
```

글꼴 검색에는 저장소의 `ttfs/opensource` 디렉터리만 지정한 별도 fontconfig를 사용했다.
같은 라이브러리와 글꼴 설정을 두 경로에 모두 적용한다.
[첫 편집 재현](../working/task_m100_10346_stage1.md), [worker 회귀](../working/task_m100_10346_stage2.md),
[교체 경계](../working/task_m100_10346_stage3.md), [바인딩](../working/task_m100_10346_stage4.md),
[측정 절차](../working/task_m100_10346_stage5.md)에 각 단계의 근거를 남겼다.
