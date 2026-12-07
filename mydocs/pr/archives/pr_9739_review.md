# PR #9739 자체 검토

- 대상은 [PR #9739](https://github.com/edwardkim/rhwp/pull/9739), 관련 이슈는 [#9738](https://github.com/edwardkim/rhwp/issues/9738)이다.
- 코드 후보는 `9865db3db61377a44a7685cb676269fa142919b7`이며 [CI](https://github.com/edwardkim/rhwp/actions/runs/46715977710)와 [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46716083887)가 성공했다. 코드 head의 전체 검사 집계는 성공 12개와 건너뜀 22개였다.

## 검토 결과

가상융합산업 시행령에서 실제 한컴 2020 PDF가 사용하는 글꼴을 문서의 기존 공급 순서 뒤에 추가했다. Native는 한컴바탕을, WASM은 한컴바탕과 한양중고딕을 추가한다. 기존 수용·대체 해시·제외 목록과 전체 보호 하한을 유지한다. 변경된 두 backend 참조와 새 공급 세트 두 개를 제거하면 이전 매니페스트의 모든 문서와 설정이 동일하다. 조판, 렌더러, 글꼴 우선순위 구현에는 변경이 없다.

| 검사 | 결과 |
| --- | --- |
| Native 실측 | 74/74쪽, 15쪽 개선·59쪽 유지, 최저 97.20%, 하한 미달 0쪽 |
| fresh WASM Canvas2D 실측 | 74/74쪽, 17쪽 개선·57쪽 유지, 최저 99.91%, 하한 미달 0쪽 |
| Native 반례 | 한양중고딕도 추가하면 13쪽이 97.20%에서 97.17%로 내려가 기존 하한에 미달 |
| 프로그램·원장 | 공식 해시 검사 6개 통과. 문서별 CLI로 Native 7개·WASM 11개의 실제 파일을 확인하고 원본·PDF·전후 4개 TSV의 SHA-256을 대조 |

표지 전화번호의 인쇄 글꼴은 `H2gtrM`이다. 16·40·57쪽 표의 하이픈과 10·33·51·67쪽 원문자는 `Haansoft Batang`으로 인쇄됐다. 16쪽의 하이픈을 확대 대조하고, 두 글꼴을 하나씩 공급해 효과를 분리했다. Native와 WASM 각각에서 별도 엔진 실행의 74개 PNG와 전쪽 TSV가 바이트 단위로 같았다. [재현 조건과 원본 TSV](../../verification/protected-font-supply/records/decree-print-fonts-validation.json)

제출 후보와 당시 리뷰어가 지정되지 않은 [PR #9737](https://github.com/edwardkim/rhwp/pull/9737)의 코드 head `4965c617cf8787a9a0a026cb3b0709c34d2a44c3`를 양방향으로 병합 시뮬레이션해 충돌이 없었다. 병합 직전 최종 문서 head의 필수 검사와 머지 가능 상태를 다시 확인한다.
