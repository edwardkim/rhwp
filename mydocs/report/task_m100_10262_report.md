# #10262 Native Skia 재생 캐시 결과

[수행 계획](../plans/task_m100_10262.md)과 [구현 계획](../plans/task_m100_10262_impl.md)에 따라
#10259의 Native 세션이 공유하는 쪽을 반복해서 그렸다. 비교한 소스는
`1e600e3fc1dcf2e7f497ca833eefdcdf24b9fd81`와
`77797fd6e29b6e688ccc58f1d89bf5cd56166c93`다.

## 작업량

- [조회 순서](../working/task_m100_10262_stage1.md) — 64개 키를 4,096회 순환 조회할 때
  비교가 266,240회에서 4,096회로 줄었다. 회귀는 일치 확인 뒤 추가 비교를 센다.
- [원본 해시](../working/task_m100_10262_stage2.md) — 같은 arena를 64회 읽은 원본 입력량은
  67,109,632바이트에서 1,048,588바이트로 줄었다. 자원 변경 시 다시 계산한다.
- [글꼴](../working/task_m100_10262_stage3.md) — 3-face TTC 원본은 한 번 복사한다.
  기본 시스템 family 목록은 프로세스에서 한 번 열거한다. 실행 중 새로 설치한
  시스템 글꼴은 다음 프로세스에 반영된다. 직접 공급하는 글꼴은 세션별로 바꿀 수 있다.
- [색인](../working/task_m100_10262_stage4.md) — 마지막 불변 쪽만 약하게 참조한다.
  1배·1배·0.5배 세 번의 전체 쪽 렌더에서 색인을 한 번 만들고 내용 digest를 재사용했다.
  매 요청의 배율과 출력 옵션은 별도로 키에 반영한다.
- [재생 평면](../working/task_m100_10262_stage5.md) — 공개 문서 15쪽에서 루트 평면 판정의
  노드 방문 수는 5,317회에서 2,581회로 줄었다. SVG는 하위 그룹의 판정도 재사용한다.
- [셰이핑과 JPEG](../working/task_m100_10262_stage6.md) — 검증된 Face 복제와 색 JPEG의
  RGBA 확장 지연을 적용했다. 글꼴 결과 캐시 상한과 회색 판정용 디코드는 유지했다.
  표·문단의 정적 힌트 확대는 일부 문서에서 재기록이 늘었다. 이미지 메모리 증액과
  쪽 크기·자원 digest를 키에서 빼는 변경도 근거가 부족해 제외했다.

## 예열한 첫 쪽의 키 계산과 재생

[공개 문서 4종](task_m100_10231_report.md#공개-입력-기준선)의 첫 쪽을 1배로
12회 연속 렌더했다. 첫 회를 빼고 11회 중앙값을 구한 뒤, 실행 순서를 바꿔 반복한
세 쌍의 중앙값을 냈다. 아래는 μs 단위다. 각 셀은 선행판 → 구현판 순서다.

| 문서 | 키 계산 | 키 계산을 뺀 재생 | 준비 전체 | 재생 전체 |
| --- | ---: | ---: | ---: | ---: |
| KMCC | 677.76 → 341.47 | 248499.53 → 249166.20 | 1015.23 → 93.10 | 249562.29 → 249429.70 |
| NIFS | 521.43 → 331.64 | 189138.96 → 170011.09 | 1043.77 → 94.89 | 192191.33 → 170238.31 |
| 서울 남부 | 526.05 → 494.20 | 440839.83 → 449607.07 | 1880.30 → 75.99 | 441302.04 → 449976.48 |
| 서울 서부 | 424.33 → 650.16 | 7476.20 → 15455.74 | 524.02 → 95.56 | 7832.84 → 15751.04 |

네 문서에서 계산한 키 시간은 나머지 재생보다 짧았다. 준비 전체는 줄었지만
서울 서부의 재생 전체가 두 배가량 늘었고 서울 남부도 길어졌다. 서부의 선행판 자체도
세 실행의 중앙값이 각각 18.03, 7.62, 7.83ms여서 증가한 두 입력을 더 확인했다.

### CPU 고정 추가 실험

두 실행 파일을 그대로 사용해 각 문서에서 `taskset -c 2`로 논리 CPU를 고정했다.
선행·구현과 구현·선행 순서를 번갈아 10쌍 실행했다. 아래는 각 11회 중앙값 10개의
중앙값이다. 단위와 열의 뜻은 위와 같다. [전체 결과](task_m100_10262/affinity.tsv)

| 문서 | 키 계산 | 키 계산을 뺀 재생 | 준비 전체 | 재생 전체 |
| --- | ---: | ---: | ---: | ---: |
| 서울 남부 | 581.89 → 470.47 | 581433.08 → 567813.66 | 2162.01 → 77.58 | 581945.60 → 568224.92 |
| 서울 서부 | 431.56 → 387.91 | 17046.28 → 16133.44 | 534.59 → 84.84 | 17494.05 → 17190.92 |

같은 증가가 반복되지는 않았다. CPU 사용을 독점하지 않은 공유 호스트에서 측정한 결과이므로
전체 재생 시간의 개선이나 회귀 여부는 단정하지 않는다. 회귀 검사에는 작업량만 사용한다.

[원본 TSV](task_m100_10262/keys.tsv)의 iteration 0은 예열이다.
준비와 재생은 기존 Skia 타이머 범위다. 키 계산은 자원 확인, 쪽 seed, 그룹·글리프와
이미지 키 생성의 합이다. 중첩 호출은 한 번만 센다. 키를 제외한 재생 시간은 재생 중의
키 계산만 뺀 값이다. 측정 코드의 시계 호출 비용도 포함한다. 네이티브 출력의 픽셀 복사,
화면 표시 시간과 분리한 진단이다. 시각 검증과 전체 회귀에는 이 타이머를 넣지 않는다.

## 재현

Linux x86_64, Rust 1.93.1, Skia 0.158.0, 기본 시스템 글꼴 환경에서
두 소스의 dev 라이브러리를 사용했다. Cargo 의존성과 컴파일 설정을 맞추고
직접 rustc로 계측용 rlib만 다시 만들었다. 절대 시간은 회귀 기준에 쓰지 않는다.

기본 작업공간 루트에서 아래 Bash 명령을 실행한다. [공용 검토 경로](../manual/pr_review/local_validation.md#고정-review-target과-실행-환경)를
먼저 고정하고 다른 Cargo 작업이 끝난 뒤 한 임시 작업 트리에서 두 판을 순차 빌드한다.
빌드 경로를 분리하라는 사용자 지시가 있는 환경은 그 지시를 따른다. 이 보고서의
기존 측정 환경에서는 서로 다른 소스 트리의 동일 패키지 산출물이 섞이지 않도록
그 지시에 따라 경로를 분리했다.

```bash
set -euo pipefail
root=$(git rev-parse --show-toplevel)
export CARGO_TARGET_DIR="$root/target/pr-review"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0
dir="$CARGO_TARGET_DIR/debug"
out=$(mktemp -d)
probe="$out/probe"
mkdir "$probe"
for name in replay_probe.rs keys.rs measure_keys.py; do
  git show "c7664c34f8164a51d919f887c51bd51456a93b6c:mydocs/report/task_m100_10262/$name" >"$probe/$name"
done
before=1e600e3fc1dcf2e7f497ca833eefdcdf24b9fd81
after=77797fd6e29b6e688ccc58f1d89bf5cd56166c93
inputs=(samples/hwpx/korean-public-institutions/kmcc-meeting-results-2026.hwpx samples/hwp/korean-public-institutions/{nifs-fisheries-climate-2024,seoul-south-program-form-2026,seoul-west-delegation-rules-2023}-script-free.hwp)
git worktree add --detach "$out/source" "$before"
cd "$out/source"
```

선행판의 화면 트리 복사본에 표와 한 줄 본문 단락 힌트를 넣어 비교한다.
[실험 원본](task_m100_10262/hints.tsv)의 비교용 RGBA는 같은 순서로 그린 별도
렌더러에서 얻었다. 타이머는 작업량과 다르게 실행 부하에 민감하다.

```bash
cargo build -p rhwp --locked --features native-skia --lib
rustc --edition 2021 -O "$probe/replay_probe.rs" --extern rhwp="$dir/librhwp.rlib" -L "dependency=$dir/deps" -o "$out/replay-probe"
"$out/replay-probe" --hints --rgba "${inputs[@]}" >"$out/hints.tsv"
```

같은 셸에서 각 판의 계측용 소스 두 개만 bwrap으로 덮어 보이게 한다.
계측 빌드만 판마다 다른 rustc 메타데이터로 구별해 일반 빌드의 결과를 재사용하지 않는다.
다음 빌드가 라이브러리를 덮어쓰기 전에 실행 파일을 SHA별로 보관한다.
문서마다 새 프로세스를 실행하며 가운데 회차에서 순서를 바꾼다.

```bash
for rev in "$before" "$after"; do
  git switch --detach "$rev"
  inst="$out/$rev"
  python3 "$probe/measure_keys.py" "$inst"
  bwrap --bind / / --ro-bind "$inst/cache.rs" "$PWD/src/renderer/skia/cache.rs" \
    --ro-bind "$inst/renderer.rs" "$PWD/src/renderer/skia/renderer.rs" \
    cargo rustc -p rhwp --locked --features native-skia --lib -- -C metadata="probe_$rev"
  rustc --edition 2021 -O "$probe/keys.rs" --extern rhwp="$dir/librhwp.rlib" -L "dependency=$dir/deps" -o "$inst/keys"
done
for round in 1 2 3; do
  order=("$before" "$after")
  if [[ $round == 2 ]]; then order=("$after" "$before"); fi
  for rev in "${order[@]}"; do
    for f in "${inputs[@]}"; do "$out/$rev/keys" "$f"; done >"$out/$rev/round-$round.tsv"
  done
done
cd "$root"
git worktree remove "$out/source"
printf '측정 결과 %s\n' "$out"
```

## 제출 검증

제출판의 별도 작업 트리에서 검사한 Cargo·Native Skia 회귀와 최적화한 fresh WASM,
15쪽의 Native·WASM 실루엣 원문, Native PNG·SVG와 Direct PDF 추출 텍스트 비교,
기준·제출 SHA와 실제 환경은 PR 본문에 기록한다. 물리 GPU와 기기 지연은 미측정이다.
