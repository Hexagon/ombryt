# Written by scripts/packages.sh at every release. Change it there.
class Ombryt < Formula
  desc "Static site generator for documentation, blogs and other websites"
  homepage "https://ombryt.56k.guru/"
  license any_of: ["MIT", "Apache-2.0"]

  on_macos do
    on_arm do
      url "https://github.com/Hexagon/ombryt/releases/download/v0.8.0/ombryt-aarch64-apple-darwin.tar.gz"
      sha256 "437829c99a6143a3b02d04da6565aab17b1cd7bd5c8b3cb61748d8406949d9b7"
    end
    on_intel do
      url "https://github.com/Hexagon/ombryt/releases/download/v0.8.0/ombryt-x86_64-apple-darwin.tar.gz"
      sha256 "a30a5424ce0cd06d4a53b103c859174a837a5908d7378559a933158539a7ad0e"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/Hexagon/ombryt/releases/download/v0.8.0/ombryt-aarch64-unknown-linux-musl.tar.gz"
      sha256 "e6e429dc6a7476b14821ea895e8ba4e8cdb8b83b831f6f9956ed7fc0b86d38f1"
    end
    on_intel do
      url "https://github.com/Hexagon/ombryt/releases/download/v0.8.0/ombryt-x86_64-unknown-linux-musl.tar.gz"
      sha256 "5d74de1e25b3939979a789cf736776fd64d49c4679e984a5ae7d334d97b21263"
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
