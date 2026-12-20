# PR #10186 공개 정본 및 workflow 계약 검사 검토

작업지시자 승인에 따라 `62bafd0d853ad51cbeea2ec8947f534c305098e7`을 셀프 리뷰하고 2026년 12월 11일 13:16 KST에 devel에 병합했다. PR 상태 33개가 통과했고 6개는 기존 조건에 따라 생략됐다. [PR #10186](https://github.com/edwardkim/rhwp/pull/10186) · [셀프 리뷰](https://github.com/edwardkim/rhwp/pull/10186#pullrequestreview-6292829943) · [병합 커밋](https://github.com/edwardkim/rhwp/commit/01a8d0bd216d1ea0a02f8d8e738051243b55bfb0)

Linux에서 좁은 셀 문서의 WASM 출력에 함초롬바탕을 등록하지 못해 기준 PDF와의 실루엣 일치율이 51.68986%였다. 같은 러너·브라우저·제품 바이너리·PDF로 고정한 devel을 두 번 실행해 같은 수치를 얻었다. Native와 WASM에 같은 공개 웹폰트와 환경 JSON을 공급한 후보는 두 번 모두 100%였고 각 조건에서 출력 PNG 해시가 재현됐다. 정밀 90%와 정본 표시값 하한을 유지했다. [최초 실패](https://github.com/postmelee/rhwp/actions/runs/48608629614) · [동일 러너 대조](https://github.com/postmelee/rhwp/actions/runs/48631405991)

실제 upstream 통합 트리 `c3eddcc479a5`에서 공개 4문서의 Native·WASM 8개가 통과했다. 8개 정밀값이 Mac 및 포크 Linux와 모두 같았고 최저는 그림 자르기 문서의 99.99756%였다. 기존 Render Diff 빌드를 재사용한 추가 측정은 포크 66초, upstream 84초였다. 기존 Canvas/PDF·CanvasKit 검사가 통과했고, Linux에서 Python 계약 356개와 Node 계약 229개가 누락·중복·생략 없이 실행됐다. [upstream Render Diff](https://github.com/edwardkim/rhwp/actions/runs/48638329245) · [upstream CI](https://github.com/edwardkim/rhwp/actions/runs/48638329500)

역할별 전쪽 수치 판정기는 정밀 90%, devel 대비 2%p 초과 하락, 정본 표시값 및 완료 쪽 98%를 검사한다. 환경별 하한에는 검토자 기록과 실제 글꼴 선택 및 쪽별 이미지 근거가 필요하다. 이번 PR에서 실측한 4문서와 전체 보호 목록 24문서·48데이터셋·5,264행은 검증 범위가 다르다. 보호 기준 승격과 시각 판독은 통합 담당자가 맡는다. [하위 이슈 #9915](https://github.com/edwardkim/rhwp/issues/9915)
