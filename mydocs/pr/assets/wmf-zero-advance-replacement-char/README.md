# 「2025년 일자리행정통계 결과」 WMF 차트: 라벨 뒤에 `?`가 붙음

## 증상

korea.kr 보도자료(newsId 156793334, 「2025년 일자리행정통계 결과」, 66쪽) 11쪽 차트(`BinData/image13.wmf`)에서 계열 라벨 `소멸일자리`·`신규일자리` 뒤에 rhwp만 물음표 `?`를 그린다.

- 한컴(배포처 PDF): 라벨 뒤에 아무 글자도 없다.
- rhwp(수정 전): `소멸일자리?`, `신규일자리?`.

## 비교 (Hancom PDF | 수정 전 | 수정 후, 11쪽 차트 영역)

![p11-chart](156793334-p11-chart-pdf-before-after.png)

## 원인

이 WMF의 `WMFC` 주석 58개를 이어 붙인 471,168바이트 EMF에는 `EMR_EXTTEXTOUTW`가 18개 있다. WMF의 `META_EXTTEXTOUT` 18개와 문자열 순서를 대조하면 두 라벨 뒤에서만 단독 U+200B가 `?`(0x3F)로 바뀌었다. 두 WMF 레코드의 Dx는 0이다.

| 앞 라벨 | WMF 레코드 위치 | WMF 장치 원점 | EMF 문자열 위치¹ | EMF 장치 경계 |
| --- | --- | --- | --- | --- |
| 신규일자리 | `0xdfadc` | (2694, 1037) | `0x6ec2a` | x=2694, y=942..1063 |
| 소멸일자리 | `0xdfcde` | (1711, 733) | `0x6f91a` | x=1711, y=638..759 |

¹ 오프셋은 모두 `BinData/image13.wmf` 파일의 시작점 기준이다.

## 수정

MS-WMF의 Dx는 인접 글자 원점 사이 거리다. 글자를 겹쳐 그릴 때도 전진이 0일 수 있다. 따라서 Dx만으로 물음표를 지우면 정상 글자가 사라질 수 있다.

화면과 인쇄 모두 기존 `emf_from_wmf_comment_chunks`가 복원한 내장 EMF를 재사용한다. 같은 순번의 원문이 단일 U+200B이고, 폭 없는 장치 경계에 WMF 원점이 일치하며, WMF가 단일 `?`와 유효한 Dx 0을 저장한 경우만 출력 셀에서 제외한다. 비트맵은 이 대조에 필요하지 않아 해독하지 않는다. EMF가 없거나 복원할 수 없는 경우, 여러 글자가 섞인 레코드, 원점을 저장 좌표로 판단할 수 없는 `TA_UPDATECP`는 기존 경로를 유지한다.

## 입력과 정답지

- 입력: `samples/wmf-zero-advance-replacement-char/156793334-jobs-admin-stats-chart.hwpx`
  (SHA-256 `98d6b4346549fb756a199c70038a59d871551c51d4ba642ebaa9360185e8dab2`, 66쪽)
- 정답지: `pdf/wmf-zero-advance-replacement-char/156793334-jobs-admin-stats-chart.pdf`
  - 배포처가 보도자료와 함께 올린 한컴 출력이다(Creator `HANCOM OFFICE HANGUL 2010 8, 5, 8, 1677`, Producer `Haansoft PDF 1.3.0.477`, 66쪽).
  - 작업자가 직접 인쇄한 독립 정답지가 아니다.
- 별도 한컴 2020 인쇄본은 `pdf/wmf-zero-advance-replacement-char/156793334-jobs-admin-stats-chart-2020.pdf`다. `Hwp 2020 11.0.0.9172`와 `Hancom PDF 1.3.0.550`으로 출력한 66쪽 중 11쪽에서 두 라벨을 대조했다.

## 영향 범위

기존 포크의 Dx 조건만 적용한 단계에서 korea.kr 보도자료 117쌍을 SVG로 내보내 비교했을 때 바뀐 쪽은 이 문서 11쪽 하나다. 위 대조 이미지도 그 단계의 결과다.

## 회귀 테스트

`tests/cases/wmf_zero_advance_replacement_char.rs`

`BinData/image13.wmf`를 꺼내 SVG 그림으로 렌더링하고 실제 글자 및 글자별 원점을 읽는다.

- 원본과 WMFC 첫 청크를 무효화한 대조군 사이에 두 물음표만 다르고 나머지 모든 셀과 원점이 같다.
- EMF 원문을 실제 물음표로 바꾸거나 WMF 장치 원점을 옮기면 전진이 0인 물음표도 보존한다.
- 전진이 양수인 물음표, 전진이 0인 느낌표, 문자열 가운데의 전진 0인 물음표도 유지한다. `A?BC` 대조군은 Dx 배열이 지정한 원점에 각 글자가 있는지 함께 검사한다.
