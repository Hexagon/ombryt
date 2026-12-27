# Written by scripts/packages.sh at every release. Change it there.
class Ombryt < Formula
  desc "Static site generator for documentation, blogs and other websites"
  homepage "https://ombryt.56k.guru/"
  license any_of: ["MIT", "Apache-2.0"]

  on_macos do
    on_arm do
      url "https://github.com/Hexagon/ombryt/releases/download/v0.9.0/ombryt-aarch64-apple-darwin.tar.gz"
      sha256 "ba67319f7d17d1f7ff1223110b596e41a1ee45d60824d1d9269a54356ad4adf9"
    end
    on_intel do
      url "https://github.com/Hexagon/ombryt/releases/download/v0.9.0/ombryt-x86_64-apple-darwin.tar.gz"
      sha256 "c68953d1787a6b3ededfddbda183b409971fe6b971a0437bfe0f89f75aea6f5d"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/Hexagon/ombryt/releases/download/v0.9.0/ombryt-aarch64-unknown-linux-musl.tar.gz"
      sha256 "1570b4b7bcb4c8fbf71f738fa420783262fedab57439caab702aa2cb703a9498"
    end
    on_intel do
      url "https://github.com/Hexagon/ombryt/releases/download/v0.9.0/ombryt-x86_64-unknown-linux-musl.tar.gz"
      sha256 "3756c7079c5b4dab81e08cdd82db2daf2f3a2b3a5fb3fc469040f1efd12345b9"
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
