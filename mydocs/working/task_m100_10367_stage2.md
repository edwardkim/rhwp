# #10367 2단계 — Flutter 문서 worker 완료 대기

## 변경 근거와 범위

`bindings/Native/src/session.rs`는 `workerWait`를 알리고 `workerPoll.waitMs`를
최대 10ms로 제한해 완료 채널을 기다린다. Flutter owner는 매번 즉시
조회했고 Dart는 빈 응답 뒤 처음 1ms, 이후 4ms를 더 기다렸다.

- owner에 wake 콜백과 해당 기능이 있고, 요청한 worker가 유일한 worker이며,
  처리 중인 poll 외에 예약·대기·미수신 RPC가 없고 종료 중이 아닐 때만
  `waitMs: 4`를 전송한다. 이미 완료된 작업은 즉시 반환된다.
- 나머지 경우에는 기존 요청 형태로 즉시 조회한다. 대기 전에 잠금을 풀어
  새 명령을 접수할 수 있게 한다. 대기를 시작한 뒤 도착한 취소·종료·입력은
  이미 시작한 1회의 대기가 끝나야 실행될 수 있다. 4ms는 요청한 제한이며
  OS 스케줄링을 포함한 응답 시간의 상한은 아니다.
- Dart는 해당 기능이 있는 실제 owner에서 빈 응답까지 걸린 정수 밀리초를
  재시도 간격에서 빼고, 남은 간격이 없으면 다음 이벤트에서 재개한다.
  작업이 없으면 새 poll을 예약하지 않는다. 문서 FIFO, GPU 텍스처 콜백,
  Native ABI와 완료값·버퍼의 소유권은 그대로 둔다.

## 검사

Linux x86_64, Python 3.11.2, GCC 12.2.0 및 Clang 21.0.0에서 검사했다.
mock은 대기 인자와 호출 횟수를 기록하고 지정한 시점의 완료를 모사한다.
실제 경과 시간으로 합격 여부를 정하지 않는다.

- 변경 전 owner(`8c9ccdfbbd51`)와 새 검사에서는 16개 중 단일 worker 대기
  검사만 실패했다. 3ms 뒤 완료를 가정한 첫 조회가 빈 응답이었다.
- 변경 후 두 컴파일러에서 동적 로딩과 직접 링크 각각 16/16 통과했다.
  3ms 조건은 첫 호출에서 완료되고 5ms 조건은 한 번 조회 후 빈 응답을
  반환했다. wake 미등록, 구버전, worker 2개, 대기 중인 취소와 새 입력,
  종료 상태에서는 대기를 요청하지 않았다. 취소·입력 응답의 FIFO도 확인했다.
- 실제 Rust worker와 Flutter 앱의 호출 횟수·입력 지연·전력 차이는 미측정이다.
  이 환경에는 Dart·Flutter SDK가 없어 Dart 타이머의 실행 검증은 남아 있다.

## 재현

저장소 루트에서 다음 명령으로 검사한다.

```bash
set -eu
out=$(mktemp -d)
git show HEAD:bindings/swift/Sources/CRhwpNative/rhwp_native_ffi.h > "$out/rhwp_native_ffi.h"
cd bindings/Flutter
flags=(-std=c11 -O2 -fPIC -shared -pthread -Wall -Wextra -Werror)
for compiler in cc clang; do
  "$compiler" "${flags[@]}" src/owner_dispatcher.c -o "$out/dispatcher.so" -ldl
  "$compiler" "${flags[@]}" test/support/mock_native.c -o "$out/mock.so"
  "$compiler" "${flags[@]}" -DRHWP_FLUTTER_LINKED_NATIVE -I"$out" \
    src/owner_dispatcher.c test/support/mock_native.c -o "$out/linked.so"
  python3 test/native_owner_contract.py --dispatcher "$out/dispatcher.so" --mock "$out/mock.so"
  python3 test/native_owner_contract.py --dispatcher "$out/linked.so" --linked
done
```
