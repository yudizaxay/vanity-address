# Homebrew formula for vanity-address CLI
#
# End users (after tap is published):
#   brew tap axayrsingh/tap
#   brew trust axayrsingh/tap
#   brew install vanity-address
#
# From this repo (no tap):
#   brew install --build-from-source ./Formula/vanity-address.rb
#
# Maintainers: ./scripts/update-homebrew-formula.sh 0.3.7   (tag must exist on GitHub first)
# See docs/HOMEBREW.md

class VanityAddress < Formula
  desc "Fast, local multi-chain vanity address generator"
  homepage "https://vanity-address.online/"
  url "https://github.com/axayrsingh/vanity-address/archive/refs/tags/v0.8.2.tar.gz"
  sha256 "36ba5400cde47c3a5ca5688b57867462fb3a89ac936b7a69b134e7d1106843a8"
  license "MIT"
  head "https://github.com/axayrsingh/vanity-address.git", branch: "main"

  depends_on "rust" => :build

  def install
    system "cargo", "install", *std_cargo_args(path: "vanity-address")
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/vanity-address --version")
    assert_match "vanity-address", shell_output("#{bin}/vanity-address --help")
  end
end
