# #10779 인쇄 색상 조회와 #10739의 띠별 압축 품질

[이슈 #10779](https://github.com/edwardkim/rhwp/issues/10779)와 [원 PR #10785](https://github.com/edwardkim/rhwp/pull/10785)의 `4a40e91291`은 같은 RGB가 이어질 때 집합 조회를 생략한다. 원 기준은 `9d2e46f571`이다. 256색과 1024색의 경계, 흑백 예약, 픽셀마다 검사하는 투명도는 그대로 유지해야 한다.

[통합 PR #10787](https://github.com/edwardkim/rhwp/pull/10787)의 `f078eea72b`는 [#10739](https://github.com/edwardkim/rhwp/issues/10739)의 잘린 BMP를 압축할 때 띠별 RGB 바이트를 `palette_len_bytes`에 넘긴다. [직전 조사](task_m100_10737_stage1.md)와 [검증 입력](../../tests/fixtures/issue10739/10739-device-edge.hwpx)에서 앞 세 띠는 1024색 이하이고 마지막 띠만 1024색을 넘는다. [인쇄 회귀](../../tests/cases/issue_10298_cropped_bmp_print_bands.rs)가 각 띠의 양자화 표를 확인한다.

최신 `ff5b9c38c8`에서 두 변경은 `print_codec.rs`의 팔레트 함수에서 충돌한다. 원 PR의 반복자에 RGB 바이트의 세 바이트 묶음을 전달해 기존 호출 경로와 연속 중복 제거를 함께 유지한다. 직전 색상은 호출 안에서만 기억한다. 한 띠의 마지막 색이 다음 띠의 첫 색과 같아도 새 집합에는 첫 색이 들어가야 한다. 투명도 판정은 같은 RGB를 건너뛰기 전에 실행해야 한다.

연속 색, 교차 색, 색 수 경계 및 마지막 픽셀의 투명도와 함께 #10739 합성본의 네 띠를 확인한다. 원 PR의 성능 수치는 집합 조회 시간에만 해당하므로 인쇄 출력과 처리 시간은 별도로 확인한다.

충돌 보정은 `85d31da8994b3223221cee29199718de6c9f2fb9`에 반영했다.
