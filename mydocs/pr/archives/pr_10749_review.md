# PR #10749 검토 — Studio 페이지 단축키의 포커스 처리

## 판정

**메인터너 보정 후 승인.** 정확한 후보 코드의 로컬 검증을 완료했다. [통합 PR #10758](pr_10758_review.md)의 [코드 CI](../assets/issues-oldest-batch31-20261224/code-ci.json)가 통과했다. [전체 로컬 검증](../assets/issues-oldest-batch31-20261224/local-validation.json).

## 원 PR과 보정

- [#10749](https://github.com/edwardkim/rhwp/pull/10749), qetqet910, 원 head `72c67569399a88cb00975881bf40d7b07491677d`, 적용 `c9fd766bc011d6aba59054c87dfc9575c2ccfe2d`, [#10748](https://github.com/edwardkim/rhwp/issues/10748). #10459·#10500의 기여 이력이 있다.
- 본문 밖의 Ctrl+F/P/O를 찾기·인쇄·열기 명령으로 처리한다. 기본 전파, 도달 여부, 중복 실행, 다양한 포커스, IME, 모달·팔레트, 키 반복과 그리기 모드의 포커스 보존을 대조했다.
- macOS의 글자 크기·찾기 입력란에서 물리 Ctrl+F/P/O가 앱 명령을 실행하며 기본 편집 동작을 차단하는 6건을 직접 재현했다. 보정 `6c0304c5ce`에서 입력란 소유권 판정을 capture·bubble에 공통 적용한다. Command 조합과 일반 플랫폼 Ctrl 조합을 기존대로 검증했다. [보정 분석](../../tech/investigations/pr10749/macos-native-text-shortcuts.md).
- 원 PR+추가 반례 84건 중 보정 전 78건 통과와 6건 실패, 보정 후 84건 통과. TypeScript·단위 검사 3,061건 통과, 2건 skip.

최종 fresh WASM을 내려받은 Mac Chrome에서 페이지 단축키·문서 저장·한컴 2022 단축키·명령 팔레트·찾기 IME 브라우저 검사 5개가 통과했다. Studio 배포 빌드의 PDF 및 뷰포트 Worker도 같은 후보 WASM 해시를 사용했다.

공통 조판 원칙 비해당. 키 전달과 명령 호출 조건만 변경되고 Rust 레이아웃, 출력, 저장 데이터는 변경하지 않는다.

검증 입력 커밋 확인은 비해당이다. 브라우저가 새 빈 문서와 입력 컨트롤을 만들어 테스트했다.
