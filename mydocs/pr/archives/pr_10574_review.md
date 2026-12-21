# PR #10574 검토 — 오래된 이슈 제11차 및 외부 기여 5건

## 최종 판정

**승인 — 제11차 이슈 10건, 제10차 잔여 결함 2건 및 원 PR 5건의 로컬 검증과 코드 CI 완료.** 후행 문서 head의 필수 CI와 병합 상태는 별도로 확인한다.

[통합 PR #10574](https://github.com/edwardkim/rhwp/pull/10574), 검토 담당 `jangster77`, 고정 devel `a9d15578607feb54139c52fb5f0808f01454e95c`, 최종 제품 코드 검증 `ce811c15235902ffc925cb616dd123208f5b0875`, 제출 code head `e8334bbe3a1aedde8742632d6da8f7584632c1a8`. 제품 코드 검증 이후 추가한 커밋은 검토 증적과 문서다. 원 PR 5건의 head와 최신 devel의 동일성을 push 직전에 재확인했다.

## 개선 항목과 원 PR 판정

제11차 #9630·#9656·#9660·#9661·#9704·#9705·#9707·#9749·#9767·#9803. 이미 해결된 #9684·#9706은 최신 기준 재현 검사 후 증거와 함께 종료했다. 제10차의 #9431·#9566 잔여 출력 차이를 추가 보정했고, 원 PR의 #10555도 해결했다. #8701은 GTK 일부 기능만 개선했으므로 참조한다. [개별 이슈 분석 및 증적](../assets/issues-oldest-batch11-20261220/README.md).

| 원 PR | 최종 판정 및 내용 |
| --- | --- |
| [#10564](pr_10564_review.md) | 승인. 3쪽→2쪽, Native·WASM 최저 98.47%, 원 PR 대비 하락 0. |
| [#10568](pr_10568_review.md) | 메인터너 보정 후 수용 가능. 자동 간격과 체크 상태·누락 TTF 경계의 공존을 위해 두 충돌을 조정했다. 대형 표 직접·공통 1,977쪽씩 최저 98.43%/98.44%, 같은 Mac의 원 head 재측정 대비 하락 0. |
| [#10570](pr_10570_review.md) | 메인터너 보정 후 수용 가능. 저장 줄 전진값의 `i64` 계산으로 보정했다. 3쪽→2쪽, 양쪽 최저 99.98%. |
| [#10571](pr_10571_review.md) | 승인. 예술인권리보장법 30쪽 최저 Native 27.87%→99.89%, WASM 28.35%→99.90%, 원 PR 대비 하락 0. |
| [#10572](pr_10572_review.md) | 승인. Ubuntu GTK 22개 검사 및 실제 지연 붙여넣기, HWP/HWPX 반복 저장과 문서 전환을 통과했다. |

## 로컬 검증

- Mac 최소 글꼴 전체 회귀 15,696건 통과, 실패 0건, 43건 skip. Native Skia 4,037개 라이브러리 검사와 지정 통합 모듈 21개 220건 통과. fmt, Native·WASM·workspace Clippy, workspace build 및 test manifest 확인 모두 통과했다. [실행 증거](../assets/issues-oldest-batch11-20261220/pr10572-rust-wasm-studio-validation.json).
- Native·fresh WASM 직접 주장 16조건 각 60쪽 최저 98.47%, 98% 미만 0쪽이다. 이전 검증 30쪽씩 PNG 동일. #9431 1쪽 양쪽 100.00%, #9566 2쪽 양쪽 100.00%. #7536 실제 병합·분할, #9749 그림 편집, #9767 셀 균등화 및 #9803 평면 표 행 조작·저장 호환성 검증을 완료했다. [Native 동일성](../assets/issues-oldest-batch11-20261220/pr10572-prior-native-claim-revalidation.json) · [WASM 동일성](../assets/issues-oldest-batch11-20261220/pr10572-prior-wasm-claim-revalidation.json).
- #10568은 원 head의 동일 글꼴·PDF·DPI 조건 재측정 Native 1,196쪽 및 WASM 1,579쪽에서 하락 0쪽이었다. 최신 직접 1,590쪽씩은 이전 통합 후보의 PNG 및 TSV와 동일하며 공통 보호 387쪽씩도 원 PR 대비 하락 0쪽이다. 관세율표 918쪽은 Native 99.03%, WASM 99.01% 이상이다. [Native 원 PR 재대조](../assets/issues-oldest-batch11-20261220/pr10568/post-10572-native-revalidation.json) · [WASM 재대조](../assets/issues-oldest-batch11-20261220/pr10568/post-10572-wasm-revalidation.json).
- Native·fresh WASM 정본 보호 각각 24조건 2,632쪽, 총 5,264쪽은 공식 TSV의 하락·상승·누락 0쪽이며 모두 직전 검증 PNG와 동일하다. 최저 98.81%/98.82%. [Native 보호](../assets/issues-oldest-batch11-20261220/protected/native-revalidation-10572.json) · [WASM 보호](../assets/issues-oldest-batch11-20261220/protected/wasm-revalidation-10572.json).
- #10572의 Ubuntu GTK Native FFI, fmt/build/test/Clippy와 GJS 17쪽 미리보기 이동·취소를 통과했다. 성명 셀의 지연 붙여넣기, 저장·재열기, 성공 후 다른 문서 열기·닫기·새 문서·종료 및 저장 취소·외부 파일 변경 오류를 실제 확인했으며, HWP 저장본 3개의 Native 재열기에서 41개 텍스트 줄 중 성명 셀 한 줄만 의도대로 변경됐다. [Linux GTK 증거](../assets/issues-oldest-batch11-20261220/pr10572/linux-gtk-validation.json).

## 원격 코드 CI와 후속 처리

코드 head `e8334bbe3a1aedde8742632d6da8f7584632c1a8`에서 상태 40개 중 성공 34개(정책 상태 포함), 정상 생략 6개, 실패 0개, mergeable `MERGEABLE` 및 mergeStateStatus `CLEAN`을 확인했다. [CI](https://github.com/edwardkim/rhwp/actions/runs/50665887935) · [Canvas visual diff](https://github.com/edwardkim/rhwp/actions/runs/50665887759) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50665887877) · [Print](https://github.com/edwardkim/rhwp/actions/runs/50665887870) · [Adapter](https://github.com/edwardkim/rhwp/actions/runs/50665887880) · [Proptest](https://github.com/edwardkim/rhwp/actions/runs/50665887873) · [최종 CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50669939641). [exact head CI 증거](../assets/issues-oldest-batch11-20261220/code-ci.json).

문서 trailing head의 필수 체크 및 병합 가능 상태 확인 뒤 병합하고, 관련 해결 이슈 11건에 증거 댓글 및 종료 확인, #9431·#9566의 후속 증거 등록, 원 PR 5건의 실제 리뷰·증거·리뷰 요청 정리 및 종료, devel 동기화와 작업 전용 산출물 정리를 수행한다.
