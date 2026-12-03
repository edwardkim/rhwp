"""Protect the six independently printed, zero-angle CONICAL fixtures."""

from pathlib import Path
import unittest

from measure_conical_print import measure


ROOT = Path(__file__).resolve().parents[1]


class ConicalPrintTest(unittest.TestCase):
    def test_print_colors_follow_direction_on_both_rings(self):
        pdf = ROOT / "pdf/issue536/conical-center-contract-2020.pdf"
        rows = measure(pdf, None)
        # In clockwise screen coordinates the upper and lower fans mirror each
        # other. The printed center itself is a convergence of all the wedges.
        colors = {
            0: (200, 204, 248), 45: (213, 216, 249), 90: (228, 230, 251),
            135: (241, 242, 253), 180: (255, 255, 255), 225: (241, 242, 253),
            270: (228, 230, 251), 315: (213, 216, 249),
        }
        inside = [set(colors)] * 3 + [{0, 45, 315}, {135, 180, 225}, {45, 90, 135}]
        for page, angles in enumerate(inside, start=1):
            samples = [(angle, radius, rgb) for _, p, angle, radius, _, _, rgb, _, _ in rows
                       if p == page and angle != "center"]
            radii = (60, 90) if page == 1 else (40, 60)
            self.assertCountEqual(((angle, radius) for angle, radius, _ in samples),
                                  [(angle, radius) for angle in angles for radius in radii])
            for angle, radius, rgb in samples:
                with self.subTest(page=page, angle=angle, radius=radius):
                    actual = bytes.fromhex(rgb[1:])
                    self.assertLessEqual(max(abs(a - b) for a, b in zip(actual, colors[angle])), 2)


if __name__ == "__main__":
    unittest.main()
