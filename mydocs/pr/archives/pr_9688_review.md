# PR #9688 리뷰 — 외부 그림의 슬롯과 내장 BinData 보존

## 최종 판정

**승인.** 작업지시자의 원격 처리 승인을 받고 해당 원 커밋의 GitHub CI·현재 devel 병합 트리를 재확인했다. [승인 리뷰](https://github.com/edwardkim/rhwp/pull/9688#pullrequestreview-6122856021) 후 [일반 병합](https://github.com/edwardkim/rhwp/commit/4a2f39fe2e7ed4109761affb327eae7e04228667)을 완료했다.

## 접수 정보

| 항목 | 확인값 |
| --- | --- |
| 원 PR·기여자 | [#9688](https://github.com/edwardkim/rhwp/pull/9688) · turbobit → devel |
| 관련 이슈 | [#9668](https://github.com/edwardkim/rhwp/issues/9668) |
| 리뷰어 | edwardkim · 2026-12-01T08:31:13+09:00 API 확인 |
| 원 head | `turbobit/rhwp:task/9668-preserve-external-picture-slots` · `0bcecbb0f11a13c0e1f180b6f3b60d8463035fb1` |
| 최신 devel · 개별 병합 tree | `81aebf3984c7ee6a9a87eac0f07e2287b994aa66` · `2f823141f6259e536b86d90c9743e472247012a8` |
| 원 head GitHub CI | [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46501125972/job/142157870541) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46506526248) · Rust 회귀 A–E 성공 |

## 검증 범위와 결과

공개 HWP 변환 표본과 `samples/oracle.gif`에서 (구역 0, 문단 12, 컨트롤 0)에 GIF를 지정했다. 저장·재저장 뒤 해당 주소의 이미지 바이트, 이웃 두 경로, 쪽수와 쪽별 평문이 보존돼야 한다.

Native 기여 회귀 6건에서 같은 이름의 그림, 본문·셀, 저장·발췌·스냅샷과 공개 OLE 표본을 검사했다. JS는 공개 763쪽 문서에서 실행 취소·다시 실행과 양 저장 형식 두 차례 재열기를 검사했다. Native는 사용자 글꼴이 보이지 않는 bwrap 환경에서 실행했다. 실제 로컬 검사에는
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
      "originalPages": 763,
      "picturePage": 1,
      "remainingPaths": 2,
      "gifBytes": 1813,
      "reopenChecks": 4
    }
  },
  "Chrome": {
    "pass": true,
    "result": {
      "originalPages": 763,
      "picturePage": 1,
      "remainingPaths": 2,
      "gifBytes": 1813,
      "reopenChecks": 4
    }
  }
}
```

등록 순번을 보존하는 자원 연결 변경이다. 새 파서 분기가 원래 문서의 출력에 해당하는지 정본 입력 23개의 SHA-256을 대조했다. 실제 HWPX 7개에 비내장·비내부 OLE 슬롯이 없었으며, HWP5 14개와 HWP3 2개는 해당 파서를 호출하지 않는다. 이 경로 분석을 전쪽 Print 재측정으로 보고하지 않는다.

실제 대상이 있는 1쪽의 Chrome Canvas는 GIF 할당 직후, HWP 재열기, HWPX 재열기에서 PNG SHA-256이 모두 같았고 그림이 표시됨을 직접 확인했다. 이 비교는 저장 전후 자원·배치 보존을 검증한다.

검증 입력 SHA-256, 병합 시뮬레이션과 브라우저 캡처를 [공통 검토 증거](../assets/turbobit-20261201/README.md)에 보존했다. 원 커밋의 GitHub 전체 Rust 검사를
확인하고 로컬에서 같은 전체 묶음은 반복하지 않았다.

## Merge 후 contributor PR comment 계획

대상 GIF와 기존 이웃 링크를 양 형식에서 보존하고, 내장 OLE와 스냅샷 회귀를 통과한 결과를 알린다. 실제 승인과 병합 SHA, 로컬·원 head CI 검증, 관련 이슈 상태를 기록한다.

## 병합과 후속 확인

- 병합 대상 head `0bcecbb0f11a13c0e1f180b6f3b60d8463035fb1` · 당시 devel `d8444716793babeb451ee09cd7f6d3eff730252a` · 실제 트리 `9d4cf4da34ac54f18f3526e6f487bb44e0002510`.
- 실행 시간 자료 [자동 갱신](https://github.com/edwardkim/rhwp/actions/runs/46543210009)은 `success`다.
  승인된 제품 CI의 검사는 원 head에서 성공했다. 마지막 병합의 실행 시간 자료가 기준이다.
- [연결 이슈 #9668](https://github.com/edwardkim/rhwp/issues/9668)의 실제 종료 상태와 기여자 감사를 이 기록 반영 이후 처리한다.
