# #10367 GPU 표시와 worker 대기 결과

## 검증된 범위

| 대상 | 실험 결과 |
| --- | --- |
| [Linux Flutter](../working/task_m100_10367_stage1.md) | 한 프레임을 33번 읽을 때 상태 저장·복원이 각각 33회에서 1회로 감소했다. 그리기는 양쪽 1회였다. |
| [Flutter worker](../working/task_m100_10367_stage2.md) | 유일한 worker에 다른 대기 요청이 없을 때 4ms 이내의 알림 대기를 요청했다. GCC와 Clang, 직접·동적 연결 조합별 모의 계약 16건을 통과했다. |
| [Vulkan](../working/task_m100_10367_stage3.md) | 0.158.0과 선택 기능으로 맞췄다. lavapipe에서 1·2·4 요청을 처리하고 0·3·8을 거부했다. 실제 내부 표본 수는 미확인이다. |
| [D3D12](../working/task_m100_10367_stage4.md) | 1ms 간격 조회를 이벤트 대기로 교체했다. 가상 시계와 장치 상태를 사용하는 검사 3건, 두 Windows 대상의 API 형식 검사를 통과했다. |
| [GL 타일](../working/task_m100_10367_stage5.md) | Mesa llvmpipe에서 96픽셀 스크롤 시 레이어 방문이 42회에서 3회로 감소했다. 첫 화면과 스크롤 화면의 픽셀 해시는 변경 전후 각각 같았다. |
| [장치별 수명](../working/task_m100_10367_stage6.md) | 외부 소비자 완료와 자원 반환을 구분했다. 물리 GPU, Windows·macOS 실기기 검증은 미측정이다. |

Linux에서 소프트웨어 GL·GLES 및 Vulkan을 사용했다. 방문 수는 Rust의 작업량이며
현재도 전체 크기의 GL 작업 표면을 할당한다. 프레임 시간과 메모리 개선을
판정하지 않았다. Dart·Flutter 앱의 실제 입력 지연도 미측정이다.

[GL 타일 계약](../tech/native_gl_tiles.md)과
[호스트 surface 계약](../tech/native_skia_host_surface.md)에 실행 방법과
측정 필드를 기록했다. CI 워크플로와 기존 픽셀 판정 기준은 유지했다.
