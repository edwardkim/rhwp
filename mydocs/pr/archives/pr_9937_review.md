# PR #9937 검토 — Native Skia 텍스트 재생에서 원본 데이터 재사용

## 최종 판정

**승인.** 원 PR의 변경 범위를 최종 통합 후보에서 확인했다.

## 접수 정보

- 원 PR [#9937](https://github.com/edwardkim/rhwp/pull/9937), seo-rii, `devel`, 원 head `add68b5d89be96d0f361a12fe0f4706f7fd8aa6e`
- 검토 후보 `a30f253552a672f3636ba2175fa358de1ae96658`, 적용 기준 `dba57115b5b7254568ffc24204db9a90e586e28d`, 지정 리뷰어 `jangster77`
- [#8701](https://github.com/edwardkim/rhwp/issues/8701) 참조

## 변경과 검토 범위

Native Skia의 텍스트 재생에서 기존 문자열과 글자 좌표를 빌려 쓴다. 장식·탭 리더의 투영이 필요한 역할에서만 스타일을 복사하며, 겹침과 편집 표식은 기존 역할 경계를 유지한다.

## 검증 입력과 결과

원 PR의 탭 리더와 Native 비트맵 글꼴 문서에서 각각 1쪽을 Screen·Print로 출력했다. 기준과 후보 PNG 4장의 SHA-256이 모두 같았다. 같은 두 문서의 Direct PDF에서 추출한 텍스트도 바이트가 같았다. [일치 해시](../assets/integration_9930_editing_render_20261206/9937-native-text/parity.json)

- [탭 리더 Print](../assets/integration_9930_editing_render_20261206/9937-native-text/tab-leader-independent/print-001.png)
- [비트맵 글꼴 Print](../assets/integration_9930_editing_render_20261206/9937-native-text/render-p35-font-native-bitmap/print-001.png)

[통합 검증·보호문서 집계](../assets/integration_9930_editing_render_20261206/README.md)

## Merge 후 contributor PR comment 계획

같은 입력과 글꼴에서 Screen·Print의 출력과 Direct PDF 텍스트가 유지된 결과를 알리고, 두 원본의 실제 출력 이미지를 병합 SHA로 첨부한다.
