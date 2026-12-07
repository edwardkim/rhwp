from __future__ import annotations

import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
COMPOSE_PATH = ROOT / "docker-compose.yml"
GUIDE_PATH = ROOT / "mydocs" / "manual" / "dev_environment_guide.md"


class DockerWasmComposeContractTests(unittest.TestCase):
    """#4089: Windows Docker WASM cache와 stale wasm-opt 방지 계약."""

    def setUp(self) -> None:
        self.compose = COMPOSE_PATH.read_text(encoding="utf-8")
        self.guide = GUIDE_PATH.read_text(encoding="utf-8")

    def test_wasm_target_is_a_named_volume_outside_the_host_mount(self) -> None:
        self.assertIn("CARGO_TARGET_DIR: /build-target", self.compose)
        self.assertIn("- wasm-target:/build-target", self.compose)
        self.assertIn("  wasm-target:\n", self.compose)
        self.assertNotIn("CARGO_TARGET_DIR: /app/target", self.compose)

    def test_stale_wasm_opt_is_removed_before_build(self) -> None:
        cleanup = self.compose.index("rm -f pkg/*-opt.wasm")
        build = self.compose.index("scripts/wasm-pack-locked.sh --target web")
        self.assertLess(cleanup, build)

    def test_host_pkg_ownership_is_restored_even_after_a_failed_build(self) -> None:
        self.assertIn("user: \"0:0\"", self.compose)
        self.assertIn("HOST_UID: ${UID:-1000}", self.compose)
        self.assertIn("HOST_GID: ${GID:-1000}", self.compose)
        self.assertIn("trap 'exit 130' INT", self.compose)
        self.assertIn("trap 'exit 143' TERM", self.compose)
        self.assertIn("trap finish EXIT", self.compose)
        self.assertIn('chown -R "$${HOST_UID}:$${HOST_GID}" pkg', self.compose)

    def test_guide_supports_optimized_host_builds_and_limits_no_opt_to_diagnostics(self) -> None:
        build_guide = self.guide.split("## WASM 빌드", 1)[1]
        self.assertIn("Docker는 필수 설치 조건이 아니다", build_guide)
        self.assertIn("최적화를 포함해 성공한 호스트 빌드는 정식", build_guide)
        diagnostics = build_guide.split("### 최적화 실패의 진단", 1)[1]
        self.assertIn("`--no-opt`는 최적화 단계의 문제를 분리하는 진단 옵션이다", diagnostics)
        self.assertIn("최적화를 포함한 빌드와 필수 검증을 완료한다", diagnostics)


if __name__ == "__main__":
    unittest.main()
