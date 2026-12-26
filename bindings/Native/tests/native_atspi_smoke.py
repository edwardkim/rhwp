#!/usr/bin/env python3
"""Reads the Qt reference window from another process through Linux AT-SPI.

Needs an X display, a D-Bus session with at-spi2-core, PySide6 for the window and
PyGObject with the Atspi 2.0 typelib for the reader. The two sides may use different
Python installations; pass the reader's with --atspi-python. Example:

  xvfb-run -a dbus-run-session -- .venv-qt/bin/python -B \
    bindings/Native/tests/native_atspi_smoke.py \
    --library /absolute/path/to/librhwp_native_ffi.so --atspi-python /usr/bin/python3
"""

import argparse
import faulthandler
import json
import os
from pathlib import Path
import subprocess
import sys
import time


ROOT = Path(__file__).resolve().parents[3]
FIXTURE = ROOT / "samples/issue5599_oracle/3191107_leave_request_form.hwpx"
LABEL = "생년월일"
CONTENT_NAME = "rhwp 문서 내용"


def utf16_length(text):
    """Qt reports AT-SPI text offsets and counts in UTF-16 units, not characters."""
    return len(text.encode("utf-16-le")) // 2


def read_document(pid):
    """Runs in the reader process; prints what an assistive technology receives."""
    import gi
    gi.require_version("Atspi", "2.0")
    from gi.repository import Atspi
    Atspi.init()

    def walk(node, depth=0):
        if node is None or depth > 12:
            return
        yield node
        for index in range(node.get_child_count()):
            yield from walk(node.get_child_at_index(index), depth + 1)

    def find():
        desktop = Atspi.get_desktop(0)
        for index in range(desktop.get_child_count()):
            application = desktop.get_child_at_index(index)
            if application is None or application.get_process_id() != pid:
                continue
            for node in walk(application):
                if node.get_name() == CONTENT_NAME:
                    return node
        return None

    deadline = time.monotonic() + 40
    text = ""
    while time.monotonic() < deadline:
        document = find()
        if document is not None:
            interfaces = document.get_interfaces()
            text_interface = document.get_text_iface()
            if text_interface is not None:
                text = Atspi.Text.get_text(text_interface, 0, -1)
                if LABEL in text:
                    break
        time.sleep(0.2)
    else:
        raise SystemExit(f"document text was not exposed: {text[:80]!r}")
    first = utf16_length(text[:text.index(LABEL)])
    strings = {
        name: Atspi.Text.get_string_at_offset(text_interface, first, granularity).content
        for name, granularity in (("character", Atspi.TextGranularity.CHAR),
                                  ("paragraph", Atspi.TextGranularity.PARAGRAPH))}
    # An unsupported interface used to crash the provider, so ask for each of them.
    unsupported = [name for name in ("action", "editable_text", "table", "value", "image")
                   if getattr(document, f"get_{name}_iface")() is not None]
    print(json.dumps({
        "interfaces": sorted(interfaces), "role": document.get_role_name(),
        "characters": Atspi.Text.get_character_count(text_interface),
        "text": text, "strings": strings, "unsupported": unsupported,
        "caret": Atspi.Text.get_caret_offset(text_interface),
        "nameAfterQueries": document.get_name(),
    }, ensure_ascii=False))


def run(library, atspi_python):
    os.environ.setdefault("QT_LINUX_ACCESSIBILITY_ALWAYS_ON", "1")
    faulthandler.enable()
    sys.path.insert(0, str(ROOT / "bindings/Native/examples"))
    from PySide6.QtCore import QElapsedTimer, QEventLoop, qVersion
    from PySide6.QtWidgets import QApplication
    from qt_native_host import NativeWindow

    app = QApplication([])
    if app.platformName() == "offscreen":
        raise SystemExit("the offscreen platform has no AT-SPI bridge; use xcb under Xvfb")
    window = NativeWindow(library, FIXTURE, None)
    window.show()

    def pump(done, seconds):
        clock = QElapsedTimer()
        clock.start()
        while not done():
            if clock.elapsed() > seconds * 1000:
                raise AssertionError(f"timed out after {seconds}s: {window.statusBar().currentMessage()}")
            app.processEvents(QEventLoop.ProcessEventsFlag.AllEvents, 20)

    def idle():
        return not window.actions and window.job is None and window.pending is None and not window.io_jobs

    pump(lambda: bool(window.frames) and window.semantic.snapshot is not None and idle(), 40)
    reader = subprocess.Popen([atspi_python, "-B", __file__, "--read-pid", str(os.getpid())],
                              stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    try:
        pump(lambda: reader.poll() is not None, 50)
    finally:
        if reader.poll() is None:
            reader.kill()
        output, errors = reader.communicate()
    assert reader.returncode == 0, errors
    result = json.loads(output)
    assert "Text" in result["interfaces"], result["interfaces"]
    assert result["unsupported"] == [], result["unsupported"]
    assert result["text"].count(LABEL) == 2, result["text"]
    assert result["characters"] == utf16_length(result["text"]), result["characters"]
    assert result["strings"]["character"] == LABEL[0], result["strings"]
    assert LABEL in result["strings"]["paragraph"], result["strings"]
    assert result["nameAfterQueries"] == CONTENT_NAME

    # The window must still answer input after the queries, then close by itself.
    frames = window.paint_count
    window.zoom_at(1.25)
    pump(lambda: window.paint_count > frames and bool(window.frames) and idle(), 30)
    window.close()
    pump(lambda: window.finished, 30)
    print(json.dumps({"qt": qVersion(), "platform": app.platformName(),
                      "interfaces": result["interfaces"], "characters": result["characters"],
                      "labels": 2, "closed": True}, ensure_ascii=False))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--library", type=Path)
    parser.add_argument("--atspi-python", default=sys.executable)
    parser.add_argument("--read-pid", type=int, help=argparse.SUPPRESS)
    arguments = parser.parse_args()
    if arguments.read_pid:
        read_document(arguments.read_pid)
    elif arguments.library:
        run(arguments.library, arguments.atspi_python)
    else:
        parser.error("--library is required")
