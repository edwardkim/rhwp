# PR #9683 리뷰 — WASM 표 계산 옵션 검증

## 최종 판정

**승인.** 작업지시자의 원격 처리 승인을 받고 해당 원 커밋의 GitHub CI·현재 devel 병합 트리를 재확인했다. [승인 리뷰](https://github.com/edwardkim/rhwp/pull/9683#pullrequestreview-6122849132) 후 [일반 병합](https://github.com/edwardkim/rhwp/commit/f3312a847af24ddb7c5d0acfd9158bf4c6c3d7da)을 완료했다.

## 접수 정보

| 항목 | 확인값 |
| --- | --- |
| 원 PR·기여자 | [#9683](https://github.com/edwardkim/rhwp/pull/9683) · turbobit → devel |
| 관련 이슈 | [#9678](https://github.com/edwardkim/rhwp/issues/9678) |
| 리뷰어 | edwardkim · 2026-12-01T08:31:06+09:00 API 확인 |
| 원 head | `turbobit/rhwp:task/9678-validate-table-formula-address` · `cf490d1b8b9e82992e62f04aea89f8237ab18cec` |
| 최신 devel · 개별 병합 tree | `81aebf3984c7ee6a9a87eac0f07e2287b994aa66` · `5409856d7e1717865bf57906d3759ee0c0c624a9` |
| 원 head GitHub CI | [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46456071650/job/142003322595) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46462868234) · Rust 회귀 A–E 성공 |

## 검증 범위와 결과

합성 1×3 표의 첫 셀에 keep, 이웃 셀에 7·5를 기록했다. 누락·음수·소수·문자열·범위 초과와 잘못된 JSON을 거절하며 기본값은 읽기 전용이어야 한다. 유효한 쓰기만 첫 셀을 12로 바꿔야 한다.

Native 기여 회귀 1건. JS에서는 잘못된 요청 17개를 검사하고, HWP·HWPX의 두 차례 저장과 교차 저장 4조합에서 값 12·7·5를 대조했다. Native는 사용자 글꼴이 보이지 않는 bwrap 환경에서 실행했다. 실제 로컬 검사에는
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
      "invalid": 17,
      "readOnly": 12,
      "afterSave": [
        "12",
        "7",
        "5"
      ],
      "roundTrips": 4
    }
  },
  "Chrome": {
    "pass": true,
    "result": {
      "invalid": 17,
      "readOnly": 12,
      "afterSave": [
        "12",
        "7",
        "5"
      ],
      "roundTrips": 4
    }
  }
}
```

조판 규칙 변경 비해당. 정상 쓰기는 기존 표 계산과 셀 텍스트 교체를 그대로 호출한다. 원 커밋에서 Native Skia와 Render Diff도 통과했다.

검증 입력 SHA-256, 병합 시뮬레이션과 브라우저 캡처를 [공통 검토 증거](../assets/turbobit-20261201/README.md)에 보존했다. 원 커밋의 GitHub 전체 Rust 검사를
확인하고 로컬에서 같은 전체 묶음은 반복하지 않았다.

## Merge 후 contributor PR comment 계획

주소가 없는 요청에서 원본 값이 보존되고 유효한 주소에서만 결과가 저장됨을 알린다. 실제 승인과 병합 SHA, 로컬·원 head CI 검증, 관련 이슈 상태를 기록한다.

## 병합과 후속 확인

- 병합 대상 head `cf490d1b8b9e82992e62f04aea89f8237ab18cec` · 당시 devel `18fa20dcd4af6582979952244dc2033f9fcfea50` · 실제 트리 `10e9b04ec64ec45e3288dc91694cc594cfecad99`.
- 실행 시간 자료 [자동 갱신](https://github.com/edwardkim/rhwp/actions/runs/46543119456)은 `cancelled`다.
  승인된 제품 CI의 검사는 원 head에서 성공했다. 마지막 병합의 실행 시간 자료가 기준이다.
- [연결 이슈 #9678](https://github.com/edwardkim/rhwp/issues/9678)의 실제 종료 상태와 기여자 감사를 이 기록 반영 이후 처리한다.
