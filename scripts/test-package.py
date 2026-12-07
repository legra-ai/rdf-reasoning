"""Verify the published archive includes and passes the repository test suite."""

import json
import os
import pathlib
import shutil
import subprocess
import tarfile
import tempfile
import tomllib


def verify_fixture_bytes(archive, root, stem, paths):
    """Require each tracked fixture payload to survive packaging byte-for-byte."""
    members = set(archive.getnames())
    for name in paths:
        if not name.startswith("tests/fixtures/"):
            continue
        packaged = f"{stem}/{name}"
        if packaged not in members:
            raise RuntimeError(f"Published archive omits fixture: {name}")
        stream = archive.extractfile(packaged)
        if stream is None or stream.read() != (root / name).read_bytes():
            raise RuntimeError(f"Published archive changes fixture bytes: {name}")


def main():
    root = pathlib.Path(__file__).resolve().parent.parent
    manifest = tomllib.loads((root / "Cargo.toml").read_text())
    package = manifest["package"]
    stem = f"{package['name']}-{package['version']}"
    # Extracted archives live outside the checkout's rustup directory override.
    # Preserve the exact selected compiler rather than using the runner default.
    toolchain = subprocess.check_output(
        ["rustup", "show", "active-toolchain"], cwd=root, text=True
    ).split()[0]
    environment = dict(os.environ, RUSTUP_TOOLCHAIN=toolchain)
    tests = subprocess.check_output(
        ["git", "ls-files", "tests/"], cwd=root, text=True
    ).splitlines()
    if not tests:
        raise RuntimeError("No tracked integration tests found")

    with tempfile.TemporaryDirectory(prefix="rdf-reasoning-package-") as directory:
        target = pathlib.Path(directory)
        subprocess.run(
            [
                "cargo", "package", "--allow-dirty", "--no-verify",
                "--target-dir", str(target),
            ],
            cwd=root, env=environment, check=True,
        )
        with tarfile.open(target / "package" / f"{stem}.crate") as archive:
            members = set(archive.getnames())
            missing = [name for name in tests if f"{stem}/{name}" not in members]
            if missing:
                raise RuntimeError(f"Published archive omits tests: {', '.join(missing)}")
            verify_fixture_bytes(archive, root, stem, tests)
            archive.extractall(target / "unpacked", filter="data")

        # Nested packages are excluded by Cargo. Materialize the shipped
        # consumer template outside each source tree to test joint resolution.
        for label, source in [("checkout", root), ("archive", target / "unpacked" / stem)]:
            fixture = source / "tests/fixtures/shared-model-consumer"
            consumer = target / f"consumer-{label}"
            consumer.mkdir()
            manifest = (fixture / "consumer.toml").read_text().replace(
                '"__REASONING_ROOT__"', json.dumps(str(source))
            )
            (consumer / "Cargo.toml").write_text(manifest)
            shutil.copyfile(fixture / "consumer.lock", consumer / "Cargo.lock")
            shutil.copyfile(fixture / "consumer.rs", consumer / "consumer.rs")
            subprocess.run(
                ["cargo", "test", "--manifest-path", str(consumer / "Cargo.toml"),
                 "--target-dir", str(target / "consumer-build")],
                cwd=source, env=environment, check=True,
            )

        # Execute from the extracted archive, with no repository test sources.
        unpacked = target / "unpacked" / stem
        for selection in ["--all-targets", "--doc"]:
            subprocess.run(
                ["cargo", "test", "--locked", selection,
                 "--target-dir", str(target / "test-build")],
                cwd=unpacked, env=environment, check=True,
            )


if __name__ == "__main__":
    main()
