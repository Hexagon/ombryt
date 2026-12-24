# Written by scripts/packages.sh at every release. Change it there.
class Ombryt < Formula
  desc "Static site generator for blogs and documentation"
  homepage "https://ombryt.56k.guru/"
  license any_of: ["MIT", "Apache-2.0"]

  on_macos do
    on_arm do
      url "https://github.com/Hexagon/ombryt/releases/download/v0.4.1/ombryt-aarch64-apple-darwin.tar.gz"
      sha256 "f9a45ea49f9a1668564ef9e611f7686873d35cff3752e1feb5e26c9d5a51652c"
    end
    on_intel do
      url "https://github.com/Hexagon/ombryt/releases/download/v0.4.1/ombryt-x86_64-apple-darwin.tar.gz"
      sha256 "41a4ed7991b45b0f4556d1bddeb60de79207dc9bc9cdefb691e2c9073ed6e377"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/Hexagon/ombryt/releases/download/v0.4.1/ombryt-aarch64-unknown-linux-musl.tar.gz"
      sha256 "a7a83910d69559afaafb9985e99358a183cfeb41e01ab5330b3443b191d05d1c"
    end
    on_intel do
      url "https://github.com/Hexagon/ombryt/releases/download/v0.4.1/ombryt-x86_64-unknown-linux-musl.tar.gz"
      sha256 "f3f017c21071a8b1f1caff651fcae5ec7ba38c8cd19fe6934c5ea48157172185"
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
