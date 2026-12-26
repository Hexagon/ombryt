# Written by scripts/packages.sh at every release. Change it there.
class Ombryt < Formula
  desc "Static site generator for documentation, blogs and other websites"
  homepage "https://ombryt.56k.guru/"
  license any_of: ["MIT", "Apache-2.0"]

  on_macos do
    on_arm do
      url "https://github.com/Hexagon/ombryt/releases/download/v0.6.0/ombryt-aarch64-apple-darwin.tar.gz"
      sha256 "e7737ff97f2fa9f29096703e4885d57f048135a6f1659f95aeebd4db9e181950"
    end
    on_intel do
      url "https://github.com/Hexagon/ombryt/releases/download/v0.6.0/ombryt-x86_64-apple-darwin.tar.gz"
      sha256 "d3772aeb8643bf682f1ffb996f8af11a3e58868dc7e7cbe86d9f39d41f03da22"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/Hexagon/ombryt/releases/download/v0.6.0/ombryt-aarch64-unknown-linux-musl.tar.gz"
      sha256 "4c173e32f4b29266bc1e9fd3e06665dc353838b80b98be5b4d53b42273de01fe"
    end
    on_intel do
      url "https://github.com/Hexagon/ombryt/releases/download/v0.6.0/ombryt-x86_64-unknown-linux-musl.tar.gz"
      sha256 "bb3ae50f8dc31942bc4fd445833e1091b269c893a651c6c2aa5d686994bac446"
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
