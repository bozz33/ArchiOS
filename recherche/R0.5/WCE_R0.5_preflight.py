#!/usr/bin/env python3
"""R0.5 research prototype. Metadata only; never extract, install or execute."""
import argparse
import json
import stat
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path
from xml.etree import ElementTree as ET

LIMIT = 1024 * 1024
MAX_ARCHIVE = 512 * 1024 * 1024
MAX_ENTRIES = 20_000
F = "{http://schemas.microsoft.com/appx/manifest/foundation/windows10}"
U10 = "{http://schemas.microsoft.com/appx/manifest/uap/windows10/10}"


class Invalid(ValueError):
    pass


def bounded_read(file, limit=LIMIT):
    data = file.read(limit + 1)
    if len(data) > limit:
        raise Invalid("metadata exceeds size limit")
    return data


def nonempty(value):
    return isinstance(value, str) and bool(value.strip())


def result(kind, **fields):
    return dict(kind=kind, execution="not_tested", installation_authorized=False,
                **fields)


def parse_xml(data):
    # Prototype accepts UTF-8 only, including UTF-8 BOM. No DTD entities.
    decoded = data.decode("utf-8-sig")
    if "\x00" in decoded or "<!DOCTYPE" in decoded.upper() or "<!ENTITY" in decoded.upper():
        raise Invalid("unsupported encoding or DTD/entity")
    try:
        return ET.fromstring(decoded)
    except ET.ParseError as e:
        raise Invalid("invalid manifest") from e


def inspect_package(path):
    if path.stat().st_size > MAX_ARCHIVE:
        raise Invalid("archive too large for prototype")
    with zipfile.ZipFile(path) as z:
        entries = z.infolist()
        if len(entries) > MAX_ENTRIES:
            raise Invalid("too many entries")
        names = set()
        manifests = []
        for e in entries:
            name = e.orig_filename
            parts = name.rstrip("/").split("/")
            if (not name or "\\" in name or ":" in name
                    or "\x00" in name or any(p in ("", ".", "..") for p in parts)
                    or any(p.endswith((" ", ".")) for p in parts)):
                raise Invalid("unsafe archive path")
            key = name.rstrip("/").casefold()
            if key in names:
                raise Invalid("duplicate archive path")
            names.add(key)
            if stat.S_ISLNK(e.external_attr >> 16):
                raise Invalid("symlink entry")
            if e.flag_bits & 1:
                raise Invalid("encrypted archive unsupported")
            if key == "appxmanifest.xml":
                manifests.append(e)
        if len(manifests) != 1:
            raise Invalid("expected one root AppxManifest.xml; bundles unsupported")
        entry = manifests[0]
        if entry.file_size > LIMIT:
            raise Invalid("manifest too large")
        with z.open(entry) as f:
            root = parse_xml(bounded_read(f))
        signature_present = "appxsignature.p7x" in names
    if root.tag != F + "Package":
        raise Invalid("unsupported package namespace")
    identities = root.findall(F + "Identity")
    if len(identities) != 1:
        raise Invalid("missing or ambiguous Identity")
    identity = {k: identities[0].get(k) for k in
                ("Name", "Publisher", "Version", "ProcessorArchitecture")}
    if not all(nonempty(identity[k]) for k in ("Name", "Publisher", "Version")):
        raise Invalid("incomplete Identity")
    apps = []
    for a in root.findall(F + "Applications/" + F + "Application"):
        trust = a.get(U10 + "TrustLevel")
        behavior = a.get(U10 + "RuntimeBehavior")
        entrypoint = a.get("EntryPoint")
        # Signal only; no schema validation or privilege grant.
        if trust == "appContainer" and entrypoint == "Windows.FullTrustApplication":
            route = "conflicting_declarations_review"
        elif trust == "appContainer":
            route = "appcontainer_declared"
        elif trust == "mediumIL" or entrypoint == "Windows.FullTrustApplication":
            route = "desktop_full_trust_declared"
        elif behavior == "windowsApp":
            route = "windows_app_declared"
        else:
            route = "unknown_review"
        apps.append(dict(id=a.get("Id"), executable=a.get("Executable"),
                         trust=trust, behavior=behavior, entrypoint=entrypoint,
                         route=route))
    dependencies = [dict(x.attrib) for x in root.findall(F + "Dependencies/" + F + "PackageDependency")]
    return result("msix_metadata", identity=identity, applications=apps,
                  package_dependencies=dependencies,
                  signature_present=signature_present, signature_verified=False,
                  package_identity_required=True, route="package_runtime_qualification")


def unique_object(pairs):
    obj = {}
    for k, v in pairs:
        if k in obj:
            raise Invalid("duplicate JSON key")
        obj[k] = v
    return obj


def reject_constant(value):
    raise Invalid("invalid JSON constant: " + value)


def inspect_runtimeconfig(path):
    with path.open("rb") as f:
        doc = json.loads(bounded_read(f).decode("utf-8-sig"),
                         object_pairs_hook=unique_object, parse_constant=reject_constant)
    if not isinstance(doc, dict) or not isinstance(doc.get("runtimeOptions"), dict):
        raise Invalid("runtimeOptions must be object")
    opts = doc["runtimeOptions"]
    tfm = opts.get("tfm")
    if tfm is not None and not nonempty(tfm):
        raise Invalid("invalid tfm")
    references = []
    for key in ("framework", "frameworks", "includedFrameworks"):
        if key not in opts:
            continue
        value = opts[key]
        if key == "framework":
            value = [value]
        if not isinstance(value, list):
            raise Invalid("invalid runtime framework list")
        for item in value:
            if not isinstance(item, dict) or not all(nonempty(item.get(k)) for k in ("name", "version")):
                raise Invalid("invalid framework reference")
            references.append(dict(name=item["name"], version=item["version"], source=key))
    windows_signal = (any(x["name"] == "Microsoft.WindowsDesktop.App" for x in references)
                      or bool(tfm and "-windows" in tfm.lower()))
    external = any(x["source"] != "includedFrameworks" for x in references)
    included = any(x["source"] == "includedFrameworks" for x in references)
    deployment = ("mixed_review" if external and included else
                  "framework_dependent_declared" if external else
                  "included_frameworks_declared" if included else "unknown")
    return result("dotnet_runtimeconfig", tfm=tfm, frameworks=references, deployment=deployment,
                  windows_desktop_signal=windows_signal,
                  route="windows_runtime_qualification" if windows_signal else "runtime_and_os_review")


def inspect(path):
    if not path.is_file():
        raise Invalid("expected regular file")
    suffix = path.suffix.lower()
    if suffix in (".msix", ".appx"):
        return inspect_package(path)
    if path.name.lower().endswith(".runtimeconfig.json"):
        return inspect_runtimeconfig(path)
    return result("unknown", route="manual_review")


MANIFEST = f'''<Package xmlns="{F[1:-1]}" xmlns:uap10="{U10[1:-1]}">
<Identity Name="WCE.Synthetic" Publisher="CN=LocalTest" Version="1.0.0.0" ProcessorArchitecture="x64"/>
<Dependencies><PackageDependency Name="Synthetic.Framework" MinVersion="1.0.0.0"/></Dependencies>
<Applications><Application Id="Test" Executable="Test.exe" EntryPoint="Windows.FullTrustApplication"
uap10:TrustLevel="mediumIL" uap10:RuntimeBehavior="packagedClassicApp"/></Applications>
</Package>'''


class Tests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.dir = Path(self.tmp.name)

    def package(self, manifest=MANIFEST, extra=(), include_manifest=True):
        path = self.dir / "fixture.msix"
        with zipfile.ZipFile(path, "w", compression=zipfile.ZIP_DEFLATED) as z:
            if include_manifest:
                z.writestr("AppxManifest.xml", manifest)
            for name, data in extra:
                z.writestr(name, data)
        return path

    def runtime(self, obj):
        path = self.dir / "fixture.runtimeconfig.json"
        path.write_text(json.dumps(obj), encoding="utf-8")
        return path

    def test_desktop(self):
        r = inspect(self.package())
        self.assertEqual(r["applications"][0]["route"], "desktop_full_trust_declared")
        self.assertEqual(r["package_dependencies"][0]["Name"], "Synthetic.Framework")
        self.assertFalse(r["installation_authorized"])

    def test_appcontainer(self):
        r = inspect(self.package(MANIFEST.replace("mediumIL", "appContainer")
                                 .replace("Windows.FullTrustApplication", "Synthetic.App")
                                 .replace("packagedClassicApp", "windowsApp")))
        self.assertEqual(r["applications"][0]["route"], "appcontainer_declared")

    def test_conflicting_trust(self):
        r = inspect(self.package(MANIFEST.replace("mediumIL", "appContainer")))
        self.assertEqual(r["applications"][0]["route"], "conflicting_declarations_review")

    def test_signature_not_verified(self):
        r = inspect(self.package(extra=[("AppxSignature.p7x", b"fake")]))
        self.assertTrue(r["signature_present"])
        self.assertFalse(r["signature_verified"])

    def test_traversal(self):
        with self.assertRaises(Invalid):
            inspect(self.package(extra=[("../outside", b"bad")]))

    def test_windows_absolute(self):
        with self.assertRaises(Invalid):
            inspect(self.package(extra=[("C:/outside", b"bad")]))

    def test_duplicate_case(self):
        with self.assertRaises(Invalid):
            inspect(self.package(extra=[("APPXMANIFEST.XML", MANIFEST)]))

    def test_missing_manifest(self):
        with self.assertRaises(Invalid):
            inspect(self.package(include_manifest=False))

    def test_dtd(self):
        with self.assertRaises(Invalid):
            inspect(self.package("<!DOCTYPE Package [<!ENTITY x 'abc'>]>" + MANIFEST))

    def test_oversize(self):
        with self.assertRaises(Invalid):
            inspect(self.package(b" " * (LIMIT + 1)))

    def test_missing_identity(self):
        with self.assertRaises(Invalid):
            inspect(self.package(MANIFEST.replace('Name="WCE.Synthetic"', 'Name=""')))

    def test_invalid_xml(self):
        with self.assertRaises(Invalid):
            inspect(self.package("<Package>"))

    def test_windows_runtime(self):
        r = inspect(self.runtime({"runtimeOptions": {"tfm": "net8.0",
             "frameworks": [{"name": "Microsoft.NETCore.App", "version": "8.0.0"},
                            {"name": "Microsoft.WindowsDesktop.App", "version": "8.0.0"}]}}))
        self.assertTrue(r["windows_desktop_signal"])
        self.assertEqual(r["deployment"], "framework_dependent_declared")

    def test_core_not_native_proof(self):
        r = inspect(self.runtime({"runtimeOptions": {"framework":
                    {"name": "Microsoft.NETCore.App", "version": "8.0.0"}}}))
        self.assertEqual(r["route"], "runtime_and_os_review")
        self.assertEqual(r["execution"], "not_tested")

    def test_included(self):
        r = inspect(self.runtime({"runtimeOptions": {"includedFrameworks":
                    [{"name": "Microsoft.NETCore.App", "version": "8.0.0"}]}}))
        self.assertEqual(r["deployment"], "included_frameworks_declared")

    def test_invalid_framework(self):
        with self.assertRaises(Invalid):
            inspect(self.runtime({"runtimeOptions": {"framework": {"name": "foo"}}}))

    def test_duplicate_json(self):
        path = self.dir / "dupe.runtimeconfig.json"
        path.write_text('{"runtimeOptions":{},"runtimeOptions":{}}')
        with self.assertRaises(Invalid):
            inspect(path)

    def test_runtime_tfm_windows(self):
        r = inspect(self.runtime({"runtimeOptions": {"tfm": "net8.0-windows"}}))
        self.assertTrue(r["windows_desktop_signal"])
        self.assertEqual(r["execution"], "not_tested")

    def test_unknown(self):
        path = self.dir / "unknown.exe"
        path.write_bytes(b"not a PE")
        self.assertEqual(inspect(path)["route"], "manual_review")

    def test_no_launch_or_install(self):
        r = inspect(self.package(extra=[("Test.exe", b"not executable")]))
        self.assertFalse(r["installation_authorized"])
        self.assertEqual(r["execution"], "not_tested")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("file", nargs="?", type=Path)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        suite = unittest.defaultTestLoader.loadTestsFromTestCase(Tests)
        return 0 if unittest.TextTestRunner(verbosity=2).run(suite).wasSuccessful() else 1
    if args.file is None:
        parser.error("provide file or --self-test")
    try:
        print(json.dumps(inspect(args.file), ensure_ascii=True, indent=2))
        return 0
    except (Invalid, OSError, RuntimeError, UnicodeError, json.JSONDecodeError,
            zipfile.BadZipFile, NotImplementedError, RecursionError) as e:
        print(json.dumps(result("rejected", error=str(e))), file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
