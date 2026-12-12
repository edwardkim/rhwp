# #10231 2단계 — JSON과 명령 설명

기존 #3884 검사는 지원되지 않던 `--json`을 종료 코드 2로 거절하고 실패 시 표준 출력을 비우도록 했다.
옵션을 등록한 뒤에는 정상 입력의 출력 전체를 JSON으로 읽고 잘못된 옵션, 잘못된 파일, 혼합 실패, TSV 쓰기 실패를 분리해 검사한다.
`--batch`로 여러 파일을 읽어도 결과 객체는 하나다. MCP에는 읽기 전용 단일 경로만 공개한다.

## 검증

Rust 1.93.1 기본 빌드의 1단계 rlib에 변경한 bench와 출처 모듈을 직접 연결한 임시 진입점으로 JSON을 검사했다.
`rustc --edition 2021 --test`로 #3884의 JSON 6건, 잘못된 옵션 3건, `diagnostics_flag_contract`의 bench 5건이 통과했다.
정식 CLI와 메타데이터를 함께 소비하는 검사는 최종 검증에서 실행한다.

- `bench <공개 입력 네 건> -n 1 --json`은 2·4·3·6쪽을 반환했다. 본문 위치는 순서대로 0구역의 0·3·2·0번 문단이다.
  기본 빌드에서는 `skiaRaster`와 `directPdf`만 `nativeSkiaDisabled`였다.
- `bench --batch <임시 폴더> --json --stages -n 0 --tsv <임시 경로>`에서 `a.hwp`, `sub/z.HWP` 순서로
  결과가 나오고 1회 실행, TSV 3행을 확인했다.
- 위 네 입력에 `samples/hml/exambank_math_equations_min.hwpx`를 추가하면 종료 코드 1과 표준 출력 0바이트였다.
  별도 진단으로 이 샘플의 0구역 0~3번 문단 시작에서 캐럿 높이 0, 4번 문단 캐럿 중앙의 hit-test에서도
  `InvalidCoreResult`를 확인했다. 오류를 미측정 성공으로 처리하지 않는다. 캐럿 좌표 계산 변경은 범위 밖이다.

## 전체 회귀에서 확인한 등록 누락

제출 전 전체 검사에서 `agent_profile_router_contract`와 `agent_provenance_skill_contract`가
무상태 도구의 업무 프로필 누락과 출처 지도의 두 소비자 누락을 검출했다.
`hwp_bench`를 품질검증 프로필에 넣고 명령별 출처 목록과 설명에 `bench`를 추가했다.
도구의 인자 범위와 기존 검사의 판정 조건은 유지했다.
