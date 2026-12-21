class Trk < Formula
  desc "Headless local-first Kanban web server & MCP server for AI agents"
  homepage "https://github.com/OneZee23/track"
  url "https://github.com/OneZee23/track/archive/refs/tags/v0.3.0.tar.gz"
  sha256 "PLACEHOLDER_UPDATE_AFTER_TAG"
  license "MIT"
  head "https://github.com/OneZee23/track.git", branch: "main"

  depends_on "rust" => :build

  def install
    system "cargo", "install", "--locked", "--no-default-features", *std_cargo_args
  end

  def caveats
    <<~EOS
      This formula installs the headless `trk` server & MCP CLI only.
      For the native macOS desktop app (which also links `trk`), install the cask instead:
        brew install --cask OneZee23/tap/track
    EOS
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/trk --version")
  end
end
