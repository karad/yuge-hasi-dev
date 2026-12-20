# Release guide

Run commands from the repository root. A workspace version change alone does
not publish a tag, a GitHub release, or a Homebrew update. Check the published
tag and Formula before describing a version as available to users.

This guide describes the manual publication flow. Do not publish credentials,
SSH keys, device addresses, or private build artifacts.

The supported host environment is macOS 26 Tahoe or later on Apple Silicon.
Do not describe Intel Macs or earlier macOS releases as supported in release
notes or the Homebrew formula.

## macOS signing policy

The initial Homebrew source-build release does not require macOS code signing
or notarization. If this project later distributes prebuilt macOS binaries,
each distributed binary must be signed with a Developer ID and notarized by
Apple before publication.

## Initial repository publication (historical setup)

Create `karad/yuge-hasi-dev` on GitHub, then run these commands locally after
reviewing the working tree:

```sh
git add -A
git commit -m "Prepare Yuge Hasi Devkit for public release"
git branch -M main
git remote add origin https://github.com/karad/yuge-hasi-dev.git
git push -u origin main
```

## Prepare a source release

1. Keep the workspace version, workspace package entries in `Cargo.lock`, and
   `.agents/plugins/yuge-hasi-devkit/.codex-plugin/plugin.json` version aligned.
   Record the release changes and date in `CHANGELOG.md`, and update the README
   and usage guides to reflect whether the version has been published.
   Follow Semantic Versioning: increment MAJOR for incompatible command or
   behavior changes, MINOR for backward-compatible features, and PATCH for
   backward-compatible fixes.
2. Run `sh scripts/build-devkit.sh`.
3. Commit the version change, create an annotated tag such as `v0.2.0`, and
   push the commit and tag.

A version bump in a local checkout is release preparation only. Publish only
after the release has been explicitly authorized. GitHub provides a source
archive for the public tag; Homebrew builds the CLI from that archive. A GitHub
Release page may describe the changes, but no prebuilt binary is required for
this source-build flow.

## Source release flow

```text
Finish and review the release commit in karad/yuge-hasi-dev
    -> Push the vVERSION tag
    -> Download that tag's source archive and calculate its SHA-256
    -> Commit Formula/yuge-hasi.rb to karad/homebrew-yuge-hasi
    -> Run brew audit and verify brew install in a clean environment
```

The source archive checksum belongs in the Homebrew formula. A checksum for a
distributed macOS binary is not needed until this project publishes prebuilt
binaries or bottles.

## Homebrew tap

Update `Formula/yuge-hasi.rb` in the separate `karad/homebrew-yuge-hasi`
repository. Replace `VERSION` and `SHA256` only after the corresponding source
tag has been published. Do not point the Formula at an unpublished tag:

```ruby
class YugeHasi < Formula
  desc "Deploy game builds from macOS to SteamOS developer devices"
  homepage "https://github.com/karad/yuge-hasi-dev"
  url "https://github.com/karad/yuge-hasi-dev/archive/refs/tags/vVERSION.tar.gz"
  sha256 "SHA256"
  license "MIT"

  depends_on "rust" => :build

  def fetch
    system "cargo", "fetch", *std_cargo_fetch_args
  end

  def install
    system "cargo", "install", *std_cargo_args(path: "crates/devkit")
  end

  test do
    assert_match "Usage: yuge-hasi devkit", shell_output("#{bin}/yuge-hasi devkit --help")
  end
end
```

Calculate the archive checksum with `shasum -a 256 <downloaded-archive>`, then
run `brew audit --strict --online karad/yuge-hasi` and install
it in a clean environment before publishing the tap commit.

## Codex Plugin

After the tag is public, users add the marketplace with:

```sh
codex plugin marketplace add karad/yuge-hasi-dev --ref vVERSION --sparse .agents/plugins
```

They then choose **Yuge Hasi Devkit** in the Codex Plugins screen and select
**Install**. Test this process from a clean Codex profile before announcing the
release.
