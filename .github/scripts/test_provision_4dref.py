#!/usr/bin/env python3
"""Offline regression tests for the pinned 4dref consumer provisioner."""

import hashlib
import importlib.util
import io
import json
import os
from pathlib import Path
import sys
import tarfile
import tempfile
import unittest
from unittest.mock import patch


ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "4d-skills/skills/4dtools/scripts/provision_4dref.py"
sys.dont_write_bytecode = True
SPEC = importlib.util.spec_from_file_location("provision_4dref", SCRIPT)
provisioner = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(provisioner)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def fixture_release():
    binary = b"verified fixture executable"
    files = {
        "4dref": binary,
        "LICENSE": b"fixture license\n",
        "README.md": b"fixture readme\n",
        "docs/SUPPORT.md": b"fixture support\n",
        "manifest.json": json.dumps({
            "binary": "4dref",
            "binary_sha256": digest(binary),
            "data_snapshot": "2026-12-25",
            "name": "4dref",
            "source_revision": "c" * 40,
            "target": "universal-apple-darwin",
            "version": "1.1.0",
        }).encode(),
        "signing-evidence.json": json.dumps({
            "architectures": ["arm64", "x86_64"],
            "codesign": (
                "Authority=Developer ID Application: Test (Y69CWUC25B)\n"
                "TeamIdentifier=Y69CWUC25B"
            ),
            "notarized": True,
            "notarySubmission": {"status": "Accepted"},
            "signed": True,
        }).encode(),
    }
    archive_bytes = io.BytesIO()
    with tarfile.open(fileobj=archive_bytes, mode="w:xz") as archive:
        for name, content in files.items():
            item = tarfile.TarInfo(name)
            item.mode = 0o755 if name == "4dref" else 0o644
            item.size = len(content)
            archive.addfile(item, io.BytesIO(content))
    archive_bytes = archive_bytes.getvalue()
    sums = f"{digest(archive_bytes)}  4dref-macos-universal.tar.xz\n".encode()
    checksums_hash = digest(sums)
    archive_hash = digest(archive_bytes)
    package_files = {name: digest(content) for name, content in files.items()}
    manifest = {
        "schemaVersion": 1,
        "repository": "miyako/4dref",
        "tag": "v1.1.0",
        "version": "1.1.0",
        "sourceRevision": "c" * 40,
        "dataSnapshot": "2026-12-25",
        "referenceSource": {"commit": "b" * 40},
        "checksumAsset": "SHA256SUMS",
        "checksumSha256": checksums_hash,
        "platforms": {
            "macos-universal": {
                "system": "Darwin",
                "architectures": ["arm64", "x86_64"],
                "archive": "4dref-macos-universal.tar.xz",
                "archiveSha256": archive_hash,
                "binary": "4dref",
                "binarySha256": digest(binary),
                "target": "universal-apple-darwin",
                "teamIdentifier": "Y69CWUC25B",
                "authority": "Developer ID Application: Test (Y69CWUC25B)",
                "files": package_files,
            }
        },
    }
    archive_url = (
        "https://github.com/miyako/4dref/releases/download/"
        "v1.1.0/4dref-macos-universal.tar.xz"
    )
    sums_url = "https://github.com/miyako/4dref/releases/download/v1.1.0/SHA256SUMS"
    release = {
        "tag_name": "v1.1.0",
        "draft": False,
        "prerelease": False,
        "assets": [
            {
                "name": "4dref-macos-universal.tar.xz",
                "browser_download_url": archive_url,
                "digest": f"sha256:{archive_hash}",
            },
            {
                "name": "SHA256SUMS",
                "browser_download_url": sums_url,
                "digest": f"sha256:{checksums_hash}",
            },
        ],
    }
    return manifest, release, {
        "https://api.github.com/repos/miyako/4dref/releases/tags/v1.1.0":
            json.dumps(release).encode(),
        archive_url: archive_bytes,
        sums_url: sums,
    }


class Provision4drefTests(unittest.TestCase):
    def setUp(self):
        self.manifest, self.release, self.downloads = fixture_release()
        self.temporary = tempfile.TemporaryDirectory()
        self.root = Path(self.temporary.name)

    def tearDown(self):
        self.temporary.cleanup()

    def fetcher(self, url, destination):
        destination.write_bytes(self.downloads[url])

    def successful_commands(self, arguments):
        if arguments[1:3] == ["version", "--format"]:
            return json.dumps({
                "name": "4dref", "version": "1.1.0",
                "dataSnapshot": "2026-12-25", "references": ["form", "catalog"],
            })
        if arguments[1:3] == ["doctor", "--format"]:
            return json.dumps({
                "ok": True, "version": "1.1.0", "dataSnapshot": "2026-12-25",
                "checks": [{"required": True, "status": "ok"}],
            })
        if arguments[1] == "--help":
            return "doctor schema form catalog settings search compatibility calculate"
        self.fail(f"unexpected command: {arguments}")

    def provision(self, replace=False):
        with patch.object(provisioner.platform, "system", return_value="Darwin"), \
                patch.object(provisioner.platform, "machine", return_value="arm64"), \
                patch.object(provisioner, "run", side_effect=self.successful_commands), \
                patch.object(provisioner, "verify_platform_signature"):
            return provisioner.provision(
                self.root, self.manifest, replace=replace, fetcher=self.fetcher
            )

    def test_installs_verified_payload_and_provenance(self):
        destination = self.provision()
        self.assertEqual((destination / "4dref").read_bytes(), b"verified fixture executable")
        if os.name != "nt":
            self.assertTrue((destination / "4dref").stat().st_mode & 0o111)
        provenance = json.loads((destination / "release-provenance.json").read_text())
        self.assertEqual(provenance["tag"], "v1.1.0")
        self.assertEqual(
            provenance["archiveSha256"],
            self.manifest["platforms"]["macos-universal"]["archiveSha256"],
        )
        self.assertEqual((self.root / ".gitignore").read_text(), "/tools/4dref/\n")

    def test_archive_digest_mismatch_leaves_destination_absent(self):
        self.manifest["platforms"]["macos-universal"]["archiveSha256"] = "0" * 64
        with self.assertRaisesRegex(provisioner.ProvisionError, "digest|SHA-256|checksum"):
            self.provision()
        self.assertFalse((self.root / "tools/4dref").exists())

    def test_unpublished_release_is_rejected(self):
        self.release["prerelease"] = True
        release_url = "https://api.github.com/repos/miyako/4dref/releases/tags/v1.1.0"
        self.downloads[release_url] = json.dumps(self.release).encode()
        with self.assertRaisesRegex(provisioner.ProvisionError, "published stable"):
            self.provision()
        self.assertFalse((self.root / "tools/4dref").exists())

    def test_unsupported_platform_fails_before_download(self):
        with patch.object(provisioner.platform, "system", return_value="Linux"), \
                patch.object(provisioner.platform, "machine", return_value="riscv64"):
            with self.assertRaisesRegex(provisioner.ProvisionError, "Unsupported Linux"):
                provisioner.provision(
                    self.root, self.manifest,
                    fetcher=lambda *_: self.fail("must not download"),
                )

    def test_linux_x64_selects_the_matching_release(self):
        self.manifest["platforms"]["linux-x64"] = {
            "system": "Linux",
            "architectures": ["x86_64"],
            "archive": "4dref-linux-x64.tar.xz",
        }
        with patch.object(provisioner.platform, "system", return_value="Linux"), \
                patch.object(provisioner.platform, "machine", return_value="amd64"):
            selected = provisioner.check_platform(self.manifest)
        self.assertEqual(selected["platformKey"], "linux-x64")

    def test_linux_arm64_selects_the_matching_release(self):
        self.manifest["platforms"]["linux-arm64"] = {
            "system": "Linux",
            "architectures": ["aarch64"],
            "archive": "4dref-linux-arm64.tar.xz",
        }
        with patch.object(provisioner.platform, "system", return_value="Linux"), \
                patch.object(provisioner.platform, "machine", return_value="aarch64"):
            selected = provisioner.check_platform(self.manifest)
        self.assertEqual(selected["platformKey"], "linux-arm64")

    def test_linux_package_is_verified_without_signing_evidence(self):
        payload = self.root / "linux-payload"
        payload.mkdir()
        binary = b"verified Linux fixture executable"
        binary_hash = digest(binary)
        (payload / "4dref").write_bytes(binary)
        package_manifest = {
            "binary": "4dref",
            "binary_sha256": binary_hash,
            "data_snapshot": "2026-12-25",
            "name": "4dref",
            "signing_evidence": None,
            "source_revision": "c" * 40,
            "target": "x86_64-unknown-linux-musl",
            "version": "1.1.0",
        }
        manifest_bytes = json.dumps(package_manifest).encode()
        (payload / "manifest.json").write_bytes(manifest_bytes)
        selected = {
            "platformKey": "linux-x64",
            "version": "1.1.0",
            "sourceRevision": "c" * 40,
            "dataSnapshot": "2026-12-25",
            "platform": {
                "binary": "4dref",
                "binarySha256": binary_hash,
                "target": "x86_64-unknown-linux-musl",
                "files": {
                    "4dref": binary_hash,
                    "manifest.json": digest(manifest_bytes),
                },
            },
        }
        metadata, evidence = provisioner.verify_release_metadata(payload, selected)
        provisioner.verify_platform_signature(payload / "4dref", evidence, selected)
        self.assertEqual(metadata["signing_evidence"], None)
        self.assertIsNone(evidence)

    def test_windows_authenticode_checks_pinned_signer_and_chain(self):
        selected = {
            "platformKey": "windows-x64",
            "platform": {
                "binary": "4dref.exe",
                "signerThumbprint": "A" * 40,
                "signerRootSha256": "b" * 64,
            },
        }
        evidence = {
            "files": [{
                "path": "4dref.exe",
                "signature": {"signer_thumbprint": "A" * 40},
            }]
        }
        with patch.object(provisioner, "run", return_value=json.dumps({
            "status": "Valid",
            "thumbprint": "a" * 40,
            "timestamped": True,
        })) as run:
            provisioner.verify_platform_signature(
                Path("4dref.exe"), evidence, selected
            )
        self.assertIn("powershell.exe", run.call_args.args[0][0])

    def test_archive_traversal_is_rejected(self):
        archive = self.root / "unsafe.tar.xz"
        with tarfile.open(archive, "w:xz") as output:
            member = tarfile.TarInfo("../outside")
            payload = b"unsafe"
            member.size = len(payload)
            output.addfile(member, io.BytesIO(payload))
        target = self.root / "payload"
        target.mkdir()
        with patch.object(provisioner.platform, "system", return_value="Darwin"), \
                patch.object(provisioner.platform, "machine", return_value="arm64"):
            selected = provisioner.check_platform(self.manifest)
        with self.assertRaisesRegex(provisioner.ProvisionError, "unsafe archive"):
            provisioner.extract_archive(archive, target, selected)
        self.assertFalse((self.root / "outside").exists())

    def test_differing_existing_file_requires_replace(self):
        existing = self.root / "tools/4dref/README.md"
        existing.parent.mkdir(parents=True)
        existing.write_text("user data")
        with self.assertRaisesRegex(provisioner.ProvisionError, "explicit approval"):
            self.provision()
        self.assertEqual(existing.read_text(), "user data")

    def test_replace_updates_release_files_and_preserves_unrelated_file(self):
        destination = self.root / "tools/4dref"
        destination.mkdir(parents=True)
        (destination / "4dref").write_text("stale binary")
        (destination / "local-note.txt").write_text("user data")
        self.provision(replace=True)
        self.assertEqual((destination / "4dref").read_bytes(), b"verified fixture executable")
        self.assertEqual((destination / "local-note.txt").read_text(), "user data")

    def test_checksum_parser_requires_exact_filename_and_unique_record(self):
        checksum = self.root / "SHA256SUMS"
        checksum.write_text(f"{'a' * 64}  not-the-archive.tar.xz\n")
        with self.assertRaisesRegex(provisioner.ProvisionError, "exactly one"):
            provisioner.checksum_for(checksum, "4dref-macos-universal.tar.xz")


if __name__ == "__main__":
    unittest.main()
