# #11232 수행계획 — Studio 부분 조판의 쪽 단위 화면 재사용 (1라운드)

2026-12-31, base `548f943d06`(devel 선두). 브랜치 `task/11232-studio-page-reuse`.

## 1. 배경과 정찰 결과

[연구 제2장 §5B](../feedback/win31_write_file_cache_rhwp.md) 실측: `frame(1,2,1)` 호출 시
SVG 콜백 `[1,2]→[2,3]→[1,2]` 6회 — 이미 그린 쪽도 다시 그린다. 코드 정찰로 원인 두 겹을 확정했다.

- **전부-아니면-전무 판정**: `ViewportDocumentOwner.canReuse`(owner.ts:105)는 retained의
  `pageIndexes`가 새 창(window)과 **순서까지 완전 일치**할 때만 true이고, `frame`(:112)은
  단일 `reuse` 플래그로 전 쪽을 재사용하거나 전 쪽을 다시 그린다(`paintUnchanged` 전역).
- **이동 경로는 후보조차 아님**: 워커 `view` 핸들러(worker.ts:150)는 `publish(...,
  undefined /* retained */)`로 호출한다 — retained는 `edit`만 전달(client.ts:103). 즉
  사용자 쪽 이동(1→2→1)은 구조적으로 매번 재그리기다.
- **소비자는 이미 호환**: `show()`(viewport-document-view.ts:313)는 bitmap·svg가 모두
  없는 쪽 항목을 기존 표면 유지로 처리한다 — 쪽 단위 무페인트 항목에 프로토콜 변경이
  필요 없다.
- 반례 축 중 '배율 변경'은 세션 내 비해당: scale은 `open` 명령에만 있어 세션 동안 고정.

## 2. 단계

| 단계 | 내용 | 산출 |
| --- | --- | --- |
| Y1 | **owner 쪽 단위 재사용**: `canReuse`를 쪽 집합 판정(`reusablePages(retained): Set<number>` — revision·layoutRevision 일치 시 retained.pageIndexes)으로 바꾸고, `frame`이 쪽별로 paint를 생략. `paintUnchanged`는 창 전체가 재사용일 때만 true(기존 의미 보존). 워커 publish의 글꼴 준비 생략 조건(worker.ts:81)도 같은 판정을 소비 | 커밋 |
| Y2 | **view 경로에 retained 공급**: `ViewportCommand.view`에 `retained?` 추가, `client.view(pageIndex, displayed?)`가 edit과 같은 ack를 구성, 워커 view 핸들러가 publish에 전달. 뷰의 `goTo`(L160)와 `sendEdits`(L204)의 ack 구성을 전부-일치 요구에서 "최신 revision 쌍과 일치하는 보유 쪽 필터"로 완화 | 커밋 |
| Y3 | **단위 테스트**: `tests/viewport-document.test.ts`에 쪽 단위 재사용 계약 추가 — 1→2→1 왕복에서 paint 콜백이 새 쪽에만 호출, revision/layoutRevision 불일치 시 전체 재그리기, complete 전이(layoutRevision 증가) 후 재사용 금지 | 커밋 |
| Y4 | **CDP e2e 기준·후보 실측**: 연구 §5B 시나리오를 e2e로 재현(편람 또는 biz_plan, 1→2→1→2→1). base 수치(그리기 횟수·시간) 고정 후 후보에서 감소 확인 + 같은 쪽 출력 동일성(SVG 문자열/비트맵 픽셀) + 반례 2종(편집 직후 이전 화면 미재사용, 총 쪽수 확정 전 필드 쪽의 complete 후 갱신) | 전후 비교표 |
| Y5 | 검증 묶음: `tsc`(타입 검사), `npm test`(vitest), e2e, 기록 | 게이트 로그 |

## 3. 검증 기준

- **출력 불변**: 재사용된 쪽의 화면이 다시 그린 결과와 동일(e2e에서 같은 쪽 SVG 문자열
  또는 비트맵 RGBA 해시 일치 — 연구 실측에서 중복 쪽 SVG 동일이 이미 확인된 성질을
  재사용 경로에서도 유지).
- **효과**: 1→2→1→2→1 왕복에서 쪽 그리기 횟수 6→2(새 쪽 조합의 첫 등장만) 수준 감소.
- **반례**: 편집 후(revision 증가)·전체 확정 전이 후(layoutRevision 증가) 재사용 금지가
  테스트로 고정. Rust/WASM 비접촉이므로 785쪽 체인·전체 회귀는 비해당, rhwp-studio
  범위 게이트(tsc·npm test·실제 브라우저)를 적용한다(local_validation 범위표).

## 4. 비범위

부분 조판 기본값(false) 변경, 먼 쪽 선행 조판(#10385), Canvas2D 워커 전송 최적화,
Native 캐시(#11205), 일반 편집기(canvas-view) 쪽 화면 캐시.

## 5. 중단 조건

출력 동일성 깨짐, 반례 테스트 실패, ack 완화가 기존 edit 경로 계약을 깨는 경우
(그때는 view 경로만 추가하고 ack 완화를 보류해 재승인).
