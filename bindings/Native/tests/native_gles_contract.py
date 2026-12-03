#!/usr/bin/env python3
"""Actual EGL GLES3/FBO0 replay; verification readbacks are host operations.

Runs without Qt or a window server. A software EGL driver exercises the GPU API
contract, but does not establish physical hardware acceleration or Android's
window-Surface lifecycle. No source/library capability is mocked here.
"""

import argparse
from concurrent.futures import ThreadPoolExecutor
import ctypes as C
import ctypes.util
import json
from pathlib import Path

from native_gl_contract import accepted, configure, corrupt_image, export, rejected
from native_gl import NativeGlPresenter
from native_worker import NativeWorker


class EglPbuffer:
    def __init__(self, width=96, height=96):
        self.width, self.height = width, height
        self.display = self.surface = self.context = None
        self.readbacks = 0
        self.egl = C.CDLL(C.util.find_library("EGL") or "libEGL.so.1")
        self.gles = C.CDLL(C.util.find_library("GLESv2") or "libGLESv2.so.2")
        signatures = {
            "eglGetDisplay": (C.c_void_p, [C.c_void_p]),
            "eglInitialize": (C.c_uint, [C.c_void_p, C.POINTER(C.c_int), C.POINTER(C.c_int)]),
            "eglBindAPI": (C.c_uint, [C.c_uint]),
            "eglChooseConfig": (C.c_uint, [C.c_void_p, C.POINTER(C.c_int), C.POINTER(C.c_void_p), C.c_int, C.POINTER(C.c_int)]),
            "eglGetConfigAttrib": (C.c_uint, [C.c_void_p, C.c_void_p, C.c_int, C.POINTER(C.c_int)]),
            "eglCreatePbufferSurface": (C.c_void_p, [C.c_void_p, C.c_void_p, C.POINTER(C.c_int)]),
            "eglCreateContext": (C.c_void_p, [C.c_void_p, C.c_void_p, C.c_void_p, C.POINTER(C.c_int)]),
            "eglMakeCurrent": (C.c_uint, [C.c_void_p, C.c_void_p, C.c_void_p, C.c_void_p]),
            "eglGetCurrentContext": (C.c_void_p, []),
            "eglDestroyContext": (C.c_uint, [C.c_void_p, C.c_void_p]),
            "eglDestroySurface": (C.c_uint, [C.c_void_p, C.c_void_p]),
            "eglTerminate": (C.c_uint, [C.c_void_p]),
            "eglGetProcAddress": (C.c_void_p, [C.c_char_p]),
        }
        for name, (result, args) in signatures.items():
            function = getattr(self.egl, name)
            function.restype, function.argtypes = result, args
        try:
            platform_address = self.egl.eglGetProcAddress(b"eglGetPlatformDisplayEXT")
            if platform_address:
                platform = C.CFUNCTYPE(C.c_void_p, C.c_uint, C.c_void_p, C.c_void_p)(platform_address)
                self.display = platform(0x31DD, None, None)  # EGL_PLATFORM_SURFACELESS_MESA
            if not self.display:
                self.display = self.egl.eglGetDisplay(None)
            major, minor = C.c_int(), C.c_int()
            assert self.display and self.egl.eglInitialize(self.display, C.byref(major), C.byref(minor)), "EGL display initialization failed"
            assert self.egl.eglBindAPI(0x30A0), "EGL_OPENGL_ES_API unavailable"
            attributes = (C.c_int * 17)(
                0x3024, 8, 0x3023, 8, 0x3022, 8, 0x3021, 8,
                0x3026, 8, 0x3033, 1, 0x3040, 0x40, 0x3031, 0, 0x3038)
            config, count = C.c_void_p(), C.c_int()
            assert self.egl.eglChooseConfig(self.display, attributes, C.byref(config), 1, C.byref(count)) and count.value == 1, "GLES3 RGBA8 pbuffer configuration unavailable"
            for attribute in (0x3024, 0x3023, 0x3022, 0x3021):
                bits = C.c_int()
                assert self.egl.eglGetConfigAttrib(self.display, config, attribute, C.byref(bits))
                assert bits.value == 8, "The Native rgba8 target requires actual RGBA8 attachments"
            stencil = C.c_int()
            assert self.egl.eglGetConfigAttrib(self.display, config, 0x3026, C.byref(stencil))
            self.stencil_bits = stencil.value
            assert self.stencil_bits in (0, 8)
            pbuffer_attributes = (C.c_int * 5)(0x3057, width, 0x3056, height, 0x3038)
            self.surface = self.egl.eglCreatePbufferSurface(self.display, config, pbuffer_attributes)
            context_attributes = (C.c_int * 3)(0x3098, 3, 0x3038)
            self.context = self.egl.eglCreateContext(self.display, config, None, context_attributes)
            assert self.surface and self.context and self.make_current(), "GLES3 pbuffer context unavailable"
            self.get_string = self.function(b"glGetString", C.c_char_p, C.c_uint)
            self.version = self.get_string(0x1F02).decode()
            assert self.version.startswith("OpenGL ES 3."), self.version
            self.clear_color = self.function(b"glClearColor", None, C.c_float, C.c_float, C.c_float, C.c_float)
            self.clear = self.function(b"glClear", None, C.c_uint)
            self.bind_framebuffer = self.function(b"glBindFramebuffer", None, C.c_uint, C.c_uint)
            self.read_pixels = self.function(b"glReadPixels", None, C.c_int, C.c_int, C.c_int, C.c_int, C.c_uint, C.c_uint, C.c_void_p)
            self.get_error = self.function(b"glGetError", C.c_uint)
        except BaseException:
            self.close()
            raise

    def proc(self, name):
        assert name.startswith(b"gl"), "Skia requested a non-GL procedure"
        address = self.egl.eglGetProcAddress(name)
        if not address:
            function = getattr(self.gles, name.decode(), None)
            address = C.cast(function, C.c_void_p).value if function else None
        return address

    def function(self, name, result, *arguments):
        address = self.proc(name)
        assert address, name
        return C.CFUNCTYPE(result, *arguments)(address)

    def make_current(self):
        return self.egl.eglMakeCurrent(self.display, self.surface, self.surface, self.context)

    def done_current(self):
        assert self.egl.eglMakeCurrent(self.display, None, None, None)

    def current(self, identity):
        return identity == 1 and self.egl.eglGetCurrentContext() == self.context

    def pixels(self):
        self.bind_framebuffer(0x8D40, 0)
        pixels = (C.c_uint8 * (self.width * self.height * 4))()
        self.read_pixels(0, 0, self.width, self.height, 0x1908, 0x1401, pixels)
        assert self.get_error() == 0, "host verification readback failed"
        self.readbacks += 1
        return bytes(pixels)

    def close(self):
        if self.display:
            self.egl.eglMakeCurrent(self.display, None, None, None)
            if self.context:
                self.egl.eglDestroyContext(self.display, self.context)
            if self.surface:
                self.egl.eglDestroySurface(self.display, self.surface)
            self.egl.eglTerminate(self.display)
            self.display = self.context = self.surface = None


def contract(library, document, egl):
    with NativeWorker(library) as worker:
        assert worker.host.call("capabilities")["gpuGl"]["available"]
        initial = worker.host.presentation_request(op="stats")["stats"]
        opened = worker.wait(worker.open_bytes(document))
        assert opened["ok"], opened
        info = opened["info"]
        stamp = configure(worker, info)
        snapshot = export(worker, info)
        presenter = NativeGlPresenter(worker.host, 1, 1, egl.proc, egl.current)
        bad_snapshot = None
        target = {"contextId": 1, "deviceGeneration": 1, "fbo": 0,
                  "width": egl.width, "height": egl.height, "format": "rgba8",
                  "origin": "bottomLeft", "sampleCount": 0, "stencilBits": egl.stencil_bits}
        placements = [{"snapshot": snapshot, "scale": 0.08, "originX": 8,
                       "originY": 4, "backgroundColor": 0xffffff}]
        try:
            egl.clear_color(1, 0, 1, 1)
            egl.clear(0x00004000)
            sentinel = egl.pixels()
            frame = presenter.render(stamp, target, placements)["frame"]
            valid = egl.pixels()
            assert valid != sentinel, "GPU snapshot did not reach the GLES default framebuffer"
            assert frame["backend"] == "openGlGanesh" and frame["target"] == target, frame
            assert frame["wholeFrameReadbacks"] == frame["wholeFrameCpuUploads"] == 0, frame
            assert frame["stride"] is None and frame["stamp"] == stamp
            presenter.render(stamp, target, placements)
            assert egl.pixels() == valid, "identical GLES replay changed pixels"
            before = presenter.info()["framesSubmitted"]
            rejected(lambda: presenter.render(dict(stamp, viewGeneration=2), target, placements), "staleFrame")
            assert egl.pixels() == valid and presenter.info()["framesSubmitted"] == before
            with ThreadPoolExecutor(max_workers=1) as other:
                other.submit(rejected, presenter.info).result(timeout=20)
            egl.done_current()
            rejected(presenter.release, "contextNotCurrent")
            rejected(lambda: presenter.render(stamp, target, placements), "contextNotCurrent")
            assert egl.make_current()
            stamp = configure(worker, info, view=2)
            presenter.render(stamp, target, placements)
            valid = egl.pixels()
            replacement = {"documentId": info["documentId"], "revision": info["revision"]}
            opened = worker.wait(worker.open_bytes(corrupt_image(document), replace=replacement))
            assert opened["ok"], opened
            stamp = configure(worker, opened["info"], view=3)
            bad_snapshot = export(worker, opened["info"])
            rejected(lambda: presenter.render(stamp, target, [dict(placements[0], snapshot=bad_snapshot)]), "documentError")
            assert egl.pixels() == valid, "strict replay failure modified the GLES target"
            state = presenter.info()
            assert state["wholeFrameReadbacks"] == 0, state
            final = worker.host.presentation_request(op="stats")["stats"]
            for key in ("frameHandles", "retainedFrames", "frameBytes", "leases"):
                assert final[key] == initial[key], (key, initial, final)
            presenter.release()
            print(json.dumps({"result": "PASS", "api": egl.version, "device": state["device"],
                              "wholeFrameReadbacks": 0, "wholeFrameCpuUploads": 0,
                              "hostVerificationReadbacks": egl.readbacks}))
        finally:
            if not presenter._closed:
                if egl.make_current():
                    presenter.release()
                else:
                    presenter.abandon()
            if bad_snapshot is not None:
                worker.host.presentation_request(op="snapshotRelease", snapshot=bad_snapshot)
            worker.host.presentation_request(op="snapshotRelease", snapshot=snapshot)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("library", type=Path, nargs="?")
    parser.add_argument("--probe-only", action="store_true", help="validate EGL setup without Native replay")
    parser.add_argument("--document", type=Path, default=Path(__file__).resolve().parents[3]
                        / "tests/fixtures/pr8061_cell_picture_layer/bordered-page-picture.hwpx")
    args = parser.parse_args()
    if not args.library and not args.probe_only:
        parser.error("a built native-skia-gl library is required")
    egl = EglPbuffer()
    try:
        if args.probe_only:
            print(json.dumps({"eglProbe": "PASS", "api": egl.version, "nativeReplay": "not run"}))
        else:
            contract(args.library, args.document.read_bytes(), egl)
    finally:
        egl.close()


if __name__ == "__main__":
    main()
