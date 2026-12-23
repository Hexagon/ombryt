#!/bin/sh
# The files that package managers read, for the release that a SHA256SUMS belongs to:
#
#   Formula/ombryt.rb      Homebrew. This repository is its own tap; the formula on main is what people install.
#   dist/winget/*.yaml     winget. Submitted to microsoft/winget-pkgs, not kept here.
#
# Both install the release archives. .github/workflows/packages.yml runs this and tests the result.
#
#   scripts/packages.sh 0.3.0 SHA256SUMS
set -eu
version=${1:?usage: packages.sh <version> <SHA256SUMS>}
sums=${2:?usage: packages.sh <version> <SHA256SUMS>}
root=$(cd "$(dirname "$0")/.." && pwd)
releases=https://github.com/Hexagon/ombryt/releases
description="Static site generator for blogs and documentation"

# The checksum of one archive.
sum() {
  awk -v f="$1" '$2 == f { print $1; found = 1 } END { if (!found) { print "no checksum for " f > "/dev/stderr"; exit 1 } }' "$sums"
}

mac_arm=$(sum ombryt-aarch64-apple-darwin.tar.gz)
mac_intel=$(sum ombryt-x86_64-apple-darwin.tar.gz)
linux_arm=$(sum ombryt-aarch64-unknown-linux-musl.tar.gz)
linux_intel=$(sum ombryt-x86_64-unknown-linux-musl.tar.gz)
windows=$(sum ombryt-x86_64-pc-windows-msvc.zip | tr '[:lower:]' '[:upper:]')

mkdir -p "$root/Formula" "$root/dist/winget"

cat > "$root/Formula/ombryt.rb" <<END
# Written by scripts/packages.sh at every release. Change it there.
class Ombryt < Formula
  desc "$description"
  homepage "https://ombryt.56k.guru/"
  version "$version"
  license any_of: ["MIT", "Apache-2.0"]

  on_macos do
    on_arm do
      url "$releases/download/v$version/ombryt-aarch64-apple-darwin.tar.gz"
      sha256 "$mac_arm"
    end
    on_intel do
      url "$releases/download/v$version/ombryt-x86_64-apple-darwin.tar.gz"
      sha256 "$mac_intel"
    end
  end

  on_linux do
    on_arm do
      url "$releases/download/v$version/ombryt-aarch64-unknown-linux-musl.tar.gz"
      sha256 "$linux_arm"
    end
    on_intel do
      url "$releases/download/v$version/ombryt-x86_64-unknown-linux-musl.tar.gz"
      sha256 "$linux_intel"
    end
  end

  def install
    bin.install "ombryt"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/ombryt --version")
    system bin/"ombryt", "init", "site"
    system bin/"ombryt", "-C", "site", "build", "--strict"
    assert_path_exists testpath/"site/_site/index.html"
  end
end
END

# One winget manifest file: its type, then its fields on stdin.
manifest() {
  name=Hexagon.Ombryt
  case $1 in
    installer) name=$name.installer ;;
    defaultLocale) name=$name.locale.en-US ;;
  esac
  {
    echo "# yaml-language-server: \$schema=https://aka.ms/winget-manifest.$1.1.28.0.schema.json"
    echo
    echo "PackageIdentifier: Hexagon.Ombryt"
    echo "PackageVersion: $version"
    cat
    echo "ManifestType: $1"
    echo "ManifestVersion: 1.28.0"
  } > "$root/dist/winget/$name.yaml"
}

manifest version <<END
DefaultLocale: en-US
END

manifest installer <<END
InstallerType: zip
NestedInstallerType: portable
NestedInstallerFiles:
- RelativeFilePath: ombryt-x86_64-pc-windows-msvc\\ombryt.exe
  PortableCommandAlias: ombryt
Installers:
- Architecture: x64
  InstallerUrl: $releases/download/v$version/ombryt-x86_64-pc-windows-msvc.zip
  InstallerSha256: $windows
END

manifest defaultLocale <<END
PackageLocale: en-US
Publisher: Hexagon
PublisherUrl: https://github.com/Hexagon
PublisherSupportUrl: https://github.com/Hexagon/ombryt/issues
PackageName: Ombryt
PackageUrl: https://ombryt.56k.guru/
License: MIT OR Apache-2.0
LicenseUrl: https://github.com/Hexagon/ombryt/blob/v$version/LICENSE-MIT
ShortDescription: $description
Moniker: ombryt
Tags:
- blog
- documentation
- markdown
- static-site-generator
ReleaseNotesUrl: $releases/tag/v$version
END
