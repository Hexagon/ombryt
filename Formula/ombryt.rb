# Written by scripts/packages.sh at every release. Change it there.
class Ombryt < Formula
  desc "Static site generator for blogs and documentation"
  homepage "https://ombryt.56k.guru/"
  license any_of: ["MIT", "Apache-2.0"]

  on_macos do
    on_arm do
      url "https://github.com/Hexagon/ombryt/releases/download/v0.4.0/ombryt-aarch64-apple-darwin.tar.gz"
      sha256 "ffd199bc01a97b0bef61b850215a1b81988a769b2c573ddf0717984f1ad99be4"
    end
    on_intel do
      url "https://github.com/Hexagon/ombryt/releases/download/v0.4.0/ombryt-x86_64-apple-darwin.tar.gz"
      sha256 "077d90fef5c6152fbbc9061205898433f471112a1ca74c3256312d6dc9ecc601"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/Hexagon/ombryt/releases/download/v0.4.0/ombryt-aarch64-unknown-linux-musl.tar.gz"
      sha256 "ec48f93a1fd0190f146cf178a64327e68aa269fac5a36f96b723220f5fd9c545"
    end
    on_intel do
      url "https://github.com/Hexagon/ombryt/releases/download/v0.4.0/ombryt-x86_64-unknown-linux-musl.tar.gz"
      sha256 "1f346436e7c8ad1be656611d89914c3be70b376ee14b1c11183f40141bee18d5"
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
