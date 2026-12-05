# PR #9820 리뷰 — 도형 묶기 대상 주소 검증

## 최종 판정

**승인.** 잘못된 주소 표현은 편집 전에 거절되고 정상 묶기가 양 형식의 저장과 재열기에서 보존된다. 병합 전에 최신 head, 대상 브랜치, required check와 작업지시자 승인을 다시 확인한다.

## 접수 정보

- 원 PR은 turbobit의 [#9820](https://github.com/edwardkim/rhwp/pull/9820)이며, 참조 이슈는 [#9768](https://github.com/edwardkim/rhwp/issues/9768)이다. edwardkim 지정은 API로 재확인했다.
- 메인테이너 일반 경로와 접수·로컬 검증·다수 PR 사전 분류 절차를 적용했다.
- 원 head `a2e7721a49088f33817bf505d008e04b1c012cd4`, 기준 `a4837e45c2dc7b7455d46aaee3d66e6431ef298f`, 병합 트리 `ed84c955c2a1e96698a430920c70cf1ca5844051`이다. 최신 기준 병합 시뮬레이션·공백 검사가 통과했다.

## 검증 근거

- WASM 호출부가 객체 형태, 필수 필드와 u32 범위를 검사한다. 정상 주소는 기존 Native 묶기 연산으로 전달되며, Studio도 해당 필드를 모두 명시한다. 조판 원칙 검토는 위치·순서 계산이나 저장 형식 변경에 비해당한다.
- 원 head에서 locked wasm-pack과 wasm-opt로 최적화 web 패키지를 생성했다.
- 새 패키지로 Node 회귀 4건이 통과했다. Chromium에서도 HWP·HWPX 입력으로 오류 요청 8건의 거절·원본 바이트 보존을 확인했다. 두 입력의 정상 묶기는 HWP와 HWPX에서 총 4개 교차 저장·재열기 조합을 통과했다. 검증용 문서는 API로 생성했다.
- 같은 head의 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/47211740342), [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/47217464664), [CodeQL](https://github.com/edwardkim/rhwp/runs/144634225612)이 모두 성공했다. Native Skia와 Canvas visual diff도 성공했다. 같은 head의 전체 회귀는 GitHub 성공 결과를 사용했다.

## 병합과 후속 처리

- [#9819 병합 후 devel](https://github.com/edwardkim/rhwp/commit/69b614a3fb8c66fc7b72cb2a4ebe0407aa1e085d)에 다시 시뮬레이션했다. 병합 트리 `1bbd6a1a7e1a4923ed828f4686f813248eda11f9`에 충돌이 없었으며 기준 대비 변경 내용이 기존 검토와 같았다.
- 검토한 head에서 edwardkim의 [승인 리뷰](https://github.com/edwardkim/rhwp/pull/9820#pullrequestreview-6182499738)를 게시했다. 일반 병합 커밋은 [`89159268fb`](https://github.com/edwardkim/rhwp/commit/89159268fb8c23f6902aa046dc0fbba059cd1b1f)다.
- [실행 시간 메타데이터 갱신](https://github.com/edwardkim/rhwp/actions/runs/47256966224)이 성공했다. [#9768](https://github.com/edwardkim/rhwp/issues/9768)은 병합을 확인했으며 기록 반영 뒤 완료 처리한다.
