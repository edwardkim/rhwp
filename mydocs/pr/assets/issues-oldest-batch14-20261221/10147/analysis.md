# #10147 인접 혼합 철자와 근호 명령 검증

## 선행 해결과 남은 문제

원래 다섯 수식은 #10257의 `d1d80e919f`, `414ec438d4`, `3efb41355c`에서 해결했다. 이슈 댓글에서 메인터너가 `bOld/bolD`, `aTop/atoP`, `hAt/haT`, `Sqrt`의 후속 확인을 남겼다. 현재 devel `2e6d839302f6eb1502a0c7c8dacbc25c6276256e`의 새 Native·fresh WASM에서 새 합성 입력을 각각 95.35%, 95.30%로 측정했다.

## 독립 근거

- [인접 철자 입력](../../../../../samples/issue10147/peer-command-case.hwpx), [한컴 2020 Print](../../../../../pdf/issue10147/peer-command-case-2020.pdf), [한컴 2024 Print](../../../../../pdf/issue10147/peer-command-case-2024.pdf)에서 소문자·대문자의 정상 명령을 해당 수식으로 그리며 내부 혼합 철자는 문자로 남긴다. `Sqrt`는 정상 근호다.
- `887c0391398`의 선행 독립 출력은 `SqRt x`와 `RoOt {a+b}`가 문자라는 것을 확인했다. [근호 대조군](../../../../../samples/issue10147/root-command-case.hwpx)과 [한컴 2020 Print](../../../../../pdf/issue10147/root-command-case-2020.pdf)에서 `sqrt/SQRT/Sqrt`, `root/ROOT/Root`는 근호, `SqRt/RoOt`는 글자임을 다시 확인했다. 해당 선행 계약을 보존한다.
- 세 인쇄본은 데스크톱 한컴 2020 11.0.0.9172 또는 2024 13.0.0.4225의 Hancom PDF 1-up 출력이다. 합성 HWPX에는 #10148에 공개된 생성 방식으로 식과 태그를 배치했다.

## 수정

`document_script.rs`의 현대 문서 토큰 정규화에서 `bold`, `atop`, `hat`, `sqrt`, `root`를 내부 혼합 철자 판정에 추가한다. 첫 글자만 대문자인 근호는 명령으로 유지한다. 옛 OLE·정규화 스크립트 및 공개 LaTeX tokenizer는 기존 조건을 유지한다. 정상 명령과 혼합 리터럴을 직접 비교하는 토큰 회귀를 추가했다. 최종 Native·WASM 전쪽 측정은 코드 빌드 후 기록한다.
