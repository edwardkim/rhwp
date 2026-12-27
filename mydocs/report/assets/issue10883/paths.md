# #10883 이관할 소스 참조와 CI 판정

## 소스 경로에 의존하는 검사

[A 패치](one.patch)의 삭제 쪽을 `git diff --no-renames --diff-filter=D --name-only HEAD^ HEAD -- src/`로 추출한다.
제품 Rust 파일 239개와 비게시 도구 1개다. 이 240개 상대 경로를 `tests/`의 Rust 파일에서 리터럴로 찾고, 주석과 설명 문자열을 제외했다.
[경로별 목록](test-source-paths.tsv)의 각 파일은 이동 뒤 기존 위치에서 사라졌으며 새 위치의 내용은 같았다.
직접 참조 38개가 검사 파일 19개에 있다.

| 사용처 | 참조 | 처리 |
| --- | ---: | --- |
| `include_str!` | 30 | 단독 문자열과 `concat!(env!("CARGO_MANIFEST_DIR"), …)` 양쪽을 옮긴다. |
| `#[path]` | 2 | [카탈로그 계약](../../../../tests/cases/cli_catalog_contract.rs)과 [JSON 계약](../../../../tests/cli_json_contract.rs)에서 같은 모듈을 검사한다. |
| 파일 읽기 | 1 | [MCP 원장](../../../../tests/mcp_spec_ledger_contract.rs)의 `SERVE_SRC`로 새 서버 소스를 읽는다. |
| 매니페스트 | 5 | 승인된 실행 이름과 진입점 목록에 대한 양성·음성 대조를 새 패키지별로 나눈다. |

처음 두 행은 파일 16개에서 컴파일 시점에 사용하는 경로다. 19개 중 17개가 [실행 파일 참조 검사](tests.tsv)와 겹친다.
두 목록의 합집합은 441개 파일이다. `CARGO_BIN_EXE_*`만 고치면 [구조 보존 검사](../../../../tests/cases/issue_4771_derived_layout_state.rs)와
[루트 실행 파일 계약](../../../../tests/support/root_binary_contract.rs)을 빠뜨리게 된다.
소스 검사를 실행 파일 검사로 대체하면 금지 메서드 호출과 카탈로그의 정적 검증이 사라지므로 두 검사를 함께 이관한다.
동적으로 경로를 조립하는 코드는 이 집계에서 빠질 수 있다.

## 경로에 따른 CI 선택

단일 파일이 바뀌는 후속 PR을 모의했다. 파일 이동 자체가 큰 PR이면 전체 검사로 분류되어 드러나지 않을 수 있다.
제품 경로는 `crates/rhwp-cli/<원래 경로>`, 도구는 `tools/font-metric-gen/<원래 경로>`로 두었다.
크기 실험에서 쓴 `packaging/lab-*`는 비교용 경로다.

1. `scripts/ci-impact-classifier.cjs`와 `scripts/ci-impact-policy.cjs`를 복사해 각각 기존 판정과 전환 판정의 두 세트를 만든다.
   전환용 복사본에서는 `'src/cli/…rs',`를 원소로 갖는 경로 목록에 대응하는 새 경로도 추가한다.
2. 두 모듈에 아래 입력을 넣는다. 원래 경로, 경로만 이동한 경우, 두 경로를 등록한 경우의 순서로 각 파일의 결과를 비교한다.
   전환용 복사본에서도 기존 경로에 대한 판정은 유지해야 한다.
3. [달라진 6개 파일](ci-paths.tsv)의 `base`, `moved`, `both_paths`를 대조한다. 나머지 234개는 두 판정에서 일치했다.

```js
function checks(classifier, policy, filename) {
    const files = [{filename, status: "modified"}];
    const c = classifier.classifyChanges({eventName: "pull_request", files});
    return [
        c.rust_required, c.render_required, c.native_skia_required, c.codeql_languages,
        policy.workflowRunExpected("Render Diff", files),
    ];
}
```

기존 정책에서 경로만 바꾸면 `document_io.rs`, `outputs/mod.rs`, `outputs/pdf.rs`에 대해
렌더러·Native Skia와 Render Diff가 선택되지 않는다. `outputs/raster.rs`, `outputs/sixel.rs`, `outputs/kitty.rs`는 Native Skia가 빠진다.
두 경로를 등록한 모의 판정에서는 240개 모두 기존 결과와 일치했다.
이는 로컬 판정 함수의 결과다. 실제 전환 때는 [Render Diff의 경로 필터](../../../../.github/workflows/render-diff.yml),
[판정 테스트의 디렉터리 탐색](../../../../scripts/tests/ci-impact-classifier.test.cjs), 정책 버전과 관련 검사도 맞춰야 한다.
전체 PR, 이동된 파일 1개만 바꾼 PR과 기존 경로의 삭제·이름 변경을 각각 확인하고 승인된 실제 CI에서 실행 여부를 확인한다.

## 개발 도구의 작업 공간

비게시 도구는 글꼴 하나를 조회할 때와 `--plan`을 처리할 때의 경로가 다르다.
두 시제품에서 단일 글꼴 조회는 성공했다. 반면 `--plan`은 저장소를 찾을 때 기존 위치의 `src/tools/font_metric_gen.rs`를 확인한다.
기존 저장소 안에 중첩한 분리 복제본에서는 그 복제본에만 둔 상대 계획을 상위 저장소에서 찾다가 종료 코드 1로 끝났다.
따라서 별도 패키지로 이동할 때 [경로 판정과 개발 도구 검사](dev-tool.patch)도 같은 변경에 포함한다.

검증용 패치는 A 또는 B를 적용한 뒤 사용한다. 실제 도구 위치를 `tools/font-metric-gen`으로 확정하면 패치의 실험용 경로도 함께 바꾼다.
루트의 `dead_code` 설정과 분리되면서 경고가 드러난 미사용 `TableEntry.length`는 저장과 읽기를 함께 제거했다.
테이블 디렉터리의 16바이트 경계 확인은 유지했다.

- [추적 중인 공개 계획](../../../tech/investigations/issue-4964/font_metric_generator_canary_plan.json)을 복제본 `output/isolated/probe.json`으로도 복사한다.
  상위 저장소에는 그 상대 경로가 없어야 한다. 이 실험에 사용하는 생성 소스·메타데이터는 별도 출력 경로로 지정한다.
- 도구 보정 전에는 분리 복제본에서 위 경로로 실패하고, 기존 소스 루트에서 기존 경로로 성공하는지 확인한다.
  패치 적용 뒤 복제본의 `src`에서 상대 계획을 읽어 생성한 결과와 기존 결과를 비교한다.
- `node --test scripts/tests/font_metric_gen.test.mjs`를 실행한다. 검사에서 사용하는 임시 출력과 개발용 target 경로가 쓰기 가능한지 확인한다.
  두 입력의 생성 소스와 메타데이터를 대조할 때 도구 자체의 소스 해시는 해당 소스 파일과 직접 비교한다.

### 분리한 도구의 실행 경계

공유 target의 실행 파일을 그대로 사용하면 외부 디렉터리에서 실행하는 검사가 원래 저장소를 찾을 수 있다.
이 경우에만 빌드한 파일을 복제본 안의 테스트 전용 디렉터리로 복사한다. 외부 임시 폴더를 가리키는 심볼릭 링크 검사도 있으므로
`TMPDIR`는 복제본 밖의 쓰기 가능한 임시 경로로 지정한다. 이 두 경계를 지키기 전에는 5개 중 2개가 실패했다.
경로를 분리한 뒤에는 기존 5개가 모두 통과했다. 어떤 검사의 기대값도 바꾸지 않았다.

[생성기 대조](generator.tsv)의 `before`는 경로 보완 전 분리본, `control`은 그 실행 파일을 기존 저장소에서 구동한 결과,
`after`는 A에 개발 도구 패치를 추가하고 분리본 안에서 구동한 결과다. 보정 전후 단일 글꼴 조회 출력도 같았다.
