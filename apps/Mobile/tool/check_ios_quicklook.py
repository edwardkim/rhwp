"""Check the built app's actual Files extensions, version and document registrations."""
import argparse
import plistlib
from pathlib import Path


def check_bundle(directory: Path) -> dict:
    with (directory / "Info.plist").open("rb") as file:
        info = plistlib.load(file)
    if not (directory / info["CFBundleExecutable"]).is_file():
        raise ValueError(f"missing executable in {directory}")
    return info


def check(app: Path) -> None:
    host = check_bundle(app)
    supported = {kind for doc in host["CFBundleDocumentTypes"] for kind in doc["LSItemContentTypes"]}
    for name in ("Preview", "Thumbnail"):
        path = app / "PlugIns" / f"Rhwp{name}.appex"
        info = check_bundle(path)
        extension = info["NSExtension"]
        registration = extension["NSExtensionAttributes"]
        expected = {
            "CFBundlePackageType": "XPC!",
            "CFBundleIdentifier": host["CFBundleIdentifier"] + "." + name.lower(),
            "CFBundleShortVersionString": host["CFBundleShortVersionString"],
            "CFBundleVersion": host["CFBundleVersion"],
        }
        if any(info.get(key) != value for key, value in expected.items()):
            raise ValueError(f"{name} bundle metadata does not match {app.name}")
        if (extension["NSExtensionPointIdentifier"] != "com.apple.quicklook." + name.lower()
                or extension["NSExtensionPrincipalClass"] != f"Rhwp{name}.{name}Provider"
                or set(registration["QLSupportedContentTypes"]) != supported
                or not {"kr.rhwp.hwp", "kr.rhwp.hwpx"} <= supported):
            raise ValueError(f"incorrect Quick Look registration in {path}")
        if name == "Preview" and registration.get("QLIsDataBasedPreview") is not True:
            raise ValueError("expected a data-based preview")
        print(f"{name}: {info['CFBundleIdentifier']}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path, help="path to the built Runner.app")
    check(parser.parse_args().app)
