# Written by scripts/packages.sh at every release. Change it there.
class Ombryt < Formula
  desc "Static site generator for blogs and documentation"
  homepage "https://ombryt.56k.guru/"
  license any_of: ["MIT", "Apache-2.0"]

  on_macos do
    on_arm do
      url "https://github.com/Hexagon/ombryt/releases/download/v0.3.1/ombryt-aarch64-apple-darwin.tar.gz"
      sha256 "d5efc2ea455317050f448cdf76736c0b401b084208899de2f75750dc95675762"
    end
    on_intel do
      url "https://github.com/Hexagon/ombryt/releases/download/v0.3.1/ombryt-x86_64-apple-darwin.tar.gz"
      sha256 "74e01acdf400aa9d451e7edb06e12bbe5654868c6f5f1d77efa740e40adb6301"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/Hexagon/ombryt/releases/download/v0.3.1/ombryt-aarch64-unknown-linux-musl.tar.gz"
      sha256 "ff031b5c9ad6ea5b396fdc4fd59d834d288af4b048fb4d096c02b427917e461d"
    end
    on_intel do
      url "https://github.com/Hexagon/ombryt/releases/download/v0.3.1/ombryt-x86_64-unknown-linux-musl.tar.gz"
      sha256 "9ea9b390e199078346c32c2e25b750094c9bf2a026f6860f9d3bdc492772a57b"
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
