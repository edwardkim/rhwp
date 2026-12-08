# 2026-12-08 외부 PR 23건 통합 검증

고정한 devel은 `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e`다.
1차 제품 코드 `fd8dc5b89eddc1ad7eaafa24db6b3b297d4ad2c0`에서 Mac Native Skia
CLI와 fresh WASM을 산출했다. 이후 `bc9ed7d4471546b01753548d95acfe36259f8c8a`의
두 테스트 모듈 초기화에 호환 세대 값을 넣었다. 해당 HEAD를 Mac 최소 글꼴 환경에서
전체 회귀와 Native Skia 검사에 사용했다.

| 범위 | 결과 |
| --- | --- |
| 전체 integration 회귀 | 14,806건 통과 · 45건 skip |
| Native Skia | 라이브러리와 CI 지정 21개 모듈에서 4,251건 통과 |
| Studio 단위 테스트 | 2,857건 통과 · 2건 skip |
| 공개 WASM 바인딩 | 기존 5건과 #10024의 저장·재저장 재현 2건 통과 |
| 보호문서 | 24종·48조건·5,264행 전체가 갱신한 기준과 일치 |
| 원 PR 시각 검토 | 52조건·1,540쪽 비교와 주장 쪽의 raw·PDF PNG·review·overlay 보존 |

[검증 도구와 테스트 영수증](validation.json) · [원 PR 시각 조건과 전체 TSV](claims/index.json) ·
[한컴 인쇄본 확인 결과](claims/hancom-print-origins.json) · [보호문서 전쪽 대조](protected/comparison.json) ·
[정본 갱신 후 전쪽 대조](protected-after-update.json)

## 메인터너 보정

- #10046의 휴먼명조 굵은 글자 전진을 호환 세대별로 적용한다. 중첩 표의 한컴 2020 인쇄 환경에
  해당하는 2022 호환의 1.05em과 한컴 2024 모드의 1em을 유지한다. 보정 후 중첩 표의 전 17쪽은
  Native와 fresh WASM 모두 고정 devel의 PNG와 일치했다.
- #10067의 미주 사용자 기호를 새 한컴 2020 Print로 확인했다. 해당 HWPX의 2쪽에 있는 두 미주
  번호가 `<<`, `<<`에서 `<<<`, `<<<<`로 복원됐고 같은 문서 전 2쪽의 Native와 fresh WASM이
  모두 100.00%였다. [인쇄 영수증](table-cell-notes-lt-print-receipt.json) ·
  [해당 쪽 WASM review](claims/10067/table-cell-notes-lt-2020/wasm/png/p002/review.png) ·
  [overlay](claims/10067/table-cell-notes-lt-2020/wasm/png/p002/overlay.png)

## #10046 전쪽 98% 보정

초기 320쪽의 닫힌 자리차지 표 높이와 347쪽의 굵은 제목 글자 전진을 보정했다.
제품 코드 `0abebdb47de76f360cc2d37b58bc064121e0b919`에서 다시 빌드한 뒤 같은
HWP·한컴 2024 Print·96 DPI·글꼴 환경으로 양쪽 431쪽을 대조했다.

| 출력 | 보정 전 최저 | 보정 후 최저 | 98% 미달 | 원 PR 대비 하락 |
| --- | ---: | ---: | ---: | ---: |
| Native | 96.55% | 98.47% | 0쪽 | 0쪽 |
| fresh WASM | 96.63% | 98.42% | 0쪽 | 0쪽 |

[개별 리뷰와 직접 증적](../../archives/pr_10046_review.md) ·
[전쪽 대조 결과](mode4-threshold-repair/comparison.json) ·
[새 빌드의 SHA-256](mode4-threshold-repair/build-receipt.json)

최종 소스의 최소 글꼴 전체 회귀는 **14,807건 통과, 45건 제외**였다. CI와 같은 Native Skia 검사에서 라이브러리와 21개 통합 모듈의 4,251건을 통과했다.
보호문서 24종의 두 출력 경로, 총 **5,264행**이 보호값을 유지했다.
[최종 회귀](mode4-threshold-repair/latest-validation.json) · [최종 보호문서](mode4-threshold-repair/protected-audit.json)

## 보호문서 기준 조정

농업직업교육 보고서 WASM 211쪽의 고정 devel과 후보 실측값은 모두 99.84%다.
같은 입력·PDF·글꼴 공급·DPI를 사용했고 PNG도 동일하다. 유지보수자 지시에 따라 공식 하한
99.85%를 99.84%로 조정했다. [갱신 영수증](../visual-protected-baseline/updates/agri-vocational-wasm-p211-20261208.json) ·
[211쪽 review](protected/agri-vocational-wasm-211/review/review_211.png) ·
[overlay](protected/agri-vocational-wasm-211/overlay/overlay_211.png)

## #10024 저장·재저장

도형 앞 삽입으로 메모의 범위가 늘어나거나 메모 치환이 뒤 링크에 섞이는 동작을
고정 devel에서 공개 WASM으로 재현했다. 원 PR의 두 재현을 HWP·HWPX로 반복
저장하고 다시 열어 도형 위치, 메모의 범위, 링크 텍스트와 주소가 보존되는 것을 확인했다.
[재현과 수정 결과](roundtrip-pr10024.json)
