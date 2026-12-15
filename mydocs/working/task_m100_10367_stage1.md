# #10367 단계 1 · Linux Flutter에서 같은 텍스처를 다시 읽는 비용

`FlTextureGL.populate`는 이미 그린 프레임에도 `GlStateGuard`를 만들었다.
이 객체는 컨텍스트가 보고한 모든 텍스처 유닛과 유니폼 바인딩을 저장하고
복원한다. 각각 256개까지 허용된다. 실제 그리기는 이미 생략되고 있었다.

`RasterRegistry::populate_guarded`는 슬롯의 소유 스레드와 현재 컨텍스트를
확인한 뒤, 제출·종료·캐시 회수에 쓰는 잠금 아래에서 최신 프레임과 마지막으로
그린 프레임의 일련번호, 기기 세대, 오류, 회수 대기 여부를 함께 검사한다.
그대로 반환할 수 있는 대상이 없으면 잠금을 풀고 GL 상태를 저장한 뒤 기존
`populate`에서 다시 판단한다. 저장에 실패해도 회수 요청은 큐에 남는다.
다른 텍스처가 종료된 슬롯을 대신 정리하지 않는다. 게시 알림은 그대로 보낸다.

## 작업량 비교

같은 프레임을 한 번 그리고 새 컨텍스트 래퍼로 32번 더 요청했다.
`CountingGuard` 생성·소멸 횟수와 테스트용 브리지의 그리기 횟수를 셌다.

| 검사 조건 | 저장 | 복원 | 그리기 |
| --- | ---: | ---: | ---: |
| 이전처럼 매번 상태를 저장하는 대조군 | 33 | 33 | 1 |
| 같은 프레임 재사용 | 1 | 1 | 1 |

`only_current_idle_front_skips_gl_state_capture`는 텍스처·FBO·크기 일치와 함께
회수, 재생 실패 후 재시도, 컨텍스트 교체와 종료 시의 저장·복원 횟수를 확인한다.
`guarded_sampling_rechecks_work_after_a_miss`는 다른 스레드, 현재 컨텍스트 상실,
저장 실패, 상태 저장 도중 UI 스레드에서 발생한 제출·종료를 재현한다.

## 검증

Debian 12 x86_64, g++ 12.2.0, C++17에서 기존 21건 332개 검사와 추가 후 23건
419개 검사가 통과했다. 타일 그룹, 게시 알림, 캐시 지표·회수 검사와 Python
계약 검사 18건·31건도 통과했다. Flutter 3.47.9 Linux 엔진
`89c39edfdfae2949f6806e4a315c0c08522238b7`의 공개 헤더와 공유 라이브러리로
플러그인을 컴파일하고 링크했다. Mesa 22.3.6 llvmpipe에서 OpenGL 3.3·4.5,
GLES 3.0·3.1·3.2의 상태 복원과 삭제된 텍스처·FBO 이름 처리 검사를 통과했다.
물리 GPU 시간과 실제 Flutter 앱의 표시 지연은 미측정이다.

`ENGINE`은 위 Linux x64 debug 엔진 디렉터리, `DEV`는 GTK 3·epoxy·EGL 등
Debian 개발 패키지를 푼 경로다. 각 명령은 저장소 루트에서 시작한다.

```bash
G=$(mktemp -d)
mkdir "$G/native"
git show HEAD:bindings/swift/Sources/CRhwpNative/rhwp_native_ffi.h > "$G/native/rhwp_native_ffi.h"
export GDK_BACKEND=x11 LIBGL_ALWAYS_SOFTWARE=1 MESA_SHADER_CACHE_DISABLE=true NO_AT_BRIDGE=1
xvfb-run -a python3 -B bindings/Flutter/linux/tests/check_linux_plugin.py \
  --output "$G/check" --dev-root "$DEV" --native-include "$G/native" \
  --flutter-engine "$ENGINE" --gl-state --gles-state
MESA_GL_VERSION_OVERRIDE=3.3 xvfb-run -a "$G/check/gl-state-test"
for version in 3.0 3.1 3.2; do
  EGL_PLATFORM=surfaceless MESA_GLES_VERSION_OVERRIDE="$version" "$G/check/gl-state-test" --gles
done
```

대조군은 임시 헤더에서 재사용 분기만 제거했다. 아래 출력의 세 열은 저장,
복원, 그리기 횟수다. 대조군에서는 반복 후 저장·복원 1회 검사가 실패하고
현재 구현에서는 통과한다.

```bash
set -eu
G=$(mktemp -d)
cd bindings/Flutter/linux
sed '/^    const auto cached = reusable_front(/,+1d' texture_state.h > "$G/control.h"
for mode in control current; do
  extra=()
  if [ "$mode" = control ]; then extra=(-include "$G/control.h"); fi
  sed '/^  CHECK(CountingGuard::saved == 1 /i\  std::cout << CountingGuard::saved << " " << CountingGuard::restored << " " << bridge->renders << std::endl;' tests/texture_state_test.cc |
    g++ -std=c++17 -Wall -Wextra -Werror -pthread -I. "${extra[@]}" texture_state.cc -x c++ - -o "$G/$mode"
  result=0
  "$G/$mode" || result=$?
  echo "$mode exit=$result"
  if [ "$mode" = control ]; then test "$result" -eq 1; else test "$result" -eq 0; fi
done
```
