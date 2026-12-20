# #10272 5단계 · 텍스트 hit-test와 선택 사각형

일반 텍스트와 표 셀의 hit-test는 같은 탐색 결과에서 논리 위치와 캐럿을 직접
전달한다. 표 안의 중첩 경로와 마지막 문단 번호를 보존한다. 본문과 표의 선택
사각형도 타입으로 전달하고 기존 JSON의 소수 첫째 자리 반올림을 맞춘다.
특수 개체의 hit-test 및 별도 캐럿 API에는 기존 변환을 유지한다.

## 검증

합성 본문과 중첩 표를 각각 기존 공개 JSON과 대조했다. 같은 테스트를 선행판에도
실행해 비교의 출발점을 확인했다. 반대 방향의 선택과 서로 다른 문단, 입력 범위를
벗어난 좌표의 거절도 검사한다. 시간이나 JSON 크기로 합격 여부를 판단하지 않는다.

| 검사 | 통과 |
| --- | ---: |
| issue_10272_native_geometry | 2 |
| issue_10259_borrowed_queries | 3 |
| issue_536_native_interaction | 7 |
| issue_536_native_accessibility | 14 |
| issue_536_native_commands | 24 |
| issue_536_native_runtime | 18 |
| issue_536_native_save | 12 |

1단계의 분리 빌드로 실행했다. 저장 검사에서 처음에 직접 연결한 테스트 실행 파일에
`cfb`와 `zip`이 빠져 컴파일에 실패했다. 같은 코드에 두 의존성을 연결해 12개 모두
통과했다. 제출 SHA의 검증은 Cargo의 기존 테스트 목록을 사용한다.
