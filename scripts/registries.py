#!/usr/bin/env python3
"""The PyPI and npm packages of a release, made of its archives. Nothing is compiled: the binaries are the same.

  dist/pypi/*.whl           a wheel per platform, with the binary as its only script
  dist/npm/<platform>/      @ombryt/<platform>: the binary for one platform
  dist/npm/ombryt/          ombryt: a launcher, with the platforms as optional dependencies

.github/workflows/publish.yml runs this, tests the result and publishes it.

  python3 scripts/registries.py 0.4.1 <directory with the release archives>
"""

import base64
import hashlib
import json
import re
import shutil
import sys
import tarfile
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
REPO = "https://github.com/Hexagon/ombryt"
HOMEPAGE = "https://ombryt.56k.guru/"
DESCRIPTION = "Static site generator for documentation, blogs and other websites"
KEYWORDS = ["static-site-generator", "documentation", "blog", "markdown"]
LICENSES = ["LICENSE-MIT", "LICENSE-APACHE"]

# Archive, npm platform and the wheel's platform tags. The Linux binaries are static, so they run with glibc and musl.
PLATFORMS = [
    ("x86_64-unknown-linux-musl.tar.gz", "linux-x64", "manylinux2014_x86_64.manylinux_2_17_x86_64.musllinux_1_1_x86_64"),
    ("aarch64-unknown-linux-musl.tar.gz", "linux-arm64", "manylinux2014_aarch64.manylinux_2_17_aarch64.musllinux_1_1_aarch64"),
    ("x86_64-apple-darwin.tar.gz", "darwin-x64", "macosx_10_12_x86_64"),
    ("aarch64-apple-darwin.tar.gz", "darwin-arm64", "macosx_11_0_arm64"),
    ("x86_64-pc-windows-msvc.zip", "win32-x64", "win_amd64"),
]


def read_archive(path):
    """The files in a release archive, by name without its directory."""
    if path.suffix == ".zip":
        with zipfile.ZipFile(path) as z:
            files = {Path(n).name: z.read(n) for n in z.namelist() if not n.endswith("/")}
    else:
        with tarfile.open(path) as t:
            files = {Path(m.name).name: t.extractfile(m).read() for m in t.getmembers() if m.isfile()}
    # The texts in the Windows archive have Windows line endings.
    return {n: data if n.startswith("ombryt") else data.replace(b"\r\n", b"\n") for n, data in files.items()}


def readme(files):
    """The README with whole addresses: its links to files in the repository lead nowhere on PyPI."""
    text = files["README.md"].decode()
    return re.sub(r"\]\((?!https?:|#)", f"]({REPO}/blob/main/", text).encode()


def wheel(version, tags, exe, files, out):
    info = f"ombryt-{version}.dist-info"
    metadata = [
        "Metadata-Version: 2.4",
        "Name: ombryt",
        f"Version: {version}",
        f"Summary: {DESCRIPTION}",
        f"Keywords: {','.join(KEYWORDS)}",
        "License-Expression: MIT OR Apache-2.0",
        *(f"License-File: {name}" for name in LICENSES),
        "Classifier: Environment :: Console",
        "Classifier: Topic :: Documentation",
        "Classifier: Topic :: Text Processing :: Markup :: Markdown",
        f"Project-URL: Documentation, {HOMEPAGE}",
        f"Project-URL: Source, {REPO}",
        f"Project-URL: Changelog, {REPO}/blob/main/CHANGELOG.md",
        "Requires-Python: >=3.8",
        "Description-Content-Type: text/markdown",
    ]
    tag_lines = [f"Tag: py3-none-{tag}" for tag in tags.split(".")]
    contents = {
        f"ombryt-{version}.data/scripts/{exe}": files[exe],
        **{f"{info}/licenses/{name}": files[name] for name in LICENSES},
        f"{info}/METADATA": ("\n".join(metadata) + "\n\n").encode() + readme(files),
        f"{info}/WHEEL": "\n".join(
            ["Wheel-Version: 1.0", "Generator: ombryt", "Root-Is-Purelib: false", *tag_lines, ""]
        ).encode(),
    }
    record = ""
    for name, data in contents.items():
        digest = base64.urlsafe_b64encode(hashlib.sha256(data).digest()).rstrip(b"=").decode()
        record += f"{name},sha256={digest},{len(data)}\n"
    contents[f"{info}/RECORD"] = f"{record}{info}/RECORD,,\n".encode()

    with zipfile.ZipFile(out / f"ombryt-{version}-py3-none-{tags}.whl", "w") as z:
        for name, data in contents.items():
            # A fixed time and mode, so that the same archive gives the same wheel.
            entry = zipfile.ZipInfo(name, (1980, 1, 1, 0, 0, 0))
            entry.create_system = 3
            entry.external_attr = (0o100755 if "/scripts/" in name else 0o100644) << 16
            entry.compress_type = zipfile.ZIP_DEFLATED
            z.writestr(entry, data)


def npm(directory, manifest, files):
    directory.mkdir(parents=True)
    manifest = {
        **manifest,
        "license": "MIT OR Apache-2.0",
        "homepage": HOMEPAGE,
        # npm checks this against the repository that publishes.
        "repository": {"type": "git", "url": f"git+{REPO}.git"},
        "bugs": f"{REPO}/issues",
        "publishConfig": {"access": "public"},
    }
    files = {**files, "package.json": (json.dumps(manifest, indent=2) + "\n").encode()}
    for name, data in files.items():
        path = directory / name
        path.write_bytes(data)
        path.chmod(0o755 if name.startswith("ombryt") else 0o644)


def main():
    if len(sys.argv) != 3:
        sys.exit("usage: registries.py <version> <directory with the release archives>")
    version, archives = sys.argv[1], Path(sys.argv[2])
    if not re.fullmatch(r"\d+\.\d+\.\d+", version):
        sys.exit(f"{version}: only final versions are published")

    pypi_out, npm_out = ROOT / "dist/pypi", ROOT / "dist/npm"
    for out in (pypi_out, npm_out):
        shutil.rmtree(out, ignore_errors=True)
        out.mkdir(parents=True)

    for archive, platform, tags in PLATFORMS:
        files = read_archive(archives / f"ombryt-{archive}")
        system, cpu = platform.split("-")
        exe = "ombryt.exe" if system == "win32" else "ombryt"
        licenses = {name: files[name] for name in LICENSES}
        wheel(version, tags, exe, files, pypi_out)
        npm(
            npm_out / platform,
            {
                "name": f"@ombryt/{platform}",
                "version": version,
                "description": f"The {platform} binary for ombryt",
                "os": [system],
                "cpu": [cpu],
                "preferUnplugged": True,
            },
            {
                exe: files[exe],
                "README.md": f"The {platform} binary for [ombryt]({HOMEPAGE}). Install `ombryt` instead.\n".encode(),
                **licenses,
            },
        )

    npm(
        npm_out / "ombryt",
        {
            "name": "ombryt",
            "version": version,
            "description": DESCRIPTION,
            "keywords": KEYWORDS,
            "bin": {"ombryt": "ombryt.js"},
            "engines": {"node": ">=18"},
            "optionalDependencies": {f"@ombryt/{platform}": version for _, platform, _ in PLATFORMS},
        },
        {"ombryt.js": (ROOT / "scripts/npm-launcher.js").read_bytes(), "README.md": readme(files), **licenses},
    )


main()
