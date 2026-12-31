# #11205 수행계획 — Native 화면 캐시 재방문 적중 개선 (1라운드)

2026-12-31, base `1d9162a486`(#11200 병합 devel 선두). 브랜치 `task/11205-region-cache-revisit`.

## 1. 배경과 목표

[1차 실측](../report/handbook383_canvas_native_r1_20261230.md) §2에서 쪽 재방문은
캐시 적중 시 1.2~1.5ms, 미적중 시 99~472ms였다. [제2장](../feedback/win31_write_file_cache_rhwp.md)
§3의 예산별 실험에서 전체 쪽 캐시는 24 MiB 예산에서도 정순 재방문 적중이 0이었고,
원인은 `region_cache.rs`의 **전체 쪽 항목 수 고정 상한 4**다(타일은 64개라 30/30 적중).
목표는 재방문 적중을 높여 응답성을 줄이는 것이며, **출력 픽셀은 바꾸지 않는다**.

`reserve()`(`src/native_host/region_cache.rs:209`)의 축출은 세 갈래다:
① 종류별 항목 상한(`MAX_REGION_CACHE_ENTRIES`=4 / `MAX_TILE_CACHE_ENTRIES`=64) 도달 시
같은 종류의 최오래 항목, ② 바이트 예산(`max_bytes`, 기본 8 MiB) 초과 시 전체 최오래 항목,
③ 128 MiB 할당 가드. 현재 stats는 `evictions` 합계만 남겨 ①과 ②를 구분할 수 없다.

## 2. 단계

| 단계 | 내용 | 산출 |
| --- | --- | --- |
| X1 | **축출 원인 계측**: `NativeRegionCacheStats`에 원인별 카운터 추가(`evictions_entry_cap`·`evictions_budget`·`evictions_allocation_guard`, 타일 동형). 기존 `evictions` 합계는 보존(추가 필드는 JSON 직렬화에 가산적) | 계측 커밋 |
| X2 | **기준 실측 스크립트**: `bindings/Native/examples`의 `NativeWorker`로 1차 실측 13회 이동(편람)과 예산(8/16/24 MiB)×순서(정순/역순) 조합(test-image 5쪽)을 재현하는 스크립트를 `output/pr-review/11205/`에 두고 base 수치 고정. 각 요청의 RGBA 해시를 기록 | 기준 TSV |
| X3 | **최소 정책 변경 1건**: X2의 원인별 계측을 보고 결정한다. 1안(우선): 전체 쪽 항목 상한을 고정 4 대신 예산에서 유도 — `clamp(max_bytes / 현재 항목 평균 바이트 또는 요청 쪽 바이트, 4, 16)` 수준의 보수적 상향으로, 기본 8 MiB(쪽당 ~2.98 MB → 바이트가 먼저 제약)에서는 동작 불변이고 예산 상향 시에만 적중이 늘게 한다. 메타데이터 bound 목적(원 주석)은 상한 16으로 유지 | 정책 커밋 |
| X4 | **재실측·출력 불변 증명**: X2 동일 스크립트를 변경 후 재실행. (a) 시나리오 전 구간 쪽별 RGBA 해시가 base와 전부 동일, (b) 적중률·재방문 시간 전후 비교표, (c) `retained_bytes` 최대치(메모리 증가량) 보고 | 전후 비교표 |
| X5 | 단계말 게이트(기존 체인: 기준 2종 785쪽 — 캐시는 export 경로와 무관하나 관례 유지, lint·정책, 전체 회귀)와 `region_cache` 단위 테스트 보강(원인별 카운터·유도 상한 경계) | 게이트 로그 |

## 3. 검증 기준

- 출력 불변: X4(a)의 해시 전부 동일이 필수 증거다. 하나라도 다르면 변경을 되돌리고 원인을 찾는다.
- 응답성: 24 MiB×정순 재방문 적중 0→5, 기본 8 MiB 동작 불변(전후 수치 동일)을 기대값으로 한다.
  기대와 다르면 X2 계측으로 원인을 설명한 뒤 판단한다.
- 기존 `region_cache` 테스트와 전체 회귀 통과. 조판 비접촉이므로 Visual Sweep 축은
  해시 동일성으로 갈음하고, 785쪽 export 해시는 관례(회귀 안전망)로 유지한다.

## 4. 비범위

Studio 쪽 화면 캐시·워커 재사용(제2장 §5B), 그림 `Arc` 공유, 전체 쪽↔타일 경로 전환
(픽셀 차이 272/383쪽 판독 선행), 기본 예산 8 MiB 자체의 변경(측정만 하고 별도 판단).

## 5. 중단 조건

X4(a) 해시 불일치, X2에서 항목 상한이 지배 원인이 아님이 드러나는 경우(그때는 X3를
바이트 축출 순서 등 실측이 가리키는 지점으로 교체하고 재승인), 기존 테스트 회귀.

## 6. 진행 기록 (2026-12-31)

| 단계 | 결과 |
| --- | --- |
| X1 `b0ac31999c` | 원인 카운터 6종 + `EvictionCause`. clippy 무경고 |
| X2 기준 실측 | 가설 입증 — 16·24 MiB 전체 쪽 축출 5건 전부 `EntryCap`(24 MiB 정순 적중 0), 기본 8 MiB·편람 13회 이동은 전부 `Budget`. `base-x1-*.tsv` |
| X3 `b6352157c4` | 상한을 2 MiB/슬롯 비례로 유도(기본 4 불변, 최대 16) |
| X4 재실측 | **RGBA 해시 147행 base와 전부 동일**(출력 불변). 24 MiB 재방문 적중 0→5(정순)·4→5(역순), 16 MiB 수치 동일(원인 귀속만 EntryCap→Budget 정정), 8 MiB·타일·편람 불변. 메모리 상한 내 보유 14.3→17.8 MB. `cand-x3-*.tsv` |
| X5 `12f3abbf8b` | LRU 계약 테스트 2종 추가. 단계말 게이트 전부 통과(양 프로필 785쪽 일치, lint·정책, 전체 회귀 16,634건·43 skip — `x5_gate.log`) |
| X6 `3fe1b70502` | rustfmt 정렬(토큰 불변) |

**Native Skia 사전 검사**(정본 §CI와 같은 Native Skia 사전 검사, bwrap 최소 글꼴 환경 —
노출 글꼴 `ttfs/opensource` 5개 확인): release-test `--features native-skia` 라이브러리
4묶음 3,857+15+165+2건 통과, CI 목록 21개 통합 모듈 전부 ok,
**`issue_536_native_region_cache` 50건(기존 48+신규 2 — 새 테스트 실행 입증)**.
`skia_precheck.log`. 기본 게이트 nextest는 native-skia cfg 파일을 수집하지 않으므로
(16,634건 불변이 그 신호) 이 사전 검사가 신규 테스트의 유일한 실행 경로다.

함정 수확 3건: ① WSL bwrap에서 skia-bindings 빌드는 네트워크가 필요하고 DNS는
`/etc/resolv.conf → /mnt/wsl` 심링크라 `/mnt/wsl` 바인드가 필수(글꼴 격리는 유지).
② node는 nvm 설치라 `$HOME` 빈 tmpfs 아래서 `--ro-bind ~/.nvm` + PATH 지정 필요.
③ while 본문 말미의 `grep -q && {…}` 패턴은 비매치(정상)일 때 서브셸 종료 코드를
1로 오염시켜 `|| exit 1`을 오발화한다 — `if`문으로 교정. 또한 파이프라인 뒤 `||`는
실패를 가리므로 빌드·테스트 로그는 파일로 받고 종료 코드를 직접 검사한다.
