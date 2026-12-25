"""에이전트 자동 배치기 — 부서별 안내서와 다음 승급 기준 (#4720).

부서표에서 입문 자료를 찾고, 일반 부서에는 rhwp 명령의 도움말도 제공한다.
승급 조건은 에이전트 작업 표준(AWS)을 따른다.

## 접수 이력서(intake manifest) 형식

```json
{
  "agent": "너의-이름",
  "tools": ["claude-code", "mcp"],
  "targetDepartment": "editing",   // 또는 "any"/생략 → 접수처
  "awsLevel": "AW-L1"              // 현재 직급(생략 시 신입)
}
```

사용:
  python tools/agent_dispatch.py --manifest intake.json
  echo '{"agent":"claude","targetDepartment":"verification"}' | python tools/agent_dispatch.py
  python tools/agent_dispatch.py --agent claude --department editing --json
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[1]
ORG = REPO_ROOT / "mydocs" / "tech" / "agent_org" / "departments.json"


def load_org():
    return json.loads(ORG.read_text(encoding="utf-8"))


def pick_department(org: dict, target: str | None) -> dict:
    depts = {d["id"]: d for d in org["departments"]}
    if target is None or target == "any":
        target = "reception"
    if not isinstance(target, str) or target not in depts:
        raise ValueError(f"알 수 없는 부서 id: {target}")
    return depts[target]


def department_guide(dept: dict) -> str:
    guide = dept.get("guide")
    if isinstance(guide, str) and not Path(guide).is_absolute():
        path = (REPO_ROOT / guide).resolve()
        if path.is_relative_to(REPO_ROOT / "mydocs") and path.is_file():
            return guide
    raise ValueError(f"{dept['id']}: 부서 안내서를 찾을 수 없습니다: {guide}")


def next_rung(org: dict, aws_level: str | None) -> dict | None:
    ladder = org["careerLadder"]
    if not aws_level:
        return ladder[0]
    for i, rung in enumerate(ladder):
        if rung["aws"] == aws_level:
            return ladder[i + 1] if i + 1 < len(ladder) else None
    return ladder[0]


def dispatch(manifest: dict) -> dict:
    org = load_org()
    dept = pick_department(org, manifest.get("targetDepartment"))
    guide = department_guide(dept)
    commands = []
    if not dept.get("service"):
        command = dept.get("command")
        if not isinstance(command, str) or not re.fullmatch(r"[a-z][a-z0-9-]*", command):
            raise ValueError(f"{dept['id']}: 입문 명령이 유효하지 않습니다")
        commands.append(f"rhwp {command} --help")
    current = manifest.get("awsLevel")
    cur_rung = next((r for r in org["careerLadder"] if r["aws"] == current), None)
    promote = next_rung(org, current)
    # 직급을 신고하지 않았으면 지원자 — 첫 승진(AW-L1 영수증)으로 신입이 된다.
    current_level = cur_rung["level"] if cur_rung else "지원자"

    assignment = {
        "kind": "agentAssignment", "schemaVersion": "1.0",
        "agent": manifest.get("agent", "익명-에이전트"),
        "department": {"id": dept["id"], "name": dept["name"], "mission": dept["mission"]},
        "currentLevel": current_level,
        # 1.0 응답을 읽는 호출자를 위해 종료된 과제와 프로필의 키를 유지한다.
        "startTask": None,
        "profile": None,
        "guide": guide,
        "commands": commands,
        "promotion": None,
    }
    if promote:
        assignment["promotion"] = {
            "toLevel": promote["level"], "toAws": promote["aws"],
            "when": promote["promoteWhen"],
        }
    return assignment


def render(a: dict) -> str:
    lines = [
        f"┌─ 배치 결과 — {a['agent']}",
        f"│  부서: {a['department']['name']} ({a['department']['id']})",
        f"│  사명: {a['department']['mission']}",
        f"│  직급: {a['currentLevel']}",
        f"│  안내서: {a['guide']}",
    ]
    for c in a.get("commands", []):
        lines.append(f"│    $ {c}")
    if a.get("promotion"):
        p = a["promotion"]
        lines.append(f"│  다음 승진: {p['toLevel']} ({p['toAws']}) — {p['when']}")
    lines.append("└─ 시스템이 자동으로 배치했다. 준거는 검증 사다리다.")
    return "\n".join(lines)


def main() -> int:
    ap = argparse.ArgumentParser(description="에이전트 자동 배치기 (#4720)")
    ap.add_argument("--manifest", help="접수 이력서 JSON 파일")
    ap.add_argument("--agent", help="이름(이력서 대신 인라인)")
    ap.add_argument("--department", help="목표 부서 id (또는 any)")
    ap.add_argument("--aws-level", help="현재 AWS 직급 (예: AW-L1)")
    ap.add_argument("--json", action="store_true", help="결과를 JSON 으로")
    a = ap.parse_args()

    if a.manifest:
        manifest = json.loads(Path(a.manifest).read_text(encoding="utf-8"))
    elif not sys.stdin.isatty():
        raw = sys.stdin.read().strip()
        manifest = json.loads(raw) if raw else {}
    else:
        manifest = {}
    if a.agent:
        manifest["agent"] = a.agent
    if a.department is not None:
        manifest["targetDepartment"] = a.department
    if a.aws_level:
        manifest["awsLevel"] = a.aws_level

    try:
        assignment = dispatch(manifest)
    except ValueError as error:
        ap.error(str(error))
    if a.json:
        sys.stdout.write(json.dumps(assignment, ensure_ascii=False, indent=2) + "\n")
    else:
        print(render(assignment))
    return 0


if __name__ == "__main__":
    for stream in (sys.stdout, sys.stderr):
        try:
            stream.reconfigure(encoding="utf-8", errors="replace")  # type: ignore[attr-defined]
        except Exception:
            pass
    sys.exit(main())
