# PR #9686 리뷰 — 그림이 있는 문단에서 특정 링크 해제

## 최종 판정

**승인.** 작업지시자의 원격 처리 승인을 받고 해당 원 커밋의 GitHub CI·현재 devel 병합 트리를 재확인했다. [승인 리뷰](https://github.com/edwardkim/rhwp/pull/9686#pullrequestreview-6122852470) 후 [일반 병합](https://github.com/edwardkim/rhwp/commit/d8444716793babeb451ee09cd7f6d3eff730252a)을 완료했다.

## 접수 정보

| 항목 | 확인값 |
| --- | --- |
| 원 PR·기여자 | [#9686](https://github.com/edwardkim/rhwp/pull/9686) · turbobit → devel |
| 관련 이슈 | [#9658](https://github.com/edwardkim/rhwp/issues/9658) |
| 리뷰어 | edwardkim · 2026-12-01T08:31:09+09:00 API 확인 |
| 원 head | `turbobit/rhwp:task/9658-preserve-picture-hyperlink-removal` · `e8be3b0a40c768d3db132dc4516444f1da6763fa` |
| 최신 devel · 개별 병합 tree | `81aebf3984c7ee6a9a87eac0f07e2287b994aa66` · `c6954ee9a712e2d48adc3fe14bb0f58a9b0e8f79` |
| 원 head GitHub CI | [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46488872388/job/142116187574) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46494708845) · Rust 회귀 A–E 성공 |

## 검증 범위와 결과

합성 문서 본문과 표 셀에서 그림의 앵커 앞·사이·뒤에 있는 두 링크를 사용했다. 선택한 링크만 해제하고 글자, 이웃 링크 범위와 주소, 그림 원본을 유지해야 한다. 필드 안 그림은 무변경 거절이 기대값이다.

Native 기여 회귀 5건에 본문·셀, HWP·HWPX와 필드 안 그림 제어가 포함된다. JS는 본문의 12개 편집 조합과 24개 저장·재열기 결과에서 생존 링크·본문·그림 바이트를 검사했다. Native는 사용자 글꼴이 보이지 않는 bwrap 환경에서 실행했다. 실제 로컬 검사에는
네 원 head를 최신 devel에 넣은 `61802be083e36fb163d68fb8886769854ee425e1`를 사용했다. PR별 개별 병합에서
변경 파일과 충돌을 대조하고 `git diff --check`를 통과했다. 같은 파일의 HML 초기화와
BinData 보존 변경은 서로 다른 함수·분기다. 선행 `devel` `ab6ed8784793`의 기존 오류를
최적화 WASM의 보존 SHA-256으로 다시 확인했다.

최적화 WASM에서는 새로운 JS/WASM 묶음을 Node.js 24와 Headless Chrome 155에 넣어 공개 API를 호출했다.

```json
{
  "Node": {
    "pass": true,
    "result": {
      "originalEdits": 12,
      "reopened": 24
    }
  },
  "Chrome": {
    "pass": true,
    "result": {
      "originalEdits": 12,
      "reopened": 24
    }
  }
}
```

조판 규칙 변경 비해당. 링크의 시작·끝이 독립 슬롯일 때만 제거하고 나머지 컨트롤의 문자 위치를 확인한다. 그림이 필드 안에 있거나 마커와 자리 충돌이 있는 편집은 계속 거절한다.

Chrome의 같은 페이지에서 링크 해제 전후 실제 Canvas를 대조했다. 그림의 색상 픽셀 1,600개와 위치가 모두 같았으며 페이지 전체의 픽셀 차이는 0이었다. 판정 근거는 저장 후 링크 범위·주소와 그림 보존이다.

검증 입력 SHA-256, 병합 시뮬레이션과 브라우저 캡처를 [공통 검토 증거](../assets/turbobit-20261201/README.md)에 보존했다. 원 커밋의 GitHub 전체 Rust 검사를
확인하고 로컬에서 같은 전체 묶음은 반복하지 않았다.

## Merge 후 contributor PR comment 계획

선택한 링크만 해제하고 본문·표 셀의 이웃 링크와 그림을 보존한 검증 결과를 알린다. 실제 승인과 병합 SHA, 로컬·원 head CI 검증, 관련 이슈 상태를 기록한다.

## 병합과 후속 확인

- 병합 대상 head `e8be3b0a40c768d3db132dc4516444f1da6763fa` · 당시 devel `f3312a847af24ddb7c5d0acfd9158bf4c6c3d7da` · 실제 트리 `3d195c395ca7ec7f6a6cbede9d927d1f973ceda4`.
- 실행 시간 자료 [자동 갱신](https://github.com/edwardkim/rhwp/actions/runs/46543167914)은 `cancelled`다.
  승인된 제품 CI의 검사는 원 head에서 성공했다. 마지막 병합의 실행 시간 자료가 기준이다.
- [연결 이슈 #9658](https://github.com/edwardkim/rhwp/issues/9658)의 실제 종료 상태와 기여자 감사를 이 기록 반영 이후 처리한다.
