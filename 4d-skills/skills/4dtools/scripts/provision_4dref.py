#!/usr/bin/env python3
"""Install the pinned, signed 4dref release into a consumer repository."""

import argparse
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import platform
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
from urllib.error import URLError
from urllib.request import Request, urlopen


MANIFEST = Path(__file__).with_name("4dref-release.json")
DESTINATION = Path("tools/4dref")
MAX_MEMBER_BYTES = 20 * 1024 * 1024


class ProvisionError(Exception):
    pass


def load_manifest(path=MANIFEST):
    try:
        source = json.loads(path.read_text(encoding="utf-8"))
        if (source["schemaVersion"] != 1 or source["repository"] != "miyako/4dref"
                or source["tag"] != "v1.1.0" or source["version"] != "1.1.0"
                or source["checksumAsset"] != "SHA256SUMS"):
            raise ProvisionError("Unsupported 4dref release manifest")
        return source
    except (OSError, ValueError, KeyError, TypeError) as error:
        raise ProvisionError(f"Invalid 4dref release manifest: {error}") from error


def fetch(url, destination):
    request = Request(url, headers={
        "Accept": "application/vnd.github+json",
        "User-Agent": "miyako-skills-4dref-provisioner",
    })
    with urlopen(request, timeout=60) as response, destination.open("wb") as output:
        shutil.copyfileobj(response, output)


def check_platform(manifest):
    system, machine = platform.system(), platform.machine().lower()
    if system == "Darwin":
        if machine not in ("arm64", "aarch64", "x86_64", "amd64"):
            raise ProvisionError(f"Unsupported macOS architecture: {machine}")
        key = "macos-universal"
    elif system == "Windows":
        if machine not in ("amd64", "x86_64"):
            raise ProvisionError(f"Unsupported Windows architecture: {machine}")
        key = "windows-x64"
    elif system == "Linux":
        if machine in ("amd64", "x86_64"):
            key = "linux-x64"
        elif machine in ("arm64", "aarch64"):
            key = "linux-arm64"
        else:
            raise ProvisionError(f"Unsupported Linux architecture: {machine}")
    else:
        raise ProvisionError(f"4dref is unavailable on {system}/{machine}.")
    return dict(manifest, platform=manifest["platforms"][key], platformKey=key)


def run(arguments):
    result = subprocess.run(
        [str(argument) for argument in arguments], capture_output=True, text=True,
        encoding="utf-8", errors="replace", timeout=30
    )
    output = (result.stdout + "\n" + result.stderr).strip()
    if result.returncode != 0:
        raise ProvisionError(
            f"{arguments[0]} failed ({result.returncode}): {output}"
        )
    return output


def sha256(path):
    digest = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def verify_hash(path, expected, label):
    actual = sha256(path)
    if actual != expected:
        raise ProvisionError(f"{label} SHA-256 mismatch; nothing installed")
    return actual


def release_asset(release, manifest, name, expected_digest):
    if (release.get("tag_name") != manifest["tag"] or release.get("draft")
            or release.get("prerelease")):
        raise ProvisionError("Expected the published stable 4dref v1.1.0 release")
    matches = [asset for asset in release.get("assets", [])
               if asset.get("name") == name]
    if len(matches) != 1:
        raise ProvisionError(f"Expected exactly one release asset named {name}")
    asset = matches[0]
    expected_url = (
        f"https://github.com/{manifest['repository']}/releases/download/"
        f"{manifest['tag']}/{name}"
    )
    if asset.get("browser_download_url") != expected_url:
        raise ProvisionError(f"Release asset URL is outside the pinned release: {name}")
    digest = asset.get("digest")
    if digest is not None and digest != f"sha256:{expected_digest}":
        raise ProvisionError(f"GitHub release digest differs from pinned SHA-256 for {name}")
    return asset


def checksum_for(checksum_file, archive_name):
    matches = []
    for line in checksum_file.read_text(encoding="ascii").splitlines():
        match = re.fullmatch(r"([0-9a-fA-F]{64}) [ *](.+)", line)
        if match and match.group(2) == archive_name:
            matches.append(match.group(1).lower())
    if len(matches) != 1:
        raise ProvisionError(f"SHA256SUMS must contain exactly one checksum for {archive_name}")
    return matches[0]


def extract_archive(archive, payload, selected):
    expected = set(selected["platform"]["files"])
    seen = set()
    try:
        with tarfile.open(archive, mode="r:xz") as package:
            for member in package.getmembers():
                name = member.name
                path = PurePosixPath(name)
                if (not name or path.is_absolute() or "\\" in name
                        or any(part in ("", ".", "..") for part in path.parts)
                        or name not in expected or name in seen or not member.isfile()
                        or member.size > MAX_MEMBER_BYTES):
                    raise ProvisionError(f"Unexpected or unsafe archive member: {name!r}")
                seen.add(name)
                source = package.extractfile(member)
                if source is None:
                    raise ProvisionError(f"Cannot read archive member: {name}")
                target = payload.joinpath(*path.parts)
                target.parent.mkdir(parents=True, exist_ok=True)
                with source, target.open("xb") as output:
                    shutil.copyfileobj(source, output)
                if name == selected["platform"]["binary"]:
                    if not member.mode & 0o111:
                        raise ProvisionError("4dref archive binary is not executable")
                    target.chmod(member.mode & 0o755)
        if seen != expected:
            missing = ", ".join(sorted(expected - seen))
            raise ProvisionError(f"Release archive is missing files: {missing}")
    except (tarfile.TarError, OSError) as error:
        if isinstance(error, ProvisionError):
            raise
        raise ProvisionError(f"Cannot safely extract 4dref archive: {error}") from error


def verify_release_metadata(payload, selected):
    platform_info = selected["platform"]
    files = platform_info["files"]
    for relative, digest in files.items():
        verify_hash(payload / relative, digest, relative)
    metadata = json.loads((payload / "manifest.json").read_text(encoding="utf-8"))
    if (metadata.get("name") != "4dref" or metadata.get("version") != selected["version"]
            or metadata.get("source_revision") != selected["sourceRevision"]
            or metadata.get("data_snapshot") != selected["dataSnapshot"]
            or metadata.get("binary") != platform_info["binary"]
            or metadata.get("binary_sha256") != platform_info["binarySha256"]
            or metadata.get("target") != platform_info["target"]):
        raise ProvisionError("4dref package manifest does not match the pinned release")
    if selected["platformKey"].startswith("linux-"):
        if metadata.get("signing_evidence") is not None:
            raise ProvisionError("Linux package unexpectedly declares signing evidence")
        return metadata, None
    evidence = json.loads((payload / "signing-evidence.json").read_text(encoding="utf-8"))
    if selected["platformKey"] == "macos-universal":
        if (evidence.get("signed") is not True or evidence.get("notarized") is not True
                or evidence.get("notarySubmission", {}).get("status") != "Accepted"
                or set(evidence.get("architectures", []))
                != set(platform_info["architectures"])
                or platform_info["teamIdentifier"] not in evidence.get("codesign", "")
                or platform_info["authority"] not in evidence.get("codesign", "")):
            raise ProvisionError("macOS signing or notarization evidence is invalid")
    else:
        source = evidence.get("source", {})
        records = [item for item in evidence.get("files", [])
                   if item.get("path") == platform_info["binary"]]
        if (source.get("repository") != selected["repository"]
                or source.get("commit") != selected["sourceRevision"]
                or len(records) != 1):
            raise ProvisionError("Windows signing evidence does not match the pinned source")
        item = records[0]
        signature = item.get("signature", {})
        if (item.get("signed_sha256") != platform_info["binarySha256"]
                or signature.get("valid") is not True
                or signature.get("signer_thumbprint", "").upper()
                != platform_info["signerThumbprint"]
                or signature.get("signer_root_sha256", "").lower()
                != platform_info["signerRootSha256"]
                or signature.get("timestamped") is not True):
            raise ProvisionError("Windows Authenticode evidence is invalid")
    return metadata, evidence


def verify_platform_signature(binary, evidence, selected):
    platform_info = selected["platform"]
    if selected["platformKey"].startswith("linux-"):
        return
    if selected["platformKey"] == "macos-universal":
        run(["codesign", "--verify", "--deep", "--strict", binary])
        details = run(["codesign", "-dv", "--verbose=2", binary])
        if (f"TeamIdentifier={platform_info['teamIdentifier']}" not in details
                or platform_info["authority"] not in details):
            raise ProvisionError("Installed macOS binary has an unexpected signing identity")
        return
    script = (
        "$ErrorActionPreference='Stop'; "
        "$s=Get-AuthenticodeSignature -LiteralPath $args[0]; "
        "if ($s.Status -ne 'Valid') { throw ('Authenticode status: ' + $s.Status) }; "
        "[pscustomobject]@{status=[string]$s.Status;"
        "thumbprint=$s.SignerCertificate.Thumbprint;"
        "timestamped=($null -ne $s.TimeStamperCertificate)} | ConvertTo-Json -Compress"
    )
    result = json.loads(run([
        "powershell.exe", "-NoProfile", "-NonInteractive", "-Command", script, binary
    ]))
    records = [
        item for item in evidence["files"]
        if item.get("path") == platform_info["binary"]
    ]
    if len(records) != 1:
        raise ProvisionError("Windows signing evidence has no unique binary signature record")
    signature = records[0]["signature"]
    if (result.get("status") != "Valid"
            or result.get("thumbprint", "").upper()
            != platform_info["signerThumbprint"]
            or result.get("thumbprint", "").upper()
            != signature["signer_thumbprint"].upper()
            or result.get("timestamped") is not True):
        raise ProvisionError("Windows Authenticode signature verification failed")


def verify_binary(binary, evidence, selected):
    platform_info = selected["platform"]
    verify_platform_signature(binary, evidence, selected)
    version = json.loads(run([binary, "version", "--format", "json"]))
    if (version.get("name") != "4dref" or version.get("version") != selected["version"]
            or version.get("dataSnapshot") != selected["dataSnapshot"]
            or not {"form", "catalog"} <= set(version.get("references", []))):
        raise ProvisionError(f"Unexpected 4dref version response: {version!r}")
    help_text = run([binary, "--help"])
    for command in (
        "doctor", "schema", "form", "catalog", "settings", "search",
        "compatibility", "calculate",
    ):
        if command not in help_text:
            raise ProvisionError(f"4dref --help is missing {command}")
    doctor = json.loads(run([binary, "doctor", "--format", "json"]))
    required_failures = [
        check for check in doctor.get("checks", [])
        if check.get("required") and check.get("status") != "ok"
    ]
    if (doctor.get("ok") is not True or doctor.get("version") != selected["version"]
            or doctor.get("dataSnapshot") != selected["dataSnapshot"]
            or required_failures):
        raise ProvisionError(f"4dref doctor required checks failed: {required_failures!r}")
    if platform_info["binary"] != Path(binary).name:
        raise ProvisionError("4dref binary name differs from the pinned platform manifest")


def provenance_record(selected, archive_hash, checksum_hash, metadata):
    return {
        "schemaVersion": 1,
        "repository": selected["repository"],
        "tag": selected["tag"],
        "version": selected["version"],
        "asset": selected["platform"]["archive"],
        "archiveSha256": archive_hash,
        "checksumAsset": selected["checksumAsset"],
        "checksumAssetSha256": checksum_hash,
        "binary": selected["platform"]["binary"],
        "binarySha256": selected["platform"]["binarySha256"],
        "sourceRevision": metadata["source_revision"],
        "dataSnapshot": metadata["data_snapshot"],
        "referenceSource": selected["referenceSource"],
    }


def safe_path(root, relative, allow_missing=True):
    current = root
    for part in relative.parts:
        current = current / part
        if current.is_symlink():
            raise ProvisionError(f"Refusing symlinked installation path: {current}")
        if current.exists() and not current.is_dir() and current != root / relative:
            raise ProvisionError(f"Installation path component is not a directory: {current}")
    if current.exists() and not current.is_file() and not current.is_dir():
        raise ProvisionError(f"Refusing unsafe installation path: {current}")
    if not allow_missing and not current.exists():
        raise ProvisionError(f"Required installation path is missing: {current}")
    return current


def ensure_ignore(root):
    ignore = root / ".gitignore"
    if ignore.is_symlink():
        raise ProvisionError("Refusing to modify a symlinked .gitignore")
    text = ignore.read_text(encoding="utf-8") if ignore.exists() else ""
    patterns = [line for line in text.splitlines() if line and not line.startswith("#")]
    if not patterns or patterns[-1] != "/tools/4dref/":
        with ignore.open("a", encoding="utf-8") as output:
            if text and not text.endswith("\n"):
                output.write("\n")
            output.write("/tools/4dref/\n")


def verify_installed(destination, selected):
    if not destination.is_dir() or destination.is_symlink():
        raise ProvisionError(f"Existing 4dref installation is not a safe directory: {destination}")
    for relative, digest in selected["platform"]["files"].items():
        path = safe_path(destination, PurePosixPath(relative), allow_missing=False)
        if not path.is_file() or sha256(path) != digest:
            raise ProvisionError(f"Existing 4dref file differs from pinned release: {relative}")
    metadata, evidence = verify_release_metadata(destination, selected)
    provenance_path = destination / "release-provenance.json"
    if provenance_path.is_symlink() or not provenance_path.is_file():
        raise ProvisionError("Existing installation has no safe release provenance record")
    provenance = json.loads(provenance_path.read_text(encoding="utf-8"))
    expected_provenance = provenance_record(
        selected, selected["platform"]["archiveSha256"],
        selected["checksumSha256"], metadata
    )
    for name, value in expected_provenance.items():
        if provenance.get(name) != value:
            raise ProvisionError("Existing installation release provenance does not match")
    verify_binary(destination / selected["platform"]["binary"], evidence, selected)
    return metadata


def provision(root, manifest, replace=False, fetcher=None):
    selected = check_platform(manifest)
    root = root.resolve(strict=True)
    if not root.is_dir():
        raise ProvisionError(f"Consumer repository root is not a directory: {root}")
    tools = safe_path(root, Path("tools"))
    destination = root / DESTINATION
    safe_path(root, DESTINATION)
    if destination.exists() and not replace:
        try:
            verify_installed(destination, selected)
        except (ProvisionError, OSError, ValueError, KeyError, TypeError) as error:
            raise ProvisionError(
                f"Existing 4dref installation is incompatible: {error}. "
                "Use --replace only with explicit approval."
            ) from error
        ensure_ignore(root)
        return destination

    download = fetch if fetcher is None else fetcher
    api_url = (
        f"https://api.github.com/repos/{selected['repository']}/releases/tags/{selected['tag']}"
    )
    with tempfile.TemporaryDirectory(prefix="4dref-download-") as temporary:
        temporary = Path(temporary)
        release_path = temporary / "release.json"
        download(api_url, release_path)
        release = json.loads(release_path.read_text(encoding="utf-8"))
        archive_info = selected["platform"]
        archive_asset = release_asset(
            release, selected, archive_info["archive"], archive_info["archiveSha256"]
        )
        sums_asset = release_asset(
            release, selected, selected["checksumAsset"], selected["checksumSha256"]
        )
        sums = temporary / selected["checksumAsset"]
        download(sums_asset["browser_download_url"], sums)
        checksum_hash = verify_hash(
            sums, selected["checksumSha256"], selected["checksumAsset"]
        )
        expected = checksum_for(sums, archive_info["archive"])
        if expected != archive_info["archiveSha256"]:
            raise ProvisionError("SHA256SUMS entry differs from the pinned release manifest")
        archive = temporary / archive_info["archive"]
        download(archive_asset["browser_download_url"], archive)
        archive_hash = verify_hash(archive, archive_info["archiveSha256"], "Release archive")
        if archive_hash != expected:
            raise ProvisionError("Release archive differs from SHA256SUMS; nothing installed")
        payload = temporary / "payload"
        payload.mkdir()
        extract_archive(archive, payload, selected)
        metadata, evidence = verify_release_metadata(payload, selected)
        binary = payload / archive_info["binary"]
        verify_binary(binary, evidence, selected)
        record = provenance_record(selected, archive_hash, checksum_hash, metadata)
        (payload / "release-provenance.json").write_text(
            json.dumps(record, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
        )

        tools.mkdir(parents=True, exist_ok=True)
        stage_parent = Path(tempfile.mkdtemp(prefix=".4dref-stage-", dir=tools))
        backups = stage_parent / "backups"
        staged = stage_parent / "payload"
        backups.mkdir()
        staged.mkdir()
        for source in payload.rglob("*"):
            relative = source.relative_to(payload)
            if source.is_dir():
                (staged / relative).mkdir(parents=True, exist_ok=True)
            elif source.is_file():
                target = staged / relative
                target.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(source, target)
        installed, replaced = [], []
        try:
            if destination.exists() and (not destination.is_dir() or destination.is_symlink()):
                raise ProvisionError(f"Refusing unsafe 4dref destination: {destination}")
            for source in sorted(staged.rglob("*")):
                if not source.is_file():
                    continue
                relative = source.relative_to(staged)
                target = destination / relative
                parent_relative = target.parent.relative_to(root)
                safe_path(root, parent_relative)
                target.parent.mkdir(parents=True, exist_ok=True)
                safe_path(root, target.relative_to(root))
                if target.exists():
                    if not target.is_file() or target.is_symlink():
                        raise ProvisionError(f"Refusing unsafe installation path: {target}")
                    if sha256(target) == sha256(source):
                        continue
                    if not replace:
                        raise ProvisionError(
                            f"Existing file differs from release: {target}; nothing installed"
                        )
                    backup = backups / relative
                    backup.parent.mkdir(parents=True, exist_ok=True)
                    shutil.copy2(target, backup)
                    os.replace(source, target)
                    replaced.append((target, backup))
                else:
                    os.link(source, target)
                    installed.append(target)
        except (OSError, ProvisionError):
            for target in reversed(installed):
                if target.exists() and target.is_file() and not target.is_symlink():
                    target.unlink()
            for target, backup in reversed(replaced):
                os.replace(backup, target)
            raise
        finally:
            shutil.rmtree(stage_parent, ignore_errors=True)
    ensure_ignore(root)
    return destination


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo-root", required=True, type=Path,
                        help="consumer repository root")
    parser.add_argument("--replace", action="store_true",
                        help="replace differing files after explicit user approval")
    arguments = parser.parse_args()
    try:
        manifest = load_manifest()
        destination = provision(arguments.repo_root, manifest, arguments.replace)
    except (ProvisionError, OSError, ValueError, KeyError, TypeError, URLError,
            subprocess.TimeoutExpired) as error:
        print(f"4dref provisioning failed: {error}", file=sys.stderr)
        return 1
    print(f"Installed 4dref {manifest['version']}: {destination}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
