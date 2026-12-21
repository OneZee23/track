cask "track" do
  version "0.3.0"
  sha256 "99eb84d1cee7b24c274b7b6ccf24babbe7d0c2e12128a365ecb822e23b87b271"

  url "https://github.com/OneZee23/track/releases/download/v#{version}/Track-#{version}-macos-arm64.zip"
  name "Track"
  desc "Local-first Kanban board & MCP server for AI agents"
  homepage "https://github.com/OneZee23/track"

  depends_on arch: :arm64
  depends_on macos: ">= :monterey"

  app "Track.app"
  binary "#{appdir}/Track.app/Contents/MacOS/trk"

  caveats <<~EOS
    Track is currently distributed without an Apple Developer ID signature or notarization.
    On first launch, macOS Gatekeeper may block the app.
    Open System Settings -> Privacy & Security and click "Open Anyway".

    Your local database is stored in:
      ~/Library/Application Support/Track/track.db
    and is preserved when uninstalling or upgrading Track.
  EOS
end
