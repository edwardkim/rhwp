# #10629 한양 PUA와 첫가끝 검색 입력

[검색·치환 결과](../../../mydocs/report/task_m100_10629_report.md) · [파일별 SHA-256, 본문 코드와 기대 범위](manifest.tsv)

rhwp의 [새 문서 서식](../../../saved/blank2010.hwp)으로 빈 문서를 만들고, 첫 문단에 한 줄을 넣어 저장했다. 세 종류의 구분자 포함 문서는 `2e6d839302`, 구분자 없는 두 문서는 `2edbfad2c8`의 웹 WASM으로 만들었다. 합성 문서는 검색과 치환 후의 원문 범위, 문자 코드, 서식을 확인하는 용도다.

| 입력 | 확인할 동작 |
| --- | --- |
| [혼용 HWP](mixed.hwp) · [혼용 HWPX](mixed.hwpx) | 앞 낱말은 PUA형 두 문자, 뒤 낱말은 첫가끝형 네 문자로 선택된다. |
| [PUA HWP](pua-twice.hwp) · [PUA HWPX](pua-twice.hwpx) | 첫가끝으로 검색해도 두 곳을 찾는다. |
| [첫가끝 HWP](jamo-twice.hwp) · [첫가끝 HWPX](jamo-twice.hwpx) | PUA로 검색해도 두 곳을 찾는다. |
| [연속 혼용](adjacent.hwp) · [연속 PUA](adjacent-pua.hwp) | 첫 낱말을 선택하고 다시 찾으면 바로 뒤 낱말로 이동한다. |

1. Studio에서 파일을 열고 Ctrl+F2를 누른다. [PUA 검색어](query-pua.txt)와 [첫가끝 검색어](query-jamo.txt)를 각각 복사해 찾는다. 검색어 파일에는 줄바꿈이 없다.
2. ‘다음’과 ‘이전’으로 두 낱말을 오간다. 대화상자를 닫고 Ctrl+L로 다시 찾는다. manifest.tsv에서 `5/4`는 0부터 센 원문 문자 위치 5에서 시작해 네 문자를 선택한다는 뜻이다.
3. 한 곳을 ‘바꿈’으로 바꾸면 반대쪽 표기는 그대로 남아야 한다. 실행 취소 후 모두 바꾸기를 실행하면 두 곳이 바뀐다. HWP와 HWPX로 저장하고 다시 열어 확인한다.
