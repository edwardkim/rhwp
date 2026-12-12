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


def probe(library, document):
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

        opened = wait(worker.open_bytes(data))
        info = opened["info"]
        del data
        report["openMs"] = (time.perf_counter_ns() - started) / 1e6
        if "openTimingsUs" in opened:
            report["openTimingsUs"] = opened["openTimingsUs"]
        count = report["pageCount"] = info["pageCount"]
        if count < 1:
            raise ValueError("opened document has no pages")
        target = {key: info[key] for key in ("documentId", "revision")}

        def command(op, **args):
            return wait(worker.submit({"op": op, "target": target, **args}))

        pages = sorted({page for page in (0, count // 2, 255, 256, count - 1) if page < count})
        cache_bytes = 16 * 1024 * 1024
        command("setRasterCacheLimit", maxBytes=cache_bytes)
        first_hashes = {}
        for visit in (1, 2):
            for page in pages:
                begin = time.perf_counter_ns()
                size = command("pageSize", page=page)["size"]
                region = {"x": 0, "y": 0, "width": min(512, size["width"]),
                          "height": min(512, size["height"])}
                frame = command("renderTiledRegion", page=page, scale=1, region=region,
                                fontGeneration=info["fontGeneration"])
                pixels = worker.copy_buffer(frame)
                delivered = time.perf_counter_ns()
                if not report["frames"]:
                    report["openToFirstTileMs"] = (delivered - started) / 1e6
                width, height = math.ceil(region["width"]), math.ceil(region["height"])
                if (frame["documentId"] != target["documentId"] or frame["revision"] != target["revision"]
                        or frame["fontGeneration"] != info["fontGeneration"]):
                    raise ValueError(f"stale frame on page {page + 1}")
                if frame["pixelFormat"] != "rgba8Premultiplied" or frame["colorSpace"] != "srgb":
                    raise ValueError(f"unexpected RGBA format on page {page + 1}")
                if ((frame["originX"], frame["originY"], frame["width"], frame["height"],
                     frame["stride"], len(pixels)) != (0, 0, width, height, width * 4, width * height * 4)):
                    raise ValueError(f"unexpected RGBA window on page {page + 1}")
                pixel_hash = hashlib.sha256(pixels).hexdigest()
                if first_hashes.setdefault(page, pixel_hash) != pixel_hash:
                    raise ValueError(f"revisiting page {page + 1} changed its pixels")
                report["frames"].append({"visit": visit, "page": page + 1, "width": width,
                                         "height": height, "sha256": pixel_hash,
                                         "requestToCopyMs": (delivered - begin) / 1e6})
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
        command("closeDocument")
    report["processPeakRssBytes"] = peak_rss_bytes()
    report["workerReleased"] = True
    return report


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--library", required=True, type=Path)
    parser.add_argument("document", type=Path)
    args = parser.parse_args()
    print(json.dumps(probe(args.library, args.document), indent=2))
