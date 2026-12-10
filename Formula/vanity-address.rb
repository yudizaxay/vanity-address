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
  url "https://github.com/axayrsingh/vanity-address/archive/refs/tags/v0.8.3.tar.gz"
  sha256 "5e0b9eb83d77c014352b694b34d478b5edbc778853de54bedca2b741401bab76"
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
