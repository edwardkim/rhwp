# #10351 네이티브 호스트에서 PDF 가져오기 선택

PDF 열기를 사용하지 않는 호스트는 `rhwp-native-ffi`만 선택하고
`--no-default-features --features native-skia`로 빌드할 수 있다.
기본 빌드에서는 기존 PDF 가져오기를 유지한다. 기존에 기본 기능을 끄고
PDF를 열던 소비자는 `pdf-import`를 명시해야 한다. 사용 중인 라이브러리의
실제 지원 여부는 `rhwp_session_capabilities`의 `pdfImportSupport`로 확인한다.

- [의존성 비교](../working/task_m100_10351_stage1.md)에서 Linux 기본 구성
  패키지 이름 269개 중 46개가 빠졌다.
- [입력 검사](../working/task_m100_10351_stage2.md)로 기본·제외·혼합 세 구성의
  기능 보고와 공개 PDF 열기 결과가 일치함을 확인했다.
- [크기와 기능 비교](../working/task_m100_10351_stage3.md)에서 Linux의
  `release-test` 공유 라이브러리가 26,190,256바이트(34.75%) 작아졌다.
  Native Skia의 PDF 출력과 편집·저장 검사는 두 구성에서 통과했다.

Windows 단일 실행 파일과 macOS 앱의 크기는 미측정이다. 제품에서 사용하는
기능과 배포 설정은 변경하지 않았다.
