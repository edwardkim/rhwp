# #9705 EMF의 원본 비트맵 없는 PATCOPY

- 기준 SHA `25036b860d62d9ab1fa9a55805fe1931296e90f5`. 이슈 첨부 `fake_table.emf`, `emf_patblt.hwp`의 실제 원본을 사용한다.
- MCP 한컴 2024 Print(13.0.0.4225, Hancom PDF 1.3.0.550) 1쪽 대조에서 Native 37.77%. 머리 행 배경, 첫 열 배경, 외곽선이 모두 빠졌다. 현재 그림 내부 텍스트는 원래 타당한 위치에 있으므로 재현되지 않은 별도 TA_TOP 주장과 구별한다.
- 원본 EMF의 오프셋 168, 304, 440, 540, 640, 740에는 각각 100바이트 길이의 EMR_BITBLT가 있으며 ROP는 모두 0x00F00021이고 BMI/비트 버퍼 크기는 0이다. MS-EMF 2.3.1.2는 이처럼 원본 비트맵을 사용하지 않는 래스터 연산의 버퍼 생략을 허용한다. [사양](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-emf/347d1c44-1847-47ec-8762-7059e9e9b185)
- 이전 EMF 파서/재생 경로는 EMR_STRETCHDIBITS만 처리했다. #9318의 기존 메타파일 글꼴 위치 보정은 유지한다. 비트맵 없는 PATCOPY·BLACKNESS·WHITENESS의 사각형을 기존 브러시·클립·변환 경로로 처리하며 실제 원본 비트맵이나 원본/목적 픽셀에 의존하는 다른 ROP는 이 개선의 적용 대상이 아니다.
