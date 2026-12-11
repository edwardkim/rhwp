# PR #10211 검토

**머지 보류.** 용지 영역과 내보내기 크기가 공통 복구값을 쓰게 됐다. 기본 조판의 그림 어울림과 표지 쪽 계산에도 같은 치수 계약이 필요하다.

- 원 PR [#10211](https://github.com/edwardkim/rhwp/pull/10211), turbobit의 제출 커밋 `5ba36fcd9f290baca39ee37463ff6ec82c13d4cc`, 기준 `devel` `eb2ed2bebfd9ef452926fc0890216578934346ff`, 병합 대조 `693d330bd5f542b4da62339dfa1d6bc9c5cfe832`.
- 리뷰어 `edwardkim`을 지정했고 `2026-12-11T22:40:28+09:00`에 같은 원 커밋에서 확인했다. 원 제출 커밋의 [필수 CI](https://github.com/edwardkim/rhwp/actions/runs/48760645776)와 [정책 감사](https://github.com/edwardkim/rhwp/actions/runs/48767838523)가 통과했다. 최신 기준과 병합 시뮬레이션은 충돌 0건이다.
- [#10093](https://github.com/edwardkim/rhwp/issues/10093)의 표 행 수와 글자 크기는 [#10167](https://github.com/edwardkim/rhwp/pull/10167)·[#10168](https://github.com/edwardkim/rhwp/pull/10168)로 반영됐다. 이번 원 PR은 용지 크기의 부호 변환을 다룬다. 부호 범위 안에서도 큰 용지가 쓰이는 경우의 성능은 [#10177](https://github.com/edwardkim/rhwp/issues/10177)에 남는다.

## 코드 흐름과 보완 조건

1. `PageDef::layout_paper_size`가 복구 치수를 정한다. `PageAreas::from_page_def_for_page`와 `PageLayoutInfo::from_page_def_for_page_with_storage`가 이를 소비한다. `wrap_match::classify`도 `layout_stored_size`에서 구한 폭으로 판정한다. 저장된 용지 치수와 직렬화 경로는 유지된다.
2. 동일한 기본 조판에서 `maybe_register_square_picture_wrap_anchor`가 호출하는 `square_picture_wrap_anchor_for_para`는 `page_def.width`의 원래 값으로 본문 폭을 구한다. 같은 어울림 영역에서 크기 복구가 적용되면, 문단 분류와 후속 앵커 등록이 서로 다른 폭을 소비한다. 기본 조판 경로의 두 소비처에 같은 복구 결과를 적용해야 한다.
3. `DocumentCore`의 조판 후처리는 `should_insert_hwp3_title_filler_page`를 호출한다. 이 판단의 진입 조건에는 HWP3 프로필과 별개로 문서 속성 비율에 따른 허용 경로가 있다. 이 함수는 표지 그림 기준을 저장 치수에서 직접 계산한다. 복구 치수의 소비와 중간 연산의 범위 확인이 필요하다.
4. 앞의 두 기본 경로를 포함해 용지 크기를 읽는 실제 조판·내보내기 소비처를 확인한다. 정상 세로·가로 문서, 기존 미설정 용지 복구, 공개 대조 표본의 쪽·내용·괘선을 확인하고 HWP·HWPX의 원래 저장값을 보존한다. 유효한 쪽은 독립 한컴 인쇄본과 같은 조건에서 Native·fresh WASM을 대조한다.

## 검토 근거

원 PR은 복구 결과를 A4로 선택한 근거와 정상 원본의 한컴 인쇄 비교를 제시했다. 첨부한 결과는 기여자 측 증적이다. 이번 보류 판단은 최신 병합 트리의 위 소비 경로에서 복구 치수가 일치하지 않는 사실에 근거한다. `#10093`은 세부 수정의 완료 범위를 계속 추적한다.
