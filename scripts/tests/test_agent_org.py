"""[#4720] 부서표와 배치 결과의 안내서·명령·승급 기준을 검사한다."""

from __future__ import annotations

import importlib.util
import json
import unittest
from pathlib import Path
from unittest.mock import patch

REPO_ROOT = Path(__file__).resolve().parents[2]
ORG_DIR = REPO_ROOT / "mydocs" / "tech" / "agent_org"
DEPARTMENTS = ORG_DIR / "departments.json"
INTAKE_SCHEMA = ORG_DIR / "intake_manifest.schema.json"
TRACKS_DIR = REPO_ROOT / "mydocs" / "tech" / "agent_roadmap"
AWS_LEVELS = ["AW-L1", "AW-L2", "AW-L3", "AW-L4", "AW-L5"]


def load_tool(name="agent_dispatch"):
    spec = importlib.util.spec_from_file_location(
        name, REPO_ROOT / "tools" / f"{name}.py")
    assert spec and spec.loader
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def org():
    return json.loads(DEPARTMENTS.read_text(encoding="utf-8"))


class OrgStructureTests(unittest.TestCase):
    def test_departments_json_is_well_formed(self):
        o = org()
        self.assertEqual(o["kind"], "agentOrg")
        self.assertEqual(len(o["departments"]), 8)
        self.assertEqual({d["id"] for d in o["departments"] if d.get("service")},
                         {"hr", "operations"})
        self.assertTrue(o.get("legitimacy"), "합법성 조항이 없다")

    def test_career_ladder_maps_to_aws_levels(self):
        ladder = org()["careerLadder"]
        self.assertEqual([r["aws"] for r in ladder], AWS_LEVELS)
        for rung in ladder:
            self.assertTrue(rung.get("level") and rung.get("promoteWhen"))

    def test_every_department_maps_to_real_assets(self):
        """모든 안내서는 부서 배치용 희소 체크아웃에도 포함한다."""
        sparse = load_tool("sparse_clone_hint")
        paths, unknown = sparse.resolve_paths(["agent-org"])
        self.assertEqual(unknown, [])
        self.assertNotIn("gym", sparse.PRESETS)
        self.assertNotIn("gym", paths)
        for d in org()["departments"]:
            with self.subTest(department=d["id"]):
                guide = Path(d["guide"])
                self.assertTrue((REPO_ROOT / guide).is_file(), guide)
                self.assertTrue(any(guide.is_relative_to(p) for p in paths), guide)
                self.assertTrue(d["tracks"])
                for tr in d["tracks"]:
                    self.assertTrue(list(TRACKS_DIR.glob(f"track_{tr.lower()}_*.md")), tr)
                self.assertFalse({"entryTask", "packs", "profile", "tool"} & d.keys())

    def test_intake_schema_is_valid_json_schema(self):
        schema = json.loads(INTAKE_SCHEMA.read_text(encoding="utf-8"))
        self.assertIn("agent", schema["required"])
        dept_ids = {d["id"] for d in org()["departments"]}
        enum = set(schema["properties"]["targetDepartment"]["enum"]) - {"any"}
        self.assertEqual(enum, dept_ids, "접수 스키마의 부서 enum 이 조직표와 어긋난다")


class DispatchTests(unittest.TestCase):
    def test_dispatch_routes_every_department_to_a_valid_assignment(self):
        dispatch = load_tool()
        commands = {
            "reception": "capabilities", "editing": "edit", "reading": "info",
            "verification": "replay", "security": "inspect", "standards": "conformance",
        }
        for d in org()["departments"]:
            with self.subTest(department=d["id"]):
                a = dispatch.dispatch({"agent": "t", "targetDepartment": d["id"]})
                self.assertEqual(a["department"]["id"], d["id"])
                self.assertEqual((a["kind"], a["schemaVersion"]), ("agentAssignment", "1.0"))
                self.assertIsNone(a["startTask"])
                self.assertIsNone(a["profile"])
                self.assertEqual(a["guide"], d["guide"])
                self.assertIn(d["guide"], dispatch.render(a))
                expected = [] if d.get("service") else [f"rhwp {commands[d['id']]} --help"]
                self.assertEqual(a["commands"], expected)

    def test_invalid_route_is_rejected(self):
        dispatch = load_tool()
        for bad in ({"guide": "mydocs/nonexistent.md"}, {"guide": "mydocs/../AGENTS.md"},
                    {"guide": "mydocs/manual"}, {"command": ""}):
            with self.subTest(route=bad):
                invalid = org()
                dispatch.pick_department(invalid, "editing").update(bad)
                with patch.object(dispatch, "load_org", return_value=invalid):
                    with self.assertRaisesRegex(ValueError, "editing"):
                        dispatch.dispatch({"agent": "t", "targetDepartment": "editing"})

    def test_unspecified_agent_goes_to_reception(self):
        dispatch = load_tool()
        a = dispatch.dispatch({"agent": "newbie"})
        self.assertEqual(a["department"]["id"], "reception")
        self.assertEqual(a["currentLevel"], "지원자")

    def test_unknown_department_is_rejected(self):
        dispatch = load_tool()
        for target in ("unknown", "", []):
            with self.subTest(target=target), self.assertRaisesRegex(ValueError, "알 수 없는 부서 id"):
                dispatch.dispatch({"agent": "t", "targetDepartment": target})

    def test_promotion_path_advances_with_level(self):
        dispatch = load_tool()
        a = dispatch.dispatch({"agent": "t", "targetDepartment": "editing", "awsLevel": "AW-L1"})
        self.assertEqual(a["currentLevel"], "신입")
        self.assertEqual(a["promotion"]["toAws"], "AW-L2")
        top = dispatch.dispatch({"agent": "t", "targetDepartment": "any", "awsLevel": "AW-L5"})
        self.assertEqual(top["department"]["id"], "reception")
        self.assertIsNone(top["promotion"])


if __name__ == "__main__":
    unittest.main()
