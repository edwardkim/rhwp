# [#8127](https://github.com/edwardkim/rhwp/issues/8127) Studio 진입 전 law 세션 확인

## 원인과 수정

명시적으로 연결한 환경에서 편집기를 시작하기 전에 기존 세션을 확인한다. 로그인으로 돌아갈 경로와 세션 검사 실패 처리를 분리했다.

[선행 분석](../../../../../mydocs/working/task_m100_8127_stage1.md) · 분석 커밋 `403d135cd7` · 수정 커밋 `34f1a1726b`

## 검증

한국어·영어 Chrome에서 모의 서버의 401, 503, 정상 응답과 재시도, 반복 이동 차단을 확인했다. 실제 law의 쿠키·CORS·로그인 반환 경로는 운영 서버에서 확인해야 한다.

[재현 경로](../../../../../rhwp-studio/index.html) · [입력과 SHA-256](../inputs.json)

[한국어](../studio-new-law-ko.txt) · [영어](../studio-new-law-en.txt)
