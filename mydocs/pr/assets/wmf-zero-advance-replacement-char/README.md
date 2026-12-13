# 「2025년 일자리행정통계 결과」 WMF 차트: 라벨 뒤에 `?`가 붙음

## 증상

korea.kr 보도자료(newsId 156793334, 「2025년 일자리행정통계 결과」, 66쪽) 11쪽 차트(`BinData/image13.wmf`)에서 계열 라벨 `소멸일자리`·`신규일자리` 뒤에 rhwp만 물음표 `?`를 그린다.

- 한컴(배포처 PDF): 라벨 뒤에 아무 글자도 없다.
- rhwp(수정 전): `소멸일자리?`, `신규일자리?`.

## 비교 (Hancom PDF | 수정 전 | 수정 후, 11쪽 차트 영역)

![p11-chart](156793334-p11-chart-pdf-before-after.png)

## 원인

이 WMF는 Excel 차트를 EMF로 만든 뒤 GDI가 WMF로 내린 것이다. 원본 EMF 문자열에는 라벨 뒤에 U+200B(ZERO WIDTH SPACE)가 있다. WMF `META_EXTTEXTOUT`은 8비트 문자열이므로 GDI는 선택 글꼴의 문자 집합(ANSI)에 없는 U+200B를 `?`(0x3F)로 바꾼다. Dx 배열에는 원래 글자의 전진 0이 그대로 남는다(레코드 @0xdfadc, @0xdfcde).

한/글은 이 자리에 아무것도 그리지 않는다. rhwp의 `wmf/converter/svg/text_advances.rs::explicit_advances()`는 Dx로 셀 위치를 만들면서 `?`를 보통 글자로 그렸다.

## 수정

`explicit_advances()`에서 Dx 전진이 0인 `?` 셀은 출력 셀에서 뺀다. 전진(0)은 그대로 누적하므로 뒤 글자 위치는 변하지 않는다.

진짜 물음표는 GDI가 양수 전진을 주므로 그대로 그린다. 따라서 전진 0인 `?`만 대체 문자로 판정한다.

## 입력과 정답지

- 입력: `samples/wmf-zero-advance-replacement-char/156793334-jobs-admin-stats-chart.hwpx`
  (SHA-256 `98d6b4346549fb756a199c70038a59d871551c51d4ba642ebaa9360185e8dab2`, 66쪽)
- 정답지: `pdf/wmf-zero-advance-replacement-char/156793334-jobs-admin-stats-chart.pdf`
  - 배포처가 보도자료와 함께 올린 한컴 출력이다(Creator `HANCOM OFFICE HANGUL 2010 8, 5, 8, 1677`, Producer `Haansoft PDF 1.3.0.477`, 66쪽).
  - 작업자가 직접 인쇄한 독립 정답지가 아니다.
- 회귀 테스트는 같은 레코드 구조를 가진 합성 WMF로 고정한다.

## 영향 범위

korea.kr 보도자료 117쌍(hwp/hwpx + 배포처 PDF)을 수정 전과 후로 각각 SVG로 내보내 비교했다. 달라진 쪽은 이 문서 11쪽 하나다.

## 회귀 테스트

`tests/cases/wmf_zero_advance_replacement_char.rs`

합성 WMF(`AB`, 전진 0인 `?`, 전진 50인 `?`, 가운데 전진 0인 `A?B`)를 SVG로 바꾼다.

- 텍스트 노드 중 `?`를 담은 것은 진짜 물음표 하나뿐이다.
- 음성 대조: 전진이 양수인 `?`는 그대로 그린다.
- `A?B`는 `?`만 빠지고 `AB`로 남는다.
