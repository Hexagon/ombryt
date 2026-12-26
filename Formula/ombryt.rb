# Written by scripts/packages.sh at every release. Change it there.
class Ombryt < Formula
  desc "Static site generator for blogs and documentation"
  homepage "https://ombryt.56k.guru/"
  license any_of: ["MIT", "Apache-2.0"]

  on_macos do
    on_arm do
      url "https://github.com/Hexagon/ombryt/releases/download/v0.5.0/ombryt-aarch64-apple-darwin.tar.gz"
      sha256 "0655f12cc1918d5692fa0eba1920464d77e81a0e1513ccfc49ea6da2d4bd6c0b"
    end
    on_intel do
      url "https://github.com/Hexagon/ombryt/releases/download/v0.5.0/ombryt-x86_64-apple-darwin.tar.gz"
      sha256 "f121c194bdd7e71d31af5367c119be5dc1cb0e5b28ab95662225330c23180307"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/Hexagon/ombryt/releases/download/v0.5.0/ombryt-aarch64-unknown-linux-musl.tar.gz"
      sha256 "62879785ba5815f9b2feb2d3da7995f8206564ad6fd7e0fa7f0b34e473df9555"
    end
    on_intel do
      url "https://github.com/Hexagon/ombryt/releases/download/v0.5.0/ombryt-x86_64-unknown-linux-musl.tar.gz"
      sha256 "1e3fb434c7550a8bab6223a6c5cce513a98031a364d6aa5b33a09bb932c70a9c"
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
