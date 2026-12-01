# PR #9679 리뷰 — 빈 문서 초기화와 HML 열기 정보

## 최종 판정

**승인.** 작업지시자의 원격 처리 승인을 받고 해당 원 커밋의 GitHub CI·현재 devel 병합 트리를 재확인했다. [승인 리뷰](https://github.com/edwardkim/rhwp/pull/9679#pullrequestreview-6122842580) 후 [일반 병합](https://github.com/edwardkim/rhwp/commit/18fa20dcd4af6582979952244dc2033f9fcfea50)을 완료했다.

## 접수 정보

| 항목 | 확인값 |
| --- | --- |
| 원 PR·기여자 | [#9679](https://github.com/edwardkim/rhwp/pull/9679) · turbobit → devel |
| 관련 이슈 | [#9664](https://github.com/edwardkim/rhwp/issues/9664) |
| 리뷰어 | edwardkim · 2026-12-01T08:31:02+09:00 API 확인 |
| 원 head | `turbobit/rhwp:task/9664-clear-hml-metadata` · `38cf80ac8796dc0c5e885e37436f70e515d02680` |
| 최신 devel · 개별 병합 tree | `81aebf3984c7ee6a9a87eac0f07e2287b994aa66` · `57b90fce820664bbb765219dcaf156b9175c11ea` |
| 원 head GitHub CI | [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46421087538/job/141872313547) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46425861336) · Rust 회귀 A–E 성공 |

## 검증 범위와 결과

공개 HML의 원본 형식과 메타데이터를 확인하고 같은 인스턴스에서 빈 HWP를 생성했다. 열기 정보는 null이고 한글을 다시 입력할 수 있어야 한다.

Native 기여 회귀 1건과 공개 `samples/hml/formatting_table.hml`을 읽는 JS 경로를 확인했다. Native는 사용자 글꼴이 보이지 않는 bwrap 환경에서 실행했다. 실제 로컬 검사에는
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
      "original": "hml",
      "blank": "hwp",
      "metadata": null,
      "text": "새 문서"
    }
  },
  "Chrome": {
    "pass": true,
    "result": {
      "original": "hml",
      "blank": "hwp",
      "metadata": null,
      "text": "새 문서"
    }
  }
}
```

조판·렌더링 비해당. `create_blank_document_native`에서 새 HWP 초기화와 함께 이전 HML 메타데이터만 제거한다.

검증 입력 SHA-256, 병합 시뮬레이션과 브라우저 캡처를 [공통 검토 증거](../assets/turbobit-20261201/README.md)에 보존했다. 원 커밋의 GitHub 전체 Rust 검사를
확인하고 로컬에서 같은 전체 묶음은 반복하지 않았다.

## Merge 후 contributor PR comment 계획

이전 HML 열기 정보를 남기지 않고 빈 문서를 편집할 수 있음을 확인한 결과를 알린다. 실제 승인과 병합 SHA, 로컬·원 head CI 검증, 관련 이슈 상태를 기록한다.

## 병합과 후속 확인

- 병합 대상 head `38cf80ac8796dc0c5e885e37436f70e515d02680` · 당시 devel `81aebf3984c7ee6a9a87eac0f07e2287b994aa66` · 실제 트리 `57b90fce820664bbb765219dcaf156b9175c11ea`.
- 실행 시간 자료 [자동 갱신](https://github.com/edwardkim/rhwp/actions/runs/46543024702)은 `success`다.
  승인된 제품 CI의 검사는 원 head에서 성공했다. 마지막 병합의 실행 시간 자료가 기준이다.
- [연결 이슈 #9664](https://github.com/edwardkim/rhwp/issues/9664)의 실제 종료 상태와 기여자 감사를 이 기록 반영 이후 처리한다.
