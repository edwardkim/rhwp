"""Emit two instrumented source files for a disposable build of the current checkout."""
from pathlib import Path
import re
import sys

out = Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
src = Path("src/renderer/skia")
cache = (src / "cache.rs").read_text()
renderer = (src / "renderer.rs").read_text()
# Count nested calls (e.g. byte_key -> debug_key) once, including early returns.
methods = ("debug_key", "byte_key", "resource_identity", "key")
if "struct ReplayKeys" in cache:
    methods += ("glyph",)
for name in methods:
    cache, count = re.subn(
        rf"(fn {name}\([^\n]*\{{)",
        r"\1" + "\n    let _timer = ProbeTimer::enter();",
        cache,
    )
    if count != 1:
        raise RuntimeError(f"{name} matched {count} times")
cache += r"""
thread_local! {
    static KEY_NANOS: std::cell::Cell<u128> = const { std::cell::Cell::new(0) };
    static RECORDING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
struct ProbeTimer(Option<std::time::Instant>);
impl ProbeTimer {
    fn enter() -> Self {
        Self((!RECORDING.replace(true)).then(std::time::Instant::now))
    }
}
impl Drop for ProbeTimer {
    fn drop(&mut self) {
        if let Some(start) = self.0 {
            KEY_NANOS.set(KEY_NANOS.get() + start.elapsed().as_nanos());
            RECORDING.set(false);
        }
    }
}
pub(super) fn probe_nanos() -> u128 { KEY_NANOS.replace(0) }
"""
for anchor, code in [
    ("let viewport_culling = self.viewport_culling && !strict_resource_failures;",
     "super::cache::probe_nanos();"),
    ("let setup_time = setup_start.elapsed();",
     "let setup_keys = super::cache::probe_nanos();"),
    ("let replay_time = replay_start.elapsed();", r"""
        let draw_keys = super::cache::probe_nanos();
        println!("{}\t{}\t{}\t{}", setup_keys + draw_keys,
            replay_time.as_nanos().saturating_sub(draw_keys),
            setup_time.as_nanos(), replay_time.as_nanos());"""),
]:
    if renderer.count(anchor) != 1:
        raise RuntimeError(anchor)
    renderer = renderer.replace(anchor, anchor + "\n        " + code)
(out / "cache.rs").write_text(cache)
(out / "renderer.rs").write_text(renderer)
