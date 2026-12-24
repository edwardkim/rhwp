# #10759 CanvasKit 바탕 합성 굵기

Issue: #10759

[재현 절차](https://github.com/edwardkim/rhwp/issues/10759)의 '경제수도 서울 육성' 두 줄을 30pt 일반·굵게로 구성했다. Mac Chrome의 Studio에서 로컬 글꼴 감지 후 실제 Batang 선택을 확인했다. 두 렌더러 모두 요청한 백엔드로 열렸다. 로컬 감지 전 CanvasKit은 바탕 대신 심볼 대체를 썼으므로 그 결과는 제외했다.

#7151의 `1c2bec6ec3`와 통합 #7241은 한글의 합성 굵기를 0.02em 획으로 명시한다. Native의 `draw_synthetic_bold_paths`는 물리 glyph를 채우고 외곽선을 그린다. CanvasKit의 일반 글자 경로는 `setEmbolden`을 호출한다. 화면에서 같은 범위의 명도 합으로 잰 잉크 면적은 CanvasKit 1416.5 → 2576.9, Canvas2D 2113.9 → 2395.4였다. 이는 관찰용 수치이며 보호문서 점수와는 별개다. 이 환경에서 제보한 이중선 자체는 확인하지 못했다.

합성 굵기가 필요한 실제 face만 대상이다. 일반 글자, 굵은 물리 face, 다른 문자 효과, 글자별 좌표, 재사용 순서와 브라우저 출력에 대해 확인한다.
