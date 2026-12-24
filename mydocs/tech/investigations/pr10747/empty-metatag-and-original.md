# #10747 빈 metaTag와 두 번째 원본 검증

원 PR `e9927b82c5d93ee6c2c394cc59ff5afec6ab5c8e`의 HWPX parser는 시작·끝 태그 사이의 metaTag 값을 읽는다. OWPML Core XML schema의 `MetaTagType`은 내용이 비어 있을 수 있고, `fieldBegin` 아래에는 이 요소가 생략될 수도 있다. 원 PR에 self-closing `<hp:metaTag/>` 입력을 추가해 편집·재저장하면 태그가 사라졌다. 검사 실패의 실제 값은 `[]`, 기대값은 `[""]`였다. parser가 빈 요소 이벤트에서도 빈 값을 보존하도록 보정했다. 기존 serializer가 빈 문자열을 명시적 시작·끝 태그로 출력한다.

원 PR이 검증에 사용한 두 번째 원본 `156617668.hwpx`를 행정안전부 공개 보도자료에서 확보했다. 다운로드 SHA-256 `a2f734ce3b1d5f727d879e11eccb971f098c04a1b3963443e4db880d69d229e7`은 원 문서 이슈의 기록과 같다. 원본 파일과 기존 편집·두 차례 저장 테스트를 함께 추가했다. [행정안전부 보도자료 및 공공누리 1유형 출처](https://www.mois.go.kr/frt/bbs/type010/commonSelectBoardArticle.do?bbsId=BBSMSTR_000000000008&nttId=107427) · [원본 다운로드](https://www.mois.go.kr/cmm/fms/FileDown.do?atchFileId=FILE_00125352MrdUA2n&fileSn=0) · [원 문서 이슈](https://github.com/planet6897/rhwp-issue-docs/issues/1282).
