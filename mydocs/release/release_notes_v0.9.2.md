# rhwp v0.9.2 — 문서 저장·편집과 PDF 호환성

## [0.9.2] — 배포 준비

HWP·HWPX를 편집하고 다시 열 때 표와 글상자의 배치를 보존하는 작업과, PDF 가져오기·내보내기 보정이 중심입니다. 배포 상태는 채널마다 확인할 수 있습니다.

### 조판과 저장

- 중첩 표의 이어받기·마지막 행, 셀 안 개체의 배치와 표 뒤 빈 문단의 쪽 소속을 보정했습니다. 연구노트처럼 한 문단에 표가 여럿 있는 문서에서는 셀을 편집한 뒤에도 표 순서가 보존됩니다. [#9495](https://github.com/edwardkim/rhwp/pull/9495) · [#9910](https://github.com/edwardkim/rhwp/pull/9910) · [#9922](https://github.com/edwardkim/rhwp/pull/9922)
- HWP 저장 시 그림·개체의 연결 레코드를 보존하고, HWPX 재저장 시 줄·중첩 표·병합 셀의 배치를 보강했습니다. [#9304](https://github.com/edwardkim/rhwp/pull/9304) · [#9890](https://github.com/edwardkim/rhwp/pull/9890) · [#9923](https://github.com/edwardkim/rhwp/pull/9923)
- 글꼴 선택과 기호, 수식 외곽, 차트의 값축과 범례 배치를 보정했습니다. [#9322](https://github.com/edwardkim/rhwp/pull/9322) · [#9444](https://github.com/edwardkim/rhwp/pull/9444) · [#9473](https://github.com/edwardkim/rhwp/pull/9473)
- 문단 일부를 조판할 때 같은 인라인 로고가 중복 표시되는 문제를 해결했습니다. [#9929](https://github.com/edwardkim/rhwp/pull/9929)

- 티베트어·미얀마어 겹자음과 선행 모음의 배치를 보정하고, HWP5 변경 추적 문단의 저장 줄을 보존합니다. [#9940](https://github.com/edwardkim/rhwp/pull/9940)

### Studio와 Native 연동

- 메모 편집과 인쇄, 누름틀 사이 이동, 긴 선택 범위, 그림을 포함한 링크의 편집·저장 재열기를 보강했습니다. 같은 색 형광펜을 다시 칠해 지울 수 있고, 들여쓰기의 입력 길이와 기존 서식 복사를 구분해 보존합니다. [#9183](https://github.com/edwardkim/rhwp/pull/9183) · [#9380](https://github.com/edwardkim/rhwp/pull/9380) · [#9424](https://github.com/edwardkim/rhwp/pull/9424) · [#9447](https://github.com/edwardkim/rhwp/pull/9447) · [#9578](https://github.com/edwardkim/rhwp/pull/9578) · [#9821](https://github.com/edwardkim/rhwp/pull/9821)
- Windows 참조 편집기의 한글 조합과 연속 삭제 응답을 개선했고, 공용 Native 편집 명령·렌더링 연결을 확대했습니다. 이 릴리즈의 Native 범위는 연동 API와 참조 구현까지입니다. 완성 앱의 설치 패키지와 서명은 각 다운스트림 프로젝트에서 다룹니다. [#9616](https://github.com/edwardkim/rhwp/pull/9616) · [#9780](https://github.com/edwardkim/rhwp/pull/9780) · [#9863](https://github.com/edwardkim/rhwp/pull/9863)

### PDF와 개발자 안내

- 편집용 PDF 가져오기에서 짧은 경로와 상자 안의 글자, 원본 쪽 오류 보고를 보정했습니다. 시작점만 있는 경로 때문에 문서 전체의 가져오기가 중단되던 문제를 해결했습니다. [#9526](https://github.com/edwardkim/rhwp/pull/9526) · [#9761](https://github.com/edwardkim/rhwp/pull/9761) · [#9829](https://github.com/edwardkim/rhwp/pull/9829)
- PDF 내보내기에서 Windows 글꼴 조회와 부분 임베딩을 개선하고 책갈피·링크와 SVG 그림·평행 실선의 보존을 보강했습니다. CLI, Rust, WASM 및 Studio 연동 예제와 자원 한도는 [PDF 개발자 시작 안내](../manual/pdf_developer_onboarding.md)에 있습니다. [#9316](https://github.com/edwardkim/rhwp/pull/9316) · [#9737](https://github.com/edwardkim/rhwp/pull/9737) · [#9779](https://github.com/edwardkim/rhwp/pull/9779) · [#9787](https://github.com/edwardkim/rhwp/pull/9787) · [#9802](https://github.com/edwardkim/rhwp/pull/9802)

### 배포와 검증

- 제품 및 브라우저 확장 후보는 0.9.2입니다. crates.io는 본체·차트·문서 암호 처리 크레이트 3개의 새 버전을 준비하고 기존 공개 버전 11개를 재사용합니다. 최소 Rust 버전은 1.93.1입니다.
- Rust·Native Skia·프런트엔드 회귀는 최종 `devel`에서 실행합니다. 승격 PR과 태그 CI는 동일 트리의 성공 증거를 재사용하고, 실제 배포 CLI는 패키지에서 꺼내 검사합니다. [#9941](https://github.com/edwardkim/rhwp/pull/9941)
- 검토에 사용한 기준 빌드를 검증해 재사용하고, WASM 전쪽 캡처에서 시간 초과가 발생한 작업자만 재시도합니다. [#9916](https://github.com/edwardkim/rhwp/pull/9916) · [#9925](https://github.com/edwardkim/rhwp/pull/9925)

### 기여자

v0.9.1부터 준비 기준 `530bd909b27a5b50b1d3bd8b58697ae9d9d3d18c`까지 1,940개 커밋의 Git 저자·공동 저자와 원 PR을 대조했습니다. 기여자 22명과 Dependabot에 감사합니다.

<!-- release-contributors:v0.9.2:start -->
- @ArcSolver
- @cozykbin
- @donggyun112
- @edwardkim
- @emptinessform
- @greenoceanplanet
- @hyunmyungJaneLee
- @jangster77
- @JinHo-von-Choi
- @johndoekim
- @marsimon
- @pblsketch
- @planet6897
- @postmelee
- @puckqook
- @Raphael-KR
- @Rero0124
- @semanticist21
- @seo-rii
- @seunghyeon1004
- @sjpark-glitch
- @turbobit
<!-- release-contributors:v0.9.2:end -->

[기여자 원장](../tech/investigations/release-v0.9.2/contributor-ledger.json)
