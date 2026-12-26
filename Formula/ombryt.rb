# Written by scripts/packages.sh at every release. Change it there.
class Ombryt < Formula
  desc "Static site generator for documentation, blogs and other websites"
  homepage "https://ombryt.56k.guru/"
  license any_of: ["MIT", "Apache-2.0"]

  on_macos do
    on_arm do
      url "https://github.com/Hexagon/ombryt/releases/download/v0.7.0/ombryt-aarch64-apple-darwin.tar.gz"
      sha256 "d34c9e4cef106fc450b065f765a236348c267df73c0e3757138cefe1b1be3699"
    end
    on_intel do
      url "https://github.com/Hexagon/ombryt/releases/download/v0.7.0/ombryt-x86_64-apple-darwin.tar.gz"
      sha256 "e4f80c3bd7d92410764682bff4c84f1210fcf9a651e365e73af37e14a2948c6d"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/Hexagon/ombryt/releases/download/v0.7.0/ombryt-aarch64-unknown-linux-musl.tar.gz"
      sha256 "b46bd52fc4fedc3a3f8c53a1aeac3730c4f792374b881b531c617fd58f8e9c0a"
    end
    on_intel do
      url "https://github.com/Hexagon/ombryt/releases/download/v0.7.0/ombryt-x86_64-unknown-linux-musl.tar.gz"
      sha256 "3ffc40650bd5d5fd9339b3fa69730a1524e70153c84baf4fbe206d8ce3c00f29"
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
