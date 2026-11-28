cask "xdfterminal" do
  version "@VERSION@"
  sha256 "@DMG_SHA256@"

  url "https://github.com/FZXDF-Open-Source/XDFTerminal/releases/download/v#{version}/XDFterminal-#{version}.dmg"
  name "XDFterminal"
  desc "Terminal on GPUI and Ely components"
  homepage "https://github.com/FZXDF-Open-Source/XDFTerminal"

  livecheck do
    url :url
    strategy :github_latest
  end

  auto_updates true
  depends_on arch: :arm64
  depends_on :macos

  app "XDFterminal.app"

  zap trash: [
    "~/Library/Application Support/XDFTerminal",
    "~/Library/Saved Application State/com.fzxdf.xdfterminal.savedState",
  ]
end
