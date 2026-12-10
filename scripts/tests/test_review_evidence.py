"""Review excerpts must distinguish missing evidence from a measured zero."""
import json
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from review_evidence import review_facts


class ReviewEvidenceTests(unittest.TestCase):
    def test_absent_evidence_and_pending_check(self):
        result = review_facts({"statusCheckRollup": [
            {"name": "Build & Test", "status": "IN_PROGRESS", "conclusion": ""},
            {"context": "CI Impact Policy", "state": "PENDING", "targetUrl": "url"}]}, [], [])
        self.assertEqual([c["state"] for c in result["checks"]], ["IN_PROGRESS", "PENDING"])
        self.assertEqual(result["checks"][1]["url"], "url")
        for key in ("head", "base", "nextest", "visual_sweep"):
            self.assertIsNone(result[key])

    def test_summary_per_attempt_and_partial_sweep(self):
        with tempfile.TemporaryDirectory() as directory:
            log = Path(directory) / "nextest.log"
            log.write_text("Summary [ 1.0s] 1 test run: 1 failed, 0 skipped\n"
                           "Summary [ 1.1s] 1 test run: 1 passed\n", encoding="utf-8")
            manifest = log.with_name("silhouette_manifest.json")
            manifest.write_text(json.dumps({"completed_pages": [2], "missing_pages": [],
                                "pr_review_gate": {"document_page_counts": {"rhwp": 383, "pdf": 383}}}))
            facts = review_facts({}, [log], [manifest])
            attempts = facts["nextest"][0]["summaries"]
            self.assertEqual([(s["run"], s["skipped"]) for s in attempts], [(1, 0), (1, None)])
            self.assertIn("failed", attempts[0]["summary"])
            sweep = facts["visual_sweep"][0]
            self.assertEqual(sweep["document_page_counts"]["pdf"], 383)
            self.assertEqual(sweep["completed_page_count"], 1)
            self.assertEqual(sweep["missing_requested_pages"], [])
            self.assertIsNone(sweep["run_state"])
