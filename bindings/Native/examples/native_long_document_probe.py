"""Measure repeated CPU Skia tile navigation through the native worker ABI."""

import argparse
import hashlib
import json
import math
from pathlib import Path
import platform
import sys
import time

from native_host import NativeCallError
from native_worker import NativeWorker


def peak_rss_bytes():
    # getrusage reports bytes on Darwin, KiB on Linux.
    if sys.platform not in ("linux", "darwin"):
        return None
    import resource
    peak = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss
    return peak if sys.platform == "darwin" else peak * 1024


def probe(library, document, *, viewport=False, all_pages=False):
    with document.open("rb") as source:
        data = source.read(128 * 1024 * 1024 + 1)
    if len(data) > 128 * 1024 * 1024:
        raise ValueError("document exceeds the native 128 MiB input limit")
    with library.open("rb") as source:
        digest = hashlib.sha256()
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(chunk)
    report = {"documentSha256": hashlib.sha256(data).hexdigest(), "librarySha256": digest.hexdigest(),
              "platform": platform.platform(), "frames": []}
    started = time.perf_counter_ns()
    with NativeWorker(library) as worker:
        def wait(request):
            result = worker.wait(request, timeout=120)
            if not result["ok"]:
                raise NativeCallError(result)
            return result

        opened = wait(worker.open_viewport_bytes(data) if viewport else worker.open_bytes(data))
        info = opened["info"]
        del data
        report["openMs"] = (time.perf_counter_ns() - started) / 1e6
        if "openTimingsUs" in opened:
            report["openTimingsUs"] = opened["openTimingsUs"]
        if info["pageCount"] < 1:
            raise ValueError("opened document has no pages")
        target = {key: info[key] for key in ("documentId", "revision")}

        def command(op, **args):
            return wait(worker.submit({"op": op, "target": target, **args}))

        cache_bytes = 16 * 1024 * 1024
        command("setRasterCacheLimit", maxBytes=cache_bytes)

        def read_frame(page, *, full=False):
            begin = time.perf_counter_ns()
            size = command("pageSize", page=page)["size"]
            region = {"x": 0, "y": 0, "width": size["width"], "height": size["height"]}
            if not full:
                region.update(width=min(512, size["width"]), height=min(512, size["height"]))
            frame = command("renderRegion" if full else "renderTiledRegion", page=page,
                            scale=1, region=region, fontGeneration=info["fontGeneration"])
            if frame.get("kind") == "skipped":
                if not info.get("pageCountComplete", True) and frame["reason"] == "staleFrame":
                    return None
                raise ValueError(f"unexpected skipped frame on page {page + 1}")
            pixels = worker.copy_buffer(frame)
            delivered = time.perf_counter_ns()
            if not full and "openToFirstTileMs" not in report:
                report["openToFirstTileMs"] = (delivered - started) / 1e6
            width, height = math.ceil(region["width"]), math.ceil(region["height"])
            if (frame["documentId"] != target["documentId"] or frame["revision"] != target["revision"]
                    or frame["fontGeneration"] != info["fontGeneration"]):
                raise ValueError(f"stale frame on page {page + 1}")
            if (info.get("pageCountComplete", True)
                    and frame.get("layoutGeneration") != info.get("layoutGeneration")):
                raise ValueError(f"stale layout on page {page + 1}")
            if frame["pixelFormat"] != "rgba8Premultiplied" or frame["colorSpace"] != "srgb":
                raise ValueError(f"unexpected RGBA format on page {page + 1}")
            if ((frame["originX"], frame["originY"], frame["width"], frame["height"],
                 frame["stride"], len(pixels)) != (0, 0, width, height, width * 4, width * height * 4)):
                raise ValueError(f"unexpected RGBA window on page {page + 1}")
            pixel_hash = hashlib.sha256(pixels).hexdigest()
            item = {"page": page + 1, "width": width, "height": height, "sha256": pixel_hash}
            if not full:
                item["requestToCopyMs"] = (delivered - begin) / 1e6
            return item

        if viewport:
            report["readyPagesAtOpen"] = info["pageCount"]
            report["completeAtOpen"] = info["pageCountComplete"]
            deadline = time.monotonic() + 600
            # A final total-page field can invalidate a queued preview between
            # rendering and receipt. Keep the first delivered tile separate.
            preview = read_frame(0)
            while not info["pageCountComplete"] or preview is None:
                if time.monotonic() >= deadline:
                    raise TimeoutError("viewport layout did not deliver a complete document")
                if preview is not None:
                    time.sleep(0.02)
                info = wait(worker.submit({"op": "info"}))["info"]
                if any(info[key] != value for key, value in target.items()):
                    raise ValueError("document changed during layout")
                if preview is None:
                    preview = read_frame(0)
            report["firstTile"] = preview
            report["observedCompleteMs"] = (time.perf_counter_ns() - started) / 1e6

        count = report["pageCount"] = info["pageCount"]
        pages = sorted({page for page in (0, count // 2, 255, 256, count - 1) if page < count})
        first_hashes = {}
        for visit in (1, 2):
            for page in pages:
                item = read_frame(page)
                if first_hashes.setdefault(page, item["sha256"]) != item["sha256"]:
                    raise ValueError(f"revisiting page {page + 1} changed its pixels")
                report["frames"].append({"visit": visit, **item})
            if visit == 1:
                report["cacheAfterFirstVisit"] = command("rasterCacheStats")["stats"]
        report["cacheBeforeTrim"] = command("rasterCacheStats")["stats"]
        first, second = report["cacheAfterFirstVisit"], report["cacheBeforeTrim"]
        report["revisitTileHits"] = second["tileHits"] - first["tileHits"]
        if "tileReplays" in first and "tileReplays" in second:
            report["revisitTileReplays"] = second["tileReplays"] - first["tileReplays"]
        if report["cacheBeforeTrim"]["retainedBytes"] > cache_bytes:
            raise ValueError("cache exceeded its configured byte limit")
        command("setRasterCacheLimit", maxBytes=0)
        report["cacheAfterTrim"] = command("rasterCacheStats")["stats"]
        if report["cacheAfterTrim"]["retainedBytes"] != 0:
            raise ValueError("cache retained raster bytes after trimming to zero")
        if all_pages:
            report["finalPages"] = [read_frame(page, full=True) for page in range(count)]
        command("closeDocument")
    report["processPeakRssBytes"] = peak_rss_bytes()
    report["workerReleased"] = True
    return report


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--library", required=True, type=Path)
    parser.add_argument("document", type=Path)
    parser.add_argument("--viewport", action="store_true", help="measure opt-in first-page opening")
    parser.add_argument("--all-pages", action="store_true", help="hash every complete page after navigation")
    args = parser.parse_args()
    result = probe(args.library, args.document, viewport=args.viewport, all_pages=args.all_pages)
    print(json.dumps(result, indent=2))
