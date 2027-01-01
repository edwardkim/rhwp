from __future__ import annotations

import json
import os
import re
import subprocess
import textwrap
import tempfile
import unittest
from pathlib import Path


WORKFLOW_PATH = Path(__file__).resolve().parents[2] / ".github/workflows/ci.yml"
CLASSIFIER_PATH = Path(__file__).resolve().parents[1] / "ci-impact-classifier.cjs"
TESTS_DIR = Path(__file__).resolve().parents[2] / "tests"
WORKER_MARKER = "  # [#2393] 기본 테스트 병렬화"

# [#4040] 파일 전체가 native-skia 로 게이트된 integration test.
#
# default-feature worker 는 이 파일을 통째로 cfg-out 하므로, Native Skia job 이
# 명시적으로 실행하지 않으면 **어디에서도 돌지 않는다.**
#
# 판별은 양쪽 방향의 오탐을 모두 막아야 한다. 한쪽으로 좁으면 부류를 놓치고,
# 반대쪽으로 넓으면 배선할 이유가 없는 파일을 배선하라고 요구한다.
#
# - 게이트는 중첩된다 — `render_p37_direct_pdf_export.rs` 는
#   `#![cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]` 형태라
#   정확 일치로 좁히면 놓친다. 그래서 괄호 균형으로 술어를 잘라 본다.
# - `not(feature = "native-skia")` 는 **정반대 조건**이고 `any(feature =
#   "native-skia", target_os = "linux")` 는 Linux 에서 feature 없이도 참이다.
#   native-skia 를 끈 상태에서 술어가 반드시 거짓일 때만 이 부류로 본다.
# - 문자열·줄/블록 주석 안의 cfg 인용과 블록 안의 inner attribute 는 crate
#   게이트가 아니다. Rust 비코드 영역을 같은 길이의 공백으로 가린 뒤 최상위
#   inner attribute 만 찾는다.
_INNER_CFG_OPEN = re.compile(r"#!\[\s*cfg\s*\(")
_OUTER_CFG_OPEN = re.compile(r"#\s*\[\s*cfg\s*\(")
_RAW_STRING_OPEN = re.compile(r'(?:br|rb|r)(?P<hashes>#{0,255})"')
_CFG_TOKEN = re.compile(
    r'\s*(?:(?P<ident>[A-Za-z_][A-Za-z0-9_]*)|'
    r'(?P<string>"(?:\\.|[^"\\])*")|(?P<punct>[(),=]))'
)
_FUNCTION_DECLARATION = re.compile(
    r"(?<![A-Za-z0-9_])"
    r"(?:(?:pub(?:\s*\([^()\n]*\))?)\s+)?"
    r"(?:const\s+)?(?:async\s+)?(?:unsafe\s+)?(?:extern\s+)?fn\s+"
    r"(?P<name>[A-Za-z_][A-Za-z0-9_]*)"
)
_MODULE_DECLARATION = re.compile(
    r"(?<![A-Za-z0-9_])"
    r"(?:(?:pub(?:\s*\([^()\n]*\))?)\s+)?mod\s+"
    r"(?P<name>[A-Za-z_][A-Za-z0-9_]*)"
)
_CFG_ATTR_OPEN = re.compile(r"#\s*\[\s*cfg_attr\s*\(")
_PATH_ATTRIBUTE_OPEN = re.compile(r"#\s*\[\s*path\s*=")
_TEST_ATTRIBUTE = re.compile(r"#\s*\[\s*test\s*\]")


def _mask_rust_non_code(source: str) -> str:
    """문자열과 중첩 가능 주석을 같은 길이의 공백으로 가린다."""
    masked = list(source)

    def blank(start: int, end: int) -> None:
        for offset in range(start, end):
            if masked[offset] != "\n":
                masked[offset] = " "

    index = 0
    while index < len(source):
        if source.startswith("//", index):
            end = source.find("\n", index + 2)
            end = len(source) if end == -1 else end
            blank(index, end)
            index = end
            continue

        if source.startswith("/*", index):
            depth = 1
            end = index + 2
            while end < len(source) and depth > 0:
                if source.startswith("/*", end):
                    depth += 1
                    end += 2
                elif source.startswith("*/", end):
                    depth -= 1
                    end += 2
                else:
                    end += 1
            blank(index, end)
            index = end
            continue

        raw = _RAW_STRING_OPEN.match(source, index)
        if raw:
            terminator = '"' + raw.group("hashes")
            end = source.find(terminator, raw.end())
            end = len(source) if end == -1 else end + len(terminator)
            blank(index, end)
            index = end
            continue

        if source[index] == '"':
            end = index + 1
            escaped = False
            while end < len(source):
                char = source[end]
                end += 1
                if escaped:
                    escaped = False
                elif char == "\\":
                    escaped = True
                elif char == '"':
                    break
            blank(index, end)
            index = end
            continue

        index += 1

    return "".join(masked)


def _brace_depths(code: str) -> list[int]:
    depths = []
    depth = 0
    for char in code:
        depths.append(depth)
        if char == "{":
            depth += 1
        elif char == "}" and depth > 0:
            depth -= 1
    return depths


def _matching_delimiter(code: str, opened: int, opening: str, closing: str) -> int | None:
    """마스킹된 Rust 코드에서 `opened`와 짝인 닫는 구분자 위치를 찾는다."""
    depth = 1
    index = opened + 1
    while index < len(code):
        if code[index] == opening:
            depth += 1
        elif code[index] == closing:
            depth -= 1
            if depth == 0:
                return index
        index += 1
    return None


def _outer_attributes_before(source: str, code: str, item_start: int) -> str:
    """item 바로 앞에 연속된 outer attribute 원문을 반환한다."""
    cursor = item_start
    attributes = []
    while True:
        while cursor > 0 and code[cursor - 1].isspace():
            cursor -= 1
        if cursor == 0 or code[cursor - 1] != "]":
            break

        close = cursor - 1
        depth = 1
        opened = close - 1
        while opened >= 0 and depth > 0:
            if code[opened] == "]":
                depth += 1
            elif code[opened] == "[":
                depth -= 1
            opened -= 1
        if depth != 0:
            break

        opened += 1
        hash_at = opened - 1
        while hash_at >= 0 and code[hash_at].isspace():
            hash_at -= 1
        if hash_at < 0 or code[hash_at] != "#":
            break
        if hash_at + 1 < len(code) and code[hash_at + 1] == "!":
            break

        attributes.append(source[hash_at:close + 1])
        cursor = hash_at

    return "\n".join(reversed(attributes))


def _item_body_range(code: str, declaration_end: int) -> tuple[int, int] | None:
    """함수 또는 inline module 선언 뒤의 body 범위를 반환한다."""
    index = declaration_end
    paren_depth = 0
    bracket_depth = 0
    while index < len(code):
        char = code[index]
        if char == "(":
            paren_depth += 1
        elif char == ")" and paren_depth > 0:
            paren_depth -= 1
        elif char == "[":
            bracket_depth += 1
        elif char == "]" and bracket_depth > 0:
            bracket_depth -= 1
        elif paren_depth == 0 and bracket_depth == 0:
            if char == ";":
                return None
            if char == "{":
                closing = _matching_delimiter(code, index, "{", "}")
                return None if closing is None else (index, closing)
        index += 1
    return None


def _cfg_predicate_at(source: str, code: str, opened: re.Match[str]) -> str | None:
    depth = 1
    index = opened.end()
    while index < len(code) and depth > 0:
        if code[index] == "(":
            depth += 1
        elif code[index] == ")":
            depth -= 1
        index += 1
    if depth != 0:
        return None
    return source[opened.end():index - 1]


def _cfg_predicates_in_attributes(attributes: str) -> list[str]:
    code = _mask_rust_non_code(attributes)
    predicates = []
    for opened in _OUTER_CFG_OPEN.finditer(code):
        predicate = _cfg_predicate_at(attributes, code, opened)
        if predicate is not None:
            predicates.append(predicate)
    return predicates


def _split_top_level_comma(source: str) -> tuple[str, str] | None:
    depth = 0
    for index, char in enumerate(source):
        if char == "(":
            depth += 1
        elif char == ")" and depth > 0:
            depth -= 1
        elif char == "," and depth == 0:
            return source[:index], source[index + 1:]
    return None


def _cfg_attr_enables_native_skia_test(attributes: str) -> bool:
    """`cfg_attr(native-skia 술어, test)`가 있는지 판정한다."""
    code = _mask_rust_non_code(attributes)
    for opened in _CFG_ATTR_OPEN.finditer(code):
        arguments = _cfg_predicate_at(attributes, code, opened)
        if arguments is None:
            continue
        split = _split_top_level_comma(arguments)
        if split is None:
            continue
        predicate, applied = split
        if (
            _requires_native_skia_enabled(predicate)
            and re.search(r"(?:^|,)\s*test\s*(?:,|$)", applied)
        ):
            return True
    return False


def _inner_cfg_predicates(source: str) -> list[str]:
    """crate 최상위 `#![cfg(...)]` 술어를 괄호 균형으로 잘라낸다."""
    code = _mask_rust_non_code(source)
    brace_depth = _brace_depths(code)

    predicates = []
    for opened in _INNER_CFG_OPEN.finditer(code):
        if brace_depth[opened.start()] != 0:
            continue
        predicate = _cfg_predicate_at(source, code, opened)
        if predicate is not None:
            predicates.append(predicate)
    return predicates


class _CfgParser:
    """이 계약에 필요한 Rust cfg meta-item의 작은 재귀 하강 parser."""

    def __init__(self, source: str) -> None:
        self.tokens = []
        index = 0
        while index < len(source):
            token = _CFG_TOKEN.match(source, index)
            if not token:
                if source[index:].strip():
                    raise ValueError(f"unsupported cfg syntax: {source[index:]!r}")
                break
            self.tokens.append(token.group("ident") or token.group("string") or token.group("punct"))
            index = token.end()
        self.index = 0

    def _take(self) -> str:
        if self.index >= len(self.tokens):
            raise ValueError("unexpected end of cfg predicate")
        token = self.tokens[self.index]
        self.index += 1
        return token

    def _accept(self, expected: str) -> bool:
        if self.index < len(self.tokens) and self.tokens[self.index] == expected:
            self.index += 1
            return True
        return False

    def parse(self) -> tuple:
        expression = self._expression()
        if self.index != len(self.tokens):
            raise ValueError(f"trailing cfg tokens: {self.tokens[self.index:]!r}")
        return expression

    def _expression(self) -> tuple:
        name = self._take()
        if not re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]*", name):
            raise ValueError(f"expected cfg name, got {name!r}")

        if self._accept("="):
            value = self._take()
            if not (value.startswith('"') and value.endswith('"')):
                raise ValueError(f"expected cfg string, got {value!r}")
            if name == "feature" and value[1:-1] == "native-skia":
                return ("native-skia",)
            return ("atom", name, value)

        if not self._accept("("):
            return ("atom", name)

        arguments = []
        if not self._accept(")"):
            while True:
                arguments.append(self._expression())
                if self._accept(")"):
                    break
                if not self._accept(","):
                    raise ValueError("expected ',' or ')' in cfg predicate")
                if self._accept(")"):
                    break
        return (name, *arguments)


def _evaluate_cfg(expression: tuple, native_skia: bool) -> bool | None:
    """다른 cfg atom은 미정으로 둔 3값 평가 결과를 반환한다."""
    operator, *arguments = expression
    if operator == "native-skia":
        return native_skia
    if operator == "atom":
        return None

    values = [_evaluate_cfg(argument, native_skia) for argument in arguments]
    if operator == "all":
        if False in values:
            return False
        return True if all(value is True for value in values) else None
    if operator == "any":
        if True in values:
            return True
        return False if all(value is False for value in values) else None
    if operator == "not" and len(values) == 1:
        return None if values[0] is None else not values[0]
    return None


def _requires_native_skia_enabled(predicate: str) -> bool:
    """native-skia를 끄면 반드시 거짓이고 켜면 가능성이 생기는 술어인가."""
    try:
        expression = _CfgParser(predicate).parse()
    except ValueError:
        return False
    disabled = _evaluate_cfg(expression, native_skia=False)
    enabled = _evaluate_cfg(expression, native_skia=True)
    return disabled is False and enabled is not False


def source_is_file_gated_native_skia(source: str) -> bool:
    """소스 텍스트가 파일 전체를 native-skia **활성** 조건으로 게이트하는가."""
    return any(
        _requires_native_skia_enabled(predicate)
        for predicate in _inner_cfg_predicates(source)
    )


def file_gated_native_skia_tests() -> list[str]:
    """`tests/*.rs` 중 파일 게이트된 native-skia test 의 stem 목록."""
    return sorted(
        path.stem
        for path in TESTS_DIR.glob("*.rs")
        if source_is_file_gated_native_skia(path.read_text(encoding="utf-8"))
    )


def _function_gated_native_skia_test_names(source: str) -> list[str]:
    """혼합 crate의 native-skia 전용 test 이름을 module 내부까지 찾는다."""
    if source_is_file_gated_native_skia(source):
        return []

    code = _mask_rust_non_code(source)
    functions = [
        (function, _item_body_range(code, function.end()))
        for function in _FUNCTION_DECLARATION.finditer(code)
    ]
    function_bodies = [body for _, body in functions if body is not None]

    native_module_bodies = []
    for module in _MODULE_DECLARATION.finditer(code):
        if any(opened < module.start() < closed for opened, closed in function_bodies):
            continue
        attributes = _outer_attributes_before(source, code, module.start())
        if not any(
            _requires_native_skia_enabled(predicate)
            for predicate in _cfg_predicates_in_attributes(attributes)
        ):
            continue
        body = _item_body_range(code, module.end())
        if body is not None:
            native_module_bodies.append(body)

    names = []
    for function, _ in functions:
        if any(opened < function.start() < closed for opened, closed in function_bodies):
            continue
        attributes = _outer_attributes_before(source, code, function.start())
        is_test = bool(_TEST_ATTRIBUTE.search(attributes))
        cfg_attr_test = _cfg_attr_enables_native_skia_test(attributes)
        if not is_test and not cfg_attr_test:
            continue
        function_gate = any(
            _requires_native_skia_enabled(predicate)
            for predicate in _cfg_predicates_in_attributes(attributes)
        )
        module_gate = any(
            opened < function.start() < closed
            for opened, closed in native_module_bodies
        )
        if function_gate or module_gate or cfg_attr_test:
            names.append(function.group("name"))
    return names


def function_gated_native_skia_tests() -> list[str]:
    """`tests/*.rs`의 혼합 crate 함수 게이트 목록을 `stem::fn`으로 반환한다."""
    found = []
    for path in TESTS_DIR.glob("*.rs"):
        source = path.read_text(encoding="utf-8")
        found.extend(
            f"{path.stem}::{name}"
            for name in _function_gated_native_skia_test_names(source)
        )
    return sorted(found)


def _path_attribute_values(source: str) -> list[str]:
    """주석·문자열을 제외한 `#[path = "..."]` 값을 반환한다."""
    code = _mask_rust_non_code(source)
    found = []
    for opened in _PATH_ATTRIBUTE_OPEN.finditer(code):
        bracket = code.find("[", opened.start())
        close = _matching_delimiter(code, bracket, "[", "]")
        if close is None:
            continue
        attribute = source[opened.start():close + 1]
        matched = re.search(r'=\s*"([^"]+)"', attribute)
        if matched is not None:
            found.append(matched.group(1))
    return found


def file_gated_native_skia_support_files() -> list[str]:
    """파일 게이트 target의 `#[path]` support를 저장소 상대 경로로 반환한다."""
    repo_root = TESTS_DIR.parent.resolve()
    found = set()
    for path in TESTS_DIR.glob("*.rs"):
        source = path.read_text(encoding="utf-8")
        if not source_is_file_gated_native_skia(source):
            continue
        for relative in _path_attribute_values(source):
            resolved = (path.parent / relative).resolve()
            found.add(resolved.relative_to(repo_root).as_posix())
    return sorted(found)


class CiImpactWorkflowTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.workflow = WORKFLOW_PATH.read_text(encoding="utf-8")
        cls.preflight, cls.workers = cls.workflow.split(WORKER_MARKER, maxsplit=1)

    def _step(self, name: str, source: str | None = None) -> str:
        workflow = source or self.workflow
        step = workflow.split(f"      - name: {name}", maxsplit=1)[1]
        boundary = re.search(r"(?m)^(?:      - name:|  [A-Za-z0-9_-]+:)\s*", step)
        return step[: boundary.start()] if boundary else step

    def _job(self, name: str) -> str:
        match = re.search(
            rf"(?ms)^  {re.escape(name)}:\n.*?(?=^  [A-Za-z0-9_-]+:\n|\Z)",
            self.workflow,
        )
        self.assertIsNotNone(match, name)
        return match.group(0) if match else ""

    def _run_aggregate(self, **overrides: str) -> subprocess.CompletedProcess[str]:
        step = self._step("Check Build & Test worker results")
        script = textwrap.dedent(step.split("        run: |\n", maxsplit=1)[1])
        env = {
            **os.environ,
            "PREFLIGHT_RESULT": "success",
            "FAST_PASS": "false",
            "RUST_REQUIRED": "false",
            "NATIVE_SKIA_REQUIRED": "false",
            "FRONTEND_MODE": "unit",
            "IMPACT_REASON": "classified:studio-unit",
            "BUILD_ARCHIVE_A_RESULT": "skipped",
            "BUILD_ARCHIVE_B_RESULT": "skipped",
            "BUILD_ARCHIVE_C_RESULT": "skipped",
            "BUILD_ARCHIVE_D_RESULT": "skipped",
            "BUILD_ARCHIVE_E_RESULT": "skipped",
            "TEST_ARCHIVE_A_1_RESULT": "skipped",
            "TEST_ARCHIVE_B_1_RESULT": "skipped",
            "TEST_ARCHIVE_C_1_RESULT": "skipped",
            "TEST_ARCHIVE_D_1_RESULT": "skipped",
            "TEST_ARCHIVE_E_1_RESULT": "skipped",
            "LINT_RESULT": "skipped",
            "NATIVE_SKIA_RESULT": "skipped",
            "APPKIT_REQUIRED": "false",
            "APPKIT_RESULT": "skipped",
            "FRONTEND_UNIT_RESULT": "success",
            "FRONTEND_PACKAGE_RESULT": "skipped",
            "PROMOTION_RESULT": "skipped",
            "CANONICAL_PROMOTION": "false",
            **overrides,
        }
        return subprocess.run(
            ["bash", "-e", "-o", "pipefail", "-c", script],
            check=False,
            capture_output=True,
            env=env,
            text=True,
        )

    def test_preflight_exposes_every_axis_with_fail_closed_defaults(self) -> None:
        expected_defaults = {
            "rust_required": "'true'",
            "frontend_mode": "'package'",
            "frontend_canvas_required": "'true'",
            "render_required": "'true'",
            "native_skia_required": "'true'",
            "codeql_languages": "'javascript-typescript,python,rust,actions'",
            "classification_status": "'full'",
            "classifier_version": "'unavailable'",
            "impact_reason": "'fail-closed:impact-unavailable'",
            "impact_authority": "'unavailable'",
            "security_sweep_samples_json": "'[]'",
        }
        for output, default in expected_defaults.items():
            with self.subTest(output=output):
                self.assertIn(f"      {output}:", self.preflight)
                self.assertIn(default, self.preflight)

    def test_appkit_reference_paths_and_renames(self) -> None:
        step = self._step("Collect CI impact input", self.preflight)
        classifier = step[step.index("function affectsAppKit("):step.index("function writeInput(")]
        cases = [
            [{"filename": "apps/AppKit/Package.swift"}],
            [{"filename": "apps/Shared/insert-palette.json"}],
            [{"filename": "bindings/swift/Sources/Rhwp/Rhwp.swift", "status": "removed"}],
            [{"filename": "bindings/Native/Cargo.toml"}],
            [{"filename": "bindings/Native/src/session.rs"}],
            [{"filename": "other.swift", "previous_filename": "apps/AppKit/main.swift"}],
            [{"filename": "apps/Gtk/main.rs"}, {"filename": "bindings/Native/tests/test.py"}],
            [{"filename": "apps/AppKitOther/main.swift"}, {"filename": "src/lib.rs"}],
            [],
        ]
        result = subprocess.check_output(
            ["node", "-e", classifier + "console.log(JSON.stringify(" +
             json.dumps(cases) + ".map(affectsAppKit)))"], text=True,
        )
        self.assertEqual(json.loads(result), [True] * 6 + [False] * 3)
        self.assertIn("input.forceFullReason === 'collection-error' || affectsAppKit(input.files)", step)

    def test_appkit_runs_only_for_ready_devel_pr_and_cannot_publish(self) -> None:
        output = next(line for line in self.preflight.splitlines() if "appkit_required:" in line)
        for condition in ("github.event_name == 'pull_request'", "github.base_ref == 'devel'",
                          "github.event.pull_request.draft != true", "steps.finalize.outputs.fast_pass != 'true'",
                          "steps.collect-impact.outputs.appkit_required != 'false'"):
            self.assertIn(condition, output)
        job = self._job("appkit-reference")
        for setting in ("if: needs.preflight.outputs.appkit_required == 'true'",
                        "runs-on: macos-15", "contents: read", "persist-credentials: false",
                        "--features native-skia-metal -- -C strip=none", "apps/AppKit/check.sh"):
            self.assertIn(setting, job)
        for forbidden in ("secrets.", "upload-artifact", "contents: write", "id-token: write"):
            self.assertNotIn(forbidden, job)

    def test_required_appkit_build_must_succeed(self) -> None:
        aggregate = self._job("build-and-test")
        self.assertIn("      - appkit-reference", aggregate)
        self.assertIn("needs['appkit-reference'].result", aggregate)
        for state in ("failure", "cancelled", "skipped", "success"):
            with self.subTest(state=state):
                result = self._run_aggregate(APPKIT_REQUIRED="true", APPKIT_RESULT=state)
                self.assertEqual(result.returncode == 0, state == "success", result.stdout + result.stderr)

    def test_preflight_collects_only_new_sample_docs_for_security_sweep(self) -> None:
        collect = self._step("Collect CI impact input", self.preflight)
        self.assertIn("function securitySweepSamples(files)", collect)
        self.assertIn(".filter((file) => file.status === 'added')", collect)
        self.assertIn("filename.startsWith('samples/')", collect)
        self.assertIn("/\\.(hwp|hwpx|hml)$/i.test(filename)", collect)
        self.assertIn(
            "core.setOutput('security_sweep_samples_json', JSON.stringify(samplePaths));",
            collect,
        )

        summary = self._step("Summarize CI impact classification", self.preflight)
        self.assertIn(
            "SECURITY_SWEEP_SAMPLES_JSON: "
            "${{ steps.collect-impact.outputs.security_sweep_samples_json || '[]' }}",
            summary,
        )
        self.assertIn("security_sweep_samples_json", summary)

    def test_classifier_uses_pr_base_sha_without_checkout_credentials(self) -> None:
        step = self._step("Check out trusted CI impact classifier", self.preflight)
        self.assertIn(
            "ref: ${{ github.event_name == 'pull_request' "
            "&& github.event.pull_request.base.sha || github.sha }}",
            step,
        )
        self.assertIn("persist-credentials: false", step)
        self.assertIn("sparse-checkout: scripts/ci-impact-classifier.cjs", step)
        self.assertIn("sparse-checkout-cone-mode: false", step)
        self.assertIn("id: checkout-impact-classifier", step)
        self.assertIn("Classify CI impact", self.preflight)
        self.assertIn(
            "Stage 4 activates frontend_mode, render_required, rust_required, "
            "and native_skia_required",
            self.preflight,
        )
        self.assertIn("pr-base-trusted", self.preflight)
        self.assertNotIn("pr-base-trusted-shadow", self.preflight)

    def test_font_fixture_generators_are_registered_as_render_tools(self) -> None:
        classifier = CLASSIFIER_PATH.read_text(encoding="utf-8")
        tool_block = classifier.split("const RENDER_TOOL_PATHS = new Set([", maxsplit=1)[1].split(
            "]);",
            maxsplit=1,
        )[0]
        for expected in (
            "scripts/generate_font_glyph_payload_fixture.py",
            "scripts/generate_exact_face_collection_fixture.py",
            "scripts/generate_exact_kerning_fixture.py",
            "scripts/generate_font_native_hwpx_fixture.py",
        ):
            with self.subTest(path=expected):
                self.assertIn(f"'{expected}'", tool_block)

    def test_missing_classifier_checkout_cannot_claim_trusted_authority(self) -> None:
        self.assertIn(
            "const classifierPath = path.join(\n"
            "              workspace,\n"
            "              'scripts',\n"
            "              'ci-impact-classifier.cjs',",
            self.preflight,
        )
        self.assertIn(
            "const checkoutSucceeded = "
            "process.env.CLASSIFIER_CHECKOUT_OUTCOME === 'success'\n"
            "              && fs.existsSync(classifierPath);",
            self.preflight,
        )
        self.assertIn(
            "const authority = !checkoutSucceeded\n"
            "              ? 'unavailable'",
            self.preflight,
        )

    def test_review_only_fast_pass_does_not_pay_classifier_cost(self) -> None:
        for step_name in (
            "Check out trusted CI impact classifier",
            "Collect CI impact input",
            "Classify CI impact",
        ):
            with self.subTest(step=step_name):
                self.assertIn(
                    "if: ${{ steps.finalize.outputs.fast_pass != 'true' }}",
                    self._step(step_name, self.preflight),
                )

    def test_label_events_do_not_restart_ci_and_manual_dispatch_forces_full(self) -> None:
        self.assertIn(
            "types: [opened, reopened, synchronize, ready_for_review, converted_to_draft]",
            self.workflow,
        )
        self.assertNotIn("labeled, unlabeled", self.workflow)
        collect = self._step("Collect CI impact input", self.preflight)
        self.assertNotIn("label.name === 'ci:full'", collect)
        self.assertIn("context.eventName === 'workflow_dispatch'", collect)
        self.assertIn("? 'manual-or-tag'", collect)

    def test_stage4_consumes_frontend_rust_and_native_axes_but_defers_codeql(self) -> None:
        self.assertIn("needs.preflight.outputs.frontend_mode", self.workers)
        for active_axis in (
            "needs.preflight.outputs.rust_required",
            "needs.preflight.outputs.native_skia_required",
        ):
            with self.subTest(axis=active_axis):
                self.assertIn(active_axis, self.workers)
        self.assertNotIn("needs.preflight.outputs.codeql_languages", self.workers)

    def test_unit_and_package_jobs_are_mutually_exclusive(self) -> None:
        unit = self._job("frontend-unit-gates")
        package = self._job("frontend-package-gates")
        self.assertIn("needs.preflight.outputs.frontend_mode == 'unit'", unit)
        self.assertIn("npx tsc --project tsconfig.ci-unit.json --noEmit", unit)
        self.assertIn("npm --prefix rhwp-studio run test", unit)
        self.assertNotIn("wasm-pack build", unit)
        self.assertIn("needs.preflight.outputs.frontend_mode == 'package'", package)
        self.assertIn("wasm-pack build --target web --dev", package)
        self.assertIn("npm --prefix rhwp-studio run test", package)
        self.assertIn("npm --prefix rhwp-studio run build", package)

    def test_npm_cache_is_shared_and_only_trusted_regression_can_save(self) -> None:
        unit = self._job("frontend-unit-gates")
        package = self._job("frontend-package-gates")
        for job in (unit, package):
            setup = self._step("Set up Node.js", job)
            self.assertIn("package-manager-cache: false", setup)
            self.assertNotRegex(setup, r"(?m)^ *cache:")
            self.assertIn("npm config get cache", self._step("Resolve npm cache directory", job))
            restore = self._step("Restore frontend npm cache", job)
            self.assertIn("uses: actions/cache/restore@", restore)
            self.assertLess(job.index("Restore frontend npm cache"), job.index("npm --prefix"))
        self.assertNotIn("actions/cache/save@", unit)
        inputs = self._step("Restore frontend npm cache", unit)
        self.assertIn("with: &frontend-npm-cache", inputs)
        self.assertIn("with: *frontend-npm-cache", self._step("Restore frontend npm cache", package))
        self.assertIn("node-cache-${{ runner.os }}-x64-npm-", inputs)
        self.assertEqual(re.findall(r"'([^']+/package-lock.json)'", inputs), [
            f"{directory}/package-lock.json" for directory in
            ("rhwp-studio", "rhwp-chrome", "rhwp-firefox", "rhwp-vscode", "scripts/frontend-metrics")
        ])
        save = self._step("Save frontend npm cache", package)
        self.assertIn("uses: actions/cache/save@", save)
        for step in (inputs, save):
            self.assertIn("path: ${{ steps.npm_cache_dir.outputs.path }}", step)
        self.assertIn("key: ${{ steps.npm_cache.outputs.cache-primary-key }}", save)
        condition = " ".join(save.split("if: >-", 1)[1].split("uses:", 1)[0].split())
        self.assertEqual(condition, "github.event_name == 'workflow_dispatch' && inputs.release_grade != true && "
                         "(github.ref == 'refs/heads/devel' || github.ref == 'refs/heads/main') && "
                         "steps.npm_cache.outputs.cache-hit != 'true' && steps.npm_cache.outputs.cache-primary-key != ''")

    def test_frontend_package_install_uses_cache_first_without_implicit_audit(self) -> None:
        package = self._job("frontend-package-gates")
        install = self._step("Install frontend package dependencies", package)

        self.assertIn("timeout-minutes: 60", package)
        expected_commands = [
            f"npm --prefix {package_path} ci --no-audit --prefer-offline"
            for package_path in (
                "rhwp-studio",
                "rhwp-chrome",
                "rhwp-firefox",
                "rhwp-vscode",
            )
        ]
        actual_commands = [
            line.strip()
            for line in install.splitlines()
            if line.strip().startswith("npm --prefix")
        ]
        self.assertEqual(expected_commands, actual_commands)
        self.assertNotIn("--offline", install)
        self.assertNotIn("--ignore-scripts", install)

    def test_frontend_product_restore_is_opt_in_for_manual_regression(self) -> None:
        job = self._job("frontend-package-gates")
        option = self.workflow.split("      reuse_frontend_wasm:", 1)[1].split("      seed_rust_cache:", 1)[0]
        self.assertIn("type: boolean", option)
        self.assertIn("default: false", option)
        restore = self._step("Restore frontend standard WASM product", job)
        condition = " ".join(restore.split("if: >-", 1)[1].split("continue-on-error:", 1)[0].split())
        self.assertEqual(condition, "steps.frontend_product_key.outputs.key != '' && "
                         "(github.event_name == 'pull_request' || "
                         "(github.event_name == 'workflow_dispatch' && inputs.reuse_frontend_wasm == true "
                         "&& inputs.release_grade != true))")
        self.assertNotIn("restore-keys:", restore)
        verify = self._step("Verify cached frontend standard WASM", job)
        self.assertIn("steps.frontend_product_cache.outputs.cache-hit == 'true'", verify)
        self.assertLess(job.index("Verify cached frontend standard WASM"), job.index("Restore frontend WASM cargo cache"))
        cargo = self._step("Restore frontend WASM cargo cache", job)
        self.assertIn("steps.frontend_verified_wasm.outputs.verified != 'true'", cargo)
        build = self._step("Build optimized WASM for frontend Canvas gates", job)
        self.assertIn("PRODUCT_VERIFIED: ${{ steps.frontend_verified_wasm.outputs.verified }}", build)
        self.assertNotIn("continue-on-error:", build)

    def test_cached_frontend_package_requires_verification_and_falls_back(self) -> None:
        job = self._job("frontend-package-gates")

        def script(name):
            return textwrap.dedent(self._step(name, job).split("run: |\n", 1)[1])

        verify = script("Verify cached frontend standard WASM")
        build = script("Build optimized WASM for frontend Canvas gates")
        # Run the workflow shell. Only substitute the compiler and receipt helper.
        stub = r"""
python3() {
  case "$1 ${2:-}" in
    "scripts/ci_render_build_cache.py restore")
      [[ "$VERIFY" == true ]] || return 1 ;;
    "scripts/measure_render_diff_wasm.py --profile")
      echo compiled >> calls
      [[ "$COMPILE" == true ]] || return 7 ;;
    "scripts/ci_render_build_cache.py record") return 0 ;;
    *) return 9 ;;
  esac
  mkdir -p output/frontend-canvas-build pkg
  echo '{}' > output/frontend-canvas-build/build.json
  echo js > pkg/rhwp.js
  echo wasm > pkg/rhwp_bg.wasm
}
"""
        for valid, can_build in [(True, False), (False, True), (False, False)]:
            with self.subTest(valid=valid, can_build=can_build), tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                output = root / "output.txt"
                output.touch()
                env = dict(os.environ, GITHUB_OUTPUT=str(output), PRODUCT_KEY="key",
                           VERIFY=str(valid).lower(), COMPILE=str(can_build).lower())
                subprocess.run(["bash", "-c", stub + verify], cwd=root, env=env, check=True, capture_output=True)
                verified = "verified=true" in output.read_text().splitlines()
                self.assertEqual(verified, valid)
                env["PRODUCT_VERIFIED"] = "true" if verified else ""
                result = subprocess.run(["bash", "-c", stub + build], cwd=root, env=env, capture_output=True)
                self.assertEqual(result.returncode, 0 if valid or can_build else 7)
                self.assertEqual((root / "calls").exists(), not valid)
                self.assertEqual("bundle_ready=true" in output.read_text().splitlines(), not valid and can_build)

    def test_frontend_canvas_shares_one_release_package_and_requires_browser_execution(self) -> None:
        package = self._job("frontend-package-gates")
        optimized = self._step("Build optimized WASM for frontend Canvas gates", package)
        development = self._step("Build fresh WASM package for frontend gates", package)
        browser = self._step("Run frontend Canvas gates", package)
        self.assertIn("frontend_canvas_required == 'true'", optimized)
        self.assertIn("frontend_canvas_required != 'true'", development)
        self.assertIn("--profile release --build-mode standard", optimized)
        self.assertIn("frontend_canvas_required == 'true'", browser)
        self.assertIn("node scripts/frontend-canvas-gates.mjs --with-studio", browser)
        self.assertIn("CANVAS_CHROME_PATH: ${{ steps.frontend-canvas-chromium.outputs.path }}", browser)
        for name, script in (
            ("Run undo depth measurement gate (#5769)", "e2e:undo-depth"),
            ("Run Studio responsive toolbar gate (#6118, #6138)", "e2e:responsive"),
        ):
            standalone = self._step(name, package)
            self.assertIn("frontend_canvas_required != 'true'", standalone)
            self.assertIn(f"npm run {script}", standalone)
            self.assertNotIn("continue-on-error", standalone)
        self.assertIn("/output/frontend-canvas-build/build.json", browser)
        self.assertNotIn("continue-on-error", browser)
        for command in ("cargo build", "export-pdf", "RHWP_RENDER_DIFF_PDF"):
            self.assertNotIn(command, browser)
        bindings = self._step("Verify WASM bindings and editor embed contract", package)
        self.assertIn("scripts/tests/frontend-canvas-gates.test.mjs", bindings)

    def test_rust_lint_and_archive_builder_require_rust_axis(self) -> None:
        lint = self._job("lint")
        self.assertIn("needs.preflight.outputs.rust_required == 'true'", lint)

        for archive_name, target_group, expected_needs in (
            ("build-test-archive-a", "lib", "needs: [preflight]"),
            (
                "test-archive-b-shard-1",
                "integration-b",
                "needs: [preflight, resolve-nextest-duration-policy]",
            ),
            (
                "test-archive-c-shard-1",
                "integration-c",
                "needs: [preflight, resolve-nextest-duration-policy]",
            ),
            (
                "test-archive-d-shard-1",
                "integration-d",
                "needs: [preflight, resolve-nextest-duration-policy]",
            ),
            (
                "test-archive-e-shard-1",
                "integration-e",
                "needs: [preflight, resolve-nextest-duration-policy]",
            ),
        ):
            with self.subTest(archive=archive_name):
                archive = self._job(archive_name)
                self.assertIn("needs.preflight.outputs.rust_required == 'true'", archive)
                self.assertIn(expected_needs, archive)
                self.assertNotIn("needs.lint.result", archive)
                self.assertNotIn("frontend-unit-gates", archive)
                self.assertNotIn("frontend-package-gates", archive)
                self.assertIn(f"target_group: {target_group}", archive)
                if archive_name != "build-test-archive-a":
                    self.assertIn(
                        "needs.resolve-nextest-duration-policy.result == 'success'",
                        archive,
                    )
                    self.assertIn(
                        "duration_policy_sha: ${{ needs.resolve-nextest-duration-policy.outputs.duration_policy_sha }}",
                        archive,
                    )

    def test_lint_checkout_bounds_git_http_stalls(self) -> None:
        lint = self._job("lint")
        checkout = lint.split("      - uses: actions/checkout@", 1)[1].split("\n      - ", 1)[0]
        self.assertIn('          GIT_HTTP_LOW_SPEED_LIMIT: "1024"', checkout)
        self.assertIn('          GIT_HTTP_LOW_SPEED_TIME: "180"', checkout)
        self.assertIn("          fetch-depth: 0", checkout)
        self.assertNotIn("continue-on-error", checkout)

    def test_failed_lint_blocks_successful_archives(self) -> None:
        archives = {
            key: "success"
            for label in "ABCDE"
            for key in (f"BUILD_ARCHIVE_{label}_RESULT", f"TEST_ARCHIVE_{label}_1_RESULT")
        }
        for lint_result in ("failure", "cancelled"):
            with self.subTest(lint=lint_result):
                result = self._run_aggregate(RUST_REQUIRED="true", LINT_RESULT=lint_result, **archives)
                self.assertNotEqual(result.returncode, 0)
                self.assertIn("Rust lane expected success", result.stdout)

    def test_lint_prepares_derived_test_targets_before_cargo_commands(self) -> None:
        lint = self._job("lint")
        prepare = self._step("Prepare derived Rust test suites", lint)
        self.assertIn("node scripts/rust-test-suite-manifest.mjs --prepare", prepare)
        self.assertLess(
            lint.index("Prepare derived Rust test suites"),
            lint.index("Format check"),
        )
        self.assertEqual(
            1,
            lint.count("node scripts/rust-test-suite-manifest.mjs --prepare"),
        )

    def test_manual_and_tag_wasm_build_preserves_release_package(self) -> None:
        job = self._job("wasm-build")
        self.assertIn("    tags: ['v*']", self.workflow)
        self.assertIn("if: github.event_name == 'workflow_dispatch' || startsWith(github.ref, 'refs/tags/v')", job)
        self.assertIn("timeout-minutes: 35", job)
        self.assertEqual(job.count("uses: actions/checkout@"), 1)
        checkout = job.split("uses: actions/checkout@", 1)[1].split("\n      - ", 1)[0]
        self.assertEqual(checkout.splitlines()[1:], [
            "        with:",
            "          sparse-checkout-cone-mode: false",
            "          sparse-checkout: |",
            "            /*",
            "            !/mydocs/pr/assets/",
        ])
        self.assertNotIn("sudo rm -rf", job)
        self.assertIn("run: wasm-pack build --target web --release", job)
        upload = self._step("Upload WASM artifacts", job)
        self.assertIn("uses: actions/upload-artifact@", upload)
        self.assertIn("name: rhwp-wasm-pkg", upload)
        self.assertIn("path: pkg/", upload)
        self.assertIn("retention-days: 30", upload)

    def test_native_skia_checkout_excludes_only_pr_asset_pngs(self) -> None:
        job = self._job("native-skia-tests")
        self.assertEqual(job.count("uses: actions/checkout@"), 1)
        checkout = job.split("uses: actions/checkout@", 1)[1].split("\n      - ", 1)[0]
        options = [
            line.strip() for line in checkout.splitlines()[1:]
            if line.strip() and not line.lstrip().startswith("#")
        ]
        self.assertEqual(options, [
            "with:",
            "sparse-checkout-cone-mode: false",
            "sparse-checkout: |",
            "/*",
            "!/mydocs/pr/assets/**/*.png",
        ])

    def test_native_skia_prepares_derived_test_targets_before_cargo_commands(self) -> None:
        native_skia = self._job("native-skia-tests")
        prepare = self._step("Prepare derived Rust test suites", native_skia)
        self.assertIn("node scripts/rust-test-suite-manifest.mjs --prepare", prepare)
        self.assertLess(
            native_skia.index("- name: Prepare derived Rust test suites"),
            native_skia.index("- name: Native Skia tests"),
        )
        self.assertEqual(
            1,
            native_skia.count("node scripts/rust-test-suite-manifest.mjs --prepare"),
        )

    def test_native_skia_disk_cleanup_runs_only_below_the_archive_threshold(self) -> None:
        native_skia = self._job("native-skia-tests")
        cleanup = self._step(
            "Free disk space (remove unused pre-installed toolchains)", native_skia
        )
        threshold = "if (( available_gb < 30 )); then"
        removal = "sudo rm -rf /usr/local/lib/android /usr/share/dotnet"

        self.assertIn("df -BG --output=avail /", cleanup)
        self.assertIn(threshold, cleanup)
        self.assertEqual(1, cleanup.count(removal))
        self.assertLess(cleanup.index(threshold), cleanup.index(removal))
        self.assertIn("Skip cleanup: ${available_gb}GB available", cleanup)

    def test_native_skia_apt_timeout_fails_instead_of_skipping_tests(self) -> None:
        native = self._job("native-skia-tests")
        install = self._step("Install native Skia runtime packages", native)
        self.assertIn("timeout 180 apt-get", install)
        self.assertIn("native_skia_runtime_ready", install)
        self.assertIn('exit "${status}"', install)
        self.assertNotIn("available=false", install)
        self.assertNotIn("Native Skia tests skipped", install)
        for name in ("Prepare derived Rust test suites", "Native Skia tests"):
            self.assertNotIn("        if:", self._step(name, native))
        for option in ("Acquire::Retries=3", "Acquire::http::Timeout=30",
                       "Acquire::https::Timeout=30", "DPkg::Lock::Timeout=60"):
            self.assertIn(option, install)

    def _run_native_skia_bootstrap(self, *, ready=False, update_errors=(),
                                   install_errors=(), missing_after_install=False,
                                   wrong_family=False):
        # 실제 workflow 셸을 실행하되 시스템 패키지·글꼴은 수정하지 않는다.
        step = self._step("Install native Skia runtime packages", self._job("native-skia-tests"))
        script = textwrap.dedent(step.split("        run: |\n", 1)[1])
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            binaries = root / "bin"
            binaries.mkdir()
            font = root / "font.ttf"
            font.write_text("bootstrap readability fixture", encoding="utf-8")
            commands = {
                "sudo": 'exec "$@"',
                "pkg-config": '[ "$RHWP_TEST_READY" = 1 ] || [ -f "$RHWP_TEST_MARKER" ]',
                "fc-match": 'case "$*" in *family*) if [ "$RHWP_TEST_WRONG_FAMILY" = 1 ]; then echo Other; else echo "DejaVu Sans"; fi;; *) echo "$RHWP_TEST_FONT";; esac',
                "timeout": textwrap.dedent("""\
                    test "$1" = 180 || exit 98
                    shift
                    test "$1" = apt-get || exit 98
                    for arg in "$@"; do
                        case "$arg" in
                            update) verb=update; errors=$RHWP_TEST_UPDATE_ERRORS ;;
                            install) verb=install; errors=$RHWP_TEST_INSTALL_ERRORS ;;
                        esac
                    done
                    test -n "$verb" || exit 98
                    previous="$(grep -cx "apt $verb" "$RHWP_TEST_APT_LOG" || true)"
                    printf 'apt %s\\n' "$verb" >> "$RHWP_TEST_APT_LOG"
                    for status in $errors; do
                        if [ "$previous" -eq 0 ]; then
                            exit "$status"
                        fi
                        previous=$((previous - 1))
                    done
                    exec "$@"
                    """),
                "apt-get": 'for arg in "$@"; do if [ "$arg" = install ] && [ "$RHWP_TEST_NO_MARKER" != 1 ]; then touch "$RHWP_TEST_MARKER"; fi; done',
                "sleep": 'printf "sleep %s\\n" "$*" >> "$RHWP_TEST_APT_LOG"',
            }
            for name, command in commands.items():
                path = binaries / name
                path.write_text("#!/bin/sh\n" + command + "\n", encoding="utf-8")
                path.chmod(0o755)
            log = root / "apt.log"
            log.touch()
            env = {**os.environ, "PATH": str(binaries) + os.pathsep + os.environ["PATH"],
                   "GITHUB_OUTPUT": str(root / "outputs"), "RHWP_TEST_MARKER": str(root / "ready"),
                   "RHWP_TEST_FONT": str(font), "RHWP_TEST_APT_LOG": str(log),
                   "RHWP_TEST_READY": str(int(ready)),
                   "RHWP_TEST_UPDATE_ERRORS": " ".join(map(str, update_errors)),
                   "RHWP_TEST_INSTALL_ERRORS": " ".join(map(str, install_errors)),
                   "RHWP_TEST_NO_MARKER": str(int(missing_after_install)),
                   "RHWP_TEST_WRONG_FAMILY": str(int(wrong_family))}
            result = subprocess.run(["bash", "-e", "-c", script], env=env,
                                    text=True, capture_output=True, timeout=10)
            return result, log.read_text().splitlines()

    def test_native_skia_ready_dependencies_do_not_call_apt(self):
        result, calls = self._run_native_skia_bootstrap(ready=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(calls, [])

    def test_native_skia_timeout_fails_after_three_retries(self):
        result, calls = self._run_native_skia_bootstrap(update_errors=(124,) * 5)
        self.assertEqual(result.returncode, 124, result.stdout + result.stderr)
        self.assertEqual(calls, ["apt update", "sleep 60"] * 3 + ["apt update"])

    def test_native_skia_apt_error_fails_with_last_status(self):
        result, calls = self._run_native_skia_bootstrap(update_errors=(124, 100, 124, 100))
        self.assertEqual(result.returncode, 100, result.stdout + result.stderr)
        self.assertEqual(calls, ["apt update", "sleep 60"] * 3 + ["apt update"])

    def test_native_skia_update_can_succeed_on_third_retry(self):
        result, calls = self._run_native_skia_bootstrap(update_errors=(124,) * 3)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertEqual(calls, ["apt update", "sleep 60"] * 3 + ["apt update", "apt install"])

    def test_native_skia_retries_install_without_repeating_update(self):
        result, calls = self._run_native_skia_bootstrap(install_errors=(100,))
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertEqual(calls, ["apt update", "apt install", "sleep 60", "apt install"])

    def test_native_skia_install_must_restore_actual_dependencies(self):
        result, calls = self._run_native_skia_bootstrap()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertEqual(calls, ["apt update", "apt install"])

    def test_native_skia_successful_apt_without_dependencies_is_failure(self):
        result, _ = self._run_native_skia_bootstrap(missing_after_install=True)
        self.assertNotEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_native_skia_wrong_fallback_family_is_not_ready(self):
        result, _ = self._run_native_skia_bootstrap(ready=True, wrong_family=True)
        self.assertNotEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_native_skia_starts_after_preflight_without_lane_serialization(self) -> None:
        native = self._job("native-skia-tests")
        self.assertIn("needs: [preflight]", native)
        self.assertIn("needs.preflight.outputs.native_skia_required == 'true'", native)
        self.assertNotIn("needs.lint.result", native)
        self.assertNotIn("frontend-unit-gates", native)
        self.assertNotIn("frontend-package-gates", native)
        self.assertNotIn("needs.preflight.outputs.frontend_mode", native)
        self.assertNotIn("build-test-archive-", native)
        self.assertNotIn("test-regular-shard", native)
        self.assertNotIn("test-slow-shard", native)

    def test_aggregate_harness_stops_at_the_next_job_boundary(self) -> None:
        step = self._step("Check Build & Test worker results")
        script = textwrap.dedent(step.split("        run: |\n", maxsplit=1)[1])
        self.assertNotIn("wasm-build:", script)
        self.assertNotIn("startsWith(github.ref", script)

    def test_native_skia_integration_targets_are_classifier_inputs(self) -> None:
        # 역방향 감시: job 이 실행하는 target 은 classifier 소유여야 한다.
        native_step = self._step("Native Skia tests")
        classifier = CLASSIFIER_PATH.read_text(encoding="utf-8")
        targets = set(
            re.findall(r"(?:--test|--cargo-test) ([A-Za-z0-9_]+)", native_step)
        )
        self.assertTrue(targets)
        for target in targets:
            with self.subTest(target=target):
                source = TESTS_DIR / "cases" / f"{target}.rs"
                if not source.is_file():
                    source = TESTS_DIR / f"{target}.rs"
                self.assertTrue(source.is_file(), f"missing Native Skia target source: {target}")
                source_path = source.relative_to(TESTS_DIR.parent).as_posix()
                self.assertIn(f"'{source_path}'", classifier)

    def test_discovery_finds_the_known_file_gated_native_skia_tests(self) -> None:
        """발견 패턴이 망가지면 아래 테스트가 조용히 무의미해진다.

        `render_p37_direct_pdf_export` 는 `all(...)` 중첩 게이트라, 정확 일치
        패턴으로는 잡히지 않는다. 이 단언이 그 회귀를 막는다.
        """
        found = file_gated_native_skia_tests()
        for expected in [
            "cli_exit_codes_native",
            "issue_1144_native",
            "issue_2083_hide_fill_page_background",
            "issue_2292_chart_png_clip",
            "issue_2293_chart_png_text",
            "render_p37_direct_pdf_export",
        ]:
            self.assertIn(expected, found)
        # 함수 게이트 파일은 이 부류가 아니다 — 별도 축(#4132)이다.
        self.assertNotIn("issue_2225_missing_picture_placeholder", found)
        self.assertNotIn("cli_exit_codes", found)

    def test_only_documented_mixed_function_gate_remains(self) -> None:
        """[#4132] 새 함수 게이트 test를 파일 규약 밖의 예외로 만들지 않는다."""
        self.assertEqual(
            function_gated_native_skia_tests(),
            [
                "issue_2225_missing_picture_placeholder::"
                "issue_2225_export_png_defaults_to_screen_skia_profile",
            ],
        )

    def test_file_gated_native_skia_support_files_are_classifier_inputs(self) -> None:
        """[#4132] target이 공유하는 helper 변경도 Native job을 선택해야 한다."""
        support_files = file_gated_native_skia_support_files()
        for expected in [
            "tests/support/cli_exit_code_support.rs",
            "tests/support/issue_1144_support.rs",
        ]:
            self.assertIn(expected, support_files)

        classifier = CLASSIFIER_PATH.read_text(encoding="utf-8")
        missing = [
            path for path in support_files if f"'{path}'" not in classifier
        ]
        self.assertEqual(
            missing,
            [],
            "file-gated native-skia target의 #[path] support가 classifier 소유 목록에 없다",
        )

    def test_function_gate_discovery_rejects_non_tests_and_false_cfgs(self) -> None:
        detected = [
            '#[cfg(feature = "native-skia")]\n#[test]\nfn native_test() {}',
            '#[test]\n#[cfg(all(unix, feature = "native-skia"))]\nfn native_test() {}',
            (
                'mod native_probe {\n'
                '    #[cfg(feature = "native-skia")]\n'
                '    #[test]\n'
                '    fn native_test() {}\n'
                '}'
            ),
            (
                '#[cfg(feature = "native-skia")]\n'
                'mod native_probe {\n'
                '    #[test]\n'
                '    fn native_test() {}\n'
                '}'
            ),
            '#[cfg_attr(feature = "native-skia", test)]\nfn native_test() {}',
        ]
        rejected = [
            '#[cfg(not(feature = "native-skia"))]\n#[test]\nfn opposite() {}',
            '#[cfg(any(feature = "native-skia", unix))]\n#[test]\nfn optional() {}',
            '#[cfg(feature = "native-skia")]\nfn helper() {}',
            'const S: &str = r#"#[cfg(feature = "native-skia")] #[test] fn quoted() {}"#;',
            'fn nested() { #[cfg(feature = "native-skia")] #[test] fn inner() {} }',
        ]
        for source in detected:
            with self.subTest(detected=source):
                self.assertEqual(
                    _function_gated_native_skia_test_names(source),
                    ["native_test"],
                )
        for source in rejected:
            with self.subTest(rejected=source):
                self.assertEqual(_function_gated_native_skia_test_names(source), [])

    def test_function_gate_discovery_handles_attributes_without_backtracking(self) -> None:
        source = (
            "\t#[]\n" * 2_000
            + '#[doc = "a]b"]\n'
            '#[cfg(feature = "native-skia")]\n'
            '#[test]\n'
            'fn bracketed_doc() {}\n'
        )
        self.assertEqual(
            _function_gated_native_skia_test_names(source),
            ["bracketed_doc"],
        )

    def test_path_support_discovery_ignores_commented_attributes(self) -> None:
        source = '''
#![cfg(feature = "native-skia")]
// #[path = "support/commented.rs"]
#[path = "support/real.rs"]
mod support;
'''
        self.assertEqual(_path_attribute_values(source), ["support/real.rs"])

    def test_discovery_rejects_negated_gates_and_quoted_attributes(self) -> None:
        """[PR #4170 리뷰] 발견 패턴의 **반대 방향** 오탐도 막는다.

        위 테스트는 "놓치지 않는가" 만 본다. 넓은 쪽 오탐은 저장소에 해당 파일이
        생기기 전까지 드러나지 않으므로 합성 입력으로 고정한다.

        - `not(feature = "native-skia")` 는 native-skia 빌드에서 오히려 cfg-out
          되므로, 배선을 요구하면 0건짜리 target 이 생긴다.
        - 이 저장소는 한국어 `//!` 문서에 cfg 속성을 자주 인용한다. 인용은
          게이트가 아니다.
        """
        for source in [
            '#![cfg(feature = "native-skia")]',
            '#![cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]',
            '#![cfg(all(\n    not(target_arch = "wasm32"),\n    feature = "native-skia"\n))]',
            '#![cfg(not(not(feature = "native-skia")))]',
            '#![cfg(any(feature = "native-skia", all(feature = "native-skia", unix)))]',
        ]:
            with self.subTest(gated=source):
                self.assertTrue(source_is_file_gated_native_skia(source))

        for source in [
            '#![cfg(not(feature = "native-skia"))]',
            '#![cfg(all(not(target_arch = "wasm32"), not(feature = "native-skia")))]',
            '#![cfg(any(feature = "native-skia", target_os = "linux"))]',
            '//! `#![cfg(feature = "native-skia")]` 로 파일을 게이트한다',
            '// #![cfg(feature = "native-skia")]',
            '/* #![cfg(feature = "native-skia")] */',
            '/* outer /* #![cfg(feature = "native-skia")] */ comment */',
            'const S: &str = r##"#![cfg(feature = "native-skia")]"##;',
            'const S: &str = "#![cfg(feature = \\"native-skia\\")]";',
            'fn nested() { #![cfg(feature = "native-skia")] }',
            '#![cfg(not(target_arch = "wasm32"))]',
        ]:
            with self.subTest(not_gated=source):
                self.assertFalse(source_is_file_gated_native_skia(source))

    def test_every_file_gated_native_skia_test_is_wired(self) -> None:
        """[#4040] 파일 게이트된 native-skia test 는 job·classifier 양쪽에 있어야 한다.

        기존 `test_native_skia_integration_targets_are_classifier_inputs` 는
        **job 이 실행하는 target** 만 순회하므로, 양쪽 어디에도 없는 파일은 대조
        대상 자체가 아니라 조용히 빠진다. `issue_2083`·`issue_2292`·`issue_2293`
        이 정확히 그 경로로 새어 나갔다 — 파일 전체가 cfg-out 되어 default worker
        에서도 돌지 않고, Native job 도 실행하지 않는 상태였다.

        저장소를 직접 훑어 부류 자체를 강제한다.
        """
        native_step = self._step("Native Skia tests")
        classifier = CLASSIFIER_PATH.read_text(encoding="utf-8")
        targets = set(
            re.findall(r"(?:--test|--cargo-test) ([A-Za-z0-9_]+)", native_step)
        )

        missing_from_job = []
        missing_from_classifier = []
        for stem in file_gated_native_skia_tests():
            if stem not in targets:
                missing_from_job.append(stem)
            if f"'tests/{stem}.rs'" not in classifier:
                missing_from_classifier.append(stem)

        self.assertEqual(
            missing_from_job,
            [],
            "Native Skia job 이 실행하지 않는 파일 게이트 test 가 있다. "
            "`run-rust-test.mjs --cargo-test <name>` 을 release-test·release 두 경로에 추가한다.",
        )
        self.assertEqual(
            missing_from_classifier,
            [],
            "classifier 의 NATIVE_SKIA_RUST_FILES 에 없는 파일 게이트 test 가 있다. "
            "빠지면 그 파일을 고치는 PR 에서 Native Skia job 이 skip 된다.",
        )

    def test_native_skia_targets_run_in_both_profiles(self) -> None:
        """[#4040] release-test 와 release 두 경로가 같은 target 집합을 실행한다."""
        native_step = self._step("Native Skia tests")
        release_test = {
            match.group(1)
            for line in native_step.splitlines()
            if "--profile release-test" in line
            if (match := re.search(r"(?:--test|--cargo-test) ([A-Za-z0-9_]+)", line))
        }
        release = {
            match.group(1)
            for line in native_step.splitlines()
            if "--release" in line
            if (match := re.search(r"(?:--test|--cargo-test) ([A-Za-z0-9_]+)", line))
        }
        self.assertTrue(release_test)
        self.assertEqual(release_test, release)
        # These native-only cases live below tests/cases, outside the root-file
        # discovery above, and default-feature archives compile them out.
        self.assertTrue({"skia_region_plan", "skia_host_surface"}.issubset(release_test))

    def test_rust_workers_wait_only_for_their_archive_partition(self) -> None:
        self.assertIn("needs: [preflight, build-test-archive-a]", self._job("test-archive-a-shard-1"))
        for label in "bcde":
            worker = f"test-archive-{label}-shard-1"
            gate = self._job(f"build-test-archive-{label}")
            self.assertIn(f"needs: [preflight, {worker}]", gate)
            self.assertIn(f"needs['{worker}'].result == 'success'", gate)
            self.assertIn("needs.preflight.outputs.rust_required == 'true'", gate)
            self.assertIn(f"archive_label: {label}", gate)
            self.assertNotIn("native-skia-tests", gate)
            self.assertNotIn("native_skia_required", gate)
        self.assertNotIn("test-slow-shard:", self.workflow)

    def test_aggregate_validates_expected_success_and_skipped_states(self) -> None:
        aggregate = self._job("build-and-test")
        self.assertIn("- frontend-unit-gates", aggregate)
        self.assertIn("- frontend-package-gates", aggregate)
        self.assertIn("- native-skia-tests", aggregate)
        self.assertIn("RUST_REQUIRED:", aggregate)
        self.assertIn("NATIVE_SKIA_REQUIRED:", aggregate)
        self.assertIn("Rust lane expected success", aggregate)
        self.assertIn("Rust lane expected skipped", aggregate)
        self.assertIn("Native Skia lane expected success", aggregate)
        self.assertIn("Native Skia lane expected skipped", aggregate)
        self.assertIn("Unknown rust_required", aggregate)
        self.assertIn("Unknown native_skia_required", aggregate)
        self.assertIn("Frontend none lane expected skipped/skipped", aggregate)
        self.assertIn("Frontend unit lane expected success/skipped", aggregate)
        self.assertIn("Frontend package lane expected skipped/success", aggregate)
        self.assertIn("Unknown frontend mode", aggregate)

    def test_shard_count_artifacts_are_downloaded_only_for_rust_lane(self) -> None:
        aggregate = self._job("build-and-test")
        for step_name in (
            "Download archive A expected count",
            "Download archive B expected count",
            "Download archive C expected count",
            "Download archive D expected count",
            "Download archive E expected count",
            "Download shard counts",
            "Verify archive shard totals",
        ):
            with self.subTest(step=step_name):
                self.assertIn(
                    "needs.preflight.outputs.rust_required == 'true'",
                    self._step(step_name, aggregate),
                )

    def test_aggregate_accepts_every_supported_stage4_lane(self) -> None:
        rust_success = {
            "RUST_REQUIRED": "true",
            "LINT_RESULT": "success",
            "BUILD_ARCHIVE_A_RESULT": "success",
            "BUILD_ARCHIVE_B_RESULT": "success",
            "BUILD_ARCHIVE_C_RESULT": "success",
            "BUILD_ARCHIVE_D_RESULT": "success",
            "BUILD_ARCHIVE_E_RESULT": "success",
            "TEST_ARCHIVE_A_1_RESULT": "success",
            "TEST_ARCHIVE_B_1_RESULT": "success",
            "TEST_ARCHIVE_C_1_RESULT": "success",
            "TEST_ARCHIVE_D_1_RESULT": "success",
            "TEST_ARCHIVE_E_1_RESULT": "success",
        }
        cases = {
            "frontend-only": {},
            "rust-non-render": {
                **rust_success,
                "FRONTEND_MODE": "none",
                "FRONTEND_UNIT_RESULT": "skipped",
            },
            "rust-render": {
                **rust_success,
                "NATIVE_SKIA_REQUIRED": "true",
                "NATIVE_SKIA_RESULT": "success",
                "FRONTEND_MODE": "none",
                "FRONTEND_UNIT_RESULT": "skipped",
            },
            "non-rust-native-input": {
                "NATIVE_SKIA_REQUIRED": "true",
                "NATIVE_SKIA_RESULT": "success",
                "FRONTEND_MODE": "package",
                "FRONTEND_UNIT_RESULT": "skipped",
                "FRONTEND_PACKAGE_RESULT": "success",
            },
        }
        for name, env in cases.items():
            with self.subTest(lane=name):
                result = self._run_aggregate(**env)
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_aggregate_accepts_canonical_promotion_only_after_gate_success(self) -> None:
        for fast_pass in ("false", "true"):
            accepted = self._run_aggregate(
                FAST_PASS=fast_pass,
                CANONICAL_PROMOTION="true",
                PROMOTION_RESULT="success",
            )
            self.assertEqual(accepted.returncode, 0, accepted.stdout + accepted.stderr)

        rejected_cases = {
            "canonical-gate-skipped": {
                "CANONICAL_PROMOTION": "true",
                "PROMOTION_RESULT": "skipped",
            },
            "noncanonical-gate-ran": {
                "CANONICAL_PROMOTION": "false",
                "PROMOTION_RESULT": "success",
            },
            "canonical-state-missing": {
                "CANONICAL_PROMOTION": "",
                "PROMOTION_RESULT": "skipped",
            },
        }
        for fast_pass in ("false", "true"):
            for name, env in rejected_cases.items():
                with self.subTest(case=name, fast_pass=fast_pass):
                    result = self._run_aggregate(FAST_PASS=fast_pass, **env)
                    self.assertNotEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_aggregate_rejects_axis_result_mismatches(self) -> None:
        cases = {
            "unexpected-rust-worker": {"LINT_RESULT": "success"},
            "missing-native-worker": {
                "NATIVE_SKIA_REQUIRED": "true",
                "NATIVE_SKIA_RESULT": "skipped",
            },
            "unexpected-native-worker": {"NATIVE_SKIA_RESULT": "success"},
            "frontend-mismatch": {"FRONTEND_UNIT_RESULT": "skipped"},
            "unknown-rust-axis": {"RUST_REQUIRED": "maybe"},
            "unknown-native-axis": {"NATIVE_SKIA_REQUIRED": "maybe"},
        }
        for name, env in cases.items():
            with self.subTest(lane=name):
                result = self._run_aggregate(**env)
                self.assertNotEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_aggregate_fast_pass_still_accepts_skipped_heavy_jobs(self) -> None:
        result = self._run_aggregate(
            FAST_PASS="true",
            RUST_REQUIRED="true",
            NATIVE_SKIA_REQUIRED="true",
            FRONTEND_MODE="package",
            FRONTEND_UNIT_RESULT="skipped",
        )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_classifier_failures_remain_fail_closed_without_failing_preflight(self) -> None:
        for step_name in (
            "Check out trusted CI impact classifier",
            "Collect CI impact input",
            "Classify CI impact",
            "Summarize CI impact classification",
        ):
            with self.subTest(step=step_name):
                self.assertIn("continue-on-error: true", self._step(step_name, self.preflight))


class ReviewOnlyFileInventoryTests(unittest.TestCase):
    """실제 workflow JS를 실행해 불완전한 파일 목록의 fast-pass를 차단한다."""

    workflows = {
        "ci": ("ci.yml", False, True),
        "codeql": ("codeql.yml", False, True),
        "render": ("render-diff.yml", False, True),
        "adapter": ("adapter-diff.yml", True, False),
        "proptest": ("proptest-roundtrip.yml", False, True),
    }

    def execute_inventory(self, workflow, files, count, *, collector=False):
        filename, _, _ = self.workflows[workflow]
        source = (WORKFLOW_PATH.parent / filename).read_text(encoding="utf-8")
        variable = "files" if collector or workflow in ("adapter", "proptest") else "prFiles"
        start = source.index(
            f"const {variable} = await github.paginate(github.rest.pulls.listFiles"
        )
        end = source.index("writeInput(" if collector else "const commits =", start)
        fragment = textwrap.dedent(source[start:end])
        data = json.dumps({"files": files, "count": count})
        script = f"""
          const input = {data};
          const owner = 'owner', repo = 'repo';
          const pr = {{number: 1, changed_files: input.count, base: {{sha: 'base'}}}};
          const context = {{repo: {{owner, repo}}, eventName: 'pull_request',
            payload: {{pull_request: pr}}}};
          const github = {{rest: {{pulls: {{listFiles: 'files'}}}},
            paginate: async () => input.files}};
          const core = {{info() {{}}}};
          const isAllowedReviewPath = file => file.filename.startsWith('mydocs/');
          const isCiExecutionPath = () => false;
          const isAdapterExecutionPath = () => false;
          const isProptestExecutionPath = () => false;
          const hasTrustedReviewReuse = async () => false;
          let decision = null;
          const setResult = (value, reason) => {{decision = {{value, reason}};}};
          async function productionInventory() {{
            {fragment}
          }}
          try {{ await productionInventory();
            console.log(JSON.stringify({{decision, threw: false}}));
          }} catch (error) {{
            console.log(JSON.stringify({{decision, threw: true, message: error.message}}));
          }}
        """
        completed = subprocess.run(
            ["node", "--input-type=module"], input=script,
            capture_output=True, text=True, check=True,
        )
        return json.loads(completed.stdout)


def _add_inventory_case(workflow, case, collector=False):
    def test(self):
        incomplete = case in ("truncated", "unknown", "fractional")
        count = 4142 if case == "truncated" else None if case == "unknown" else 1.5 if case == "fractional" else 2
        files = [{"filename": f"mydocs/pr/assets/evidence-{i}.png"}
                 for i in range(3000 if case == "truncated" else 2)]
        if case == "mixed":
            files[-1] = {"filename": "src/renderer/layout.rs"}
        result = self.execute_inventory(workflow, files, count, collector=collector)
        if collector:
            self.assertEqual(result["threw"], incomplete)
        elif incomplete:
            self.assertEqual(result["decision"], {
                "value": self.workflows[workflow][1],
                "reason": "pull-file-list-incomplete",
            })
        elif case == "mixed":
            self.assertIsNone(result["decision"])
        else:
            self.assertEqual(result["decision"]["value"], self.workflows[workflow][2])
    suffix = "collector" if collector else "preflight"
    setattr(ReviewOnlyFileInventoryTests, f"test_{workflow}_{suffix}_{case}", test)


for _workflow in ReviewOnlyFileInventoryTests.workflows:
    for _case in ("truncated", "unknown", "fractional", "documents", "mixed"):
        _add_inventory_case(_workflow, _case)
for _workflow in ("ci", "codeql", "render"):
    for _case in ("truncated", "unknown", "fractional", "documents"):
        _add_inventory_case(_workflow, _case, collector=True)


if __name__ == "__main__":
    unittest.main()
