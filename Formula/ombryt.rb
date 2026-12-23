# Written by scripts/packages.sh at every release. Change it there.
class Ombryt < Formula
  desc "Static site generator for blogs and documentation"
  homepage "https://ombryt.56k.guru/"
  version "0.3.0"
  license any_of: ["MIT", "Apache-2.0"]

  on_macos do
    on_arm do
      url "https://github.com/Hexagon/ombryt/releases/download/v0.3.0/ombryt-aarch64-apple-darwin.tar.gz"
      sha256 "4ea61a1e3a733db45096cef2d5c59b307dee9bd737c1aff467b0e73753a8e48c"
    end
    on_intel do
      url "https://github.com/Hexagon/ombryt/releases/download/v0.3.0/ombryt-x86_64-apple-darwin.tar.gz"
      sha256 "f73623c47f5b5cfb69f1f8ee7fbdfb35e31c0f55749e1ea2d70342a448005eaf"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/Hexagon/ombryt/releases/download/v0.3.0/ombryt-aarch64-unknown-linux-musl.tar.gz"
      sha256 "6183079df1ecf139f8c989195c71db2b65efba0b2599caba663834e392bb7b4e"
    end
    on_intel do
      url "https://github.com/Hexagon/ombryt/releases/download/v0.3.0/ombryt-x86_64-unknown-linux-musl.tar.gz"
      sha256 "1b51b2feb346ed5300d858365ccea931d5e8e3d1904a5cd7e359710a9856dc77"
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
