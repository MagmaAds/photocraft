# MagmaAds fork of PhotoCraft

An unofficial build of `photocraft-cli` from [storytold/photocraft](https://github.com/storytold/photocraft).
The default branch is `magma`: a PhotoCraft release tag plus the commits below.

## What we changed

- **Saves blobs over 1 GiB.** PhotoCraft 0.24.6 refuses to save a document with a blob over 1 GiB. All
  embedded smart objects of a PSB are one blob, so large PSBs fail. A save now refuses only a blob a load
  would refuse: over 4 GiB on 64-bit. As upstream, a save does not check the total, and a load stops at
  16 GiB of blobs and tiles, or earlier when memory and scratch space are short. Half of the fix is in
  `crates/format` here, half in the `magma` branch of
  [MagmaAds/craft-libs](https://github.com/MagmaAds/craft-libs).
- **craft-libs comes from our fork**, all its crates at one `rev`.
- **The version** ends in `-magma.N`.
- **Workflows.** Upstream's are removed. `.github/workflows/magma-cli.yml` builds only the CLI, for Linux
  x86_64 and macOS arm64, with the features and fonts of the official release. It has no Apple signing.

## Release

1. Push to `magma`. The workflow builds both archives and keeps them for 30 days.
2. Wait until that run is green: a tag on a commit without a green build publishes untested archives.
   Test the archives, then tag that commit `v<version>`, for example `v0.24.6-magma.1`, and push the tag.
   The workflow publishes those same archives and `SHA256SUMS.txt`.

For another build of the same PhotoCraft version, raise `N` first.

## Move to a newer PhotoCraft

1. Check whether upstream now saves blobs over 1 GiB. If so, drop the fork instead (below).
2. Find the craft-libs `rev` in the new release's `Cargo.toml`. In our craft-libs, start a branch at that
   commit, cherry-pick our fix and push it.
3. Here, start a branch at the new release tag and cherry-pick "Save documents with a blob over 1 GiB".
4. Replace the craft-libs URL and `rev` in every `Cargo.toml` (`git grep storytold/craft-libs`: the root,
   `crates/engine-core` and `crates/ipp`) and in `Cargo.lock`. `cargo metadata --locked` must pass, and
   `Cargo.lock` must name one craft-libs source.
5. Set the version to `<new version>-magma.1` in `Cargo.toml` and `Cargo.lock`.
6. Delete upstream's workflows and `dependabot.yml`, and bring over `magma-cli.yml` and this file. Set
   `CRAFT_FONTS_REF` to `craft-fonts-ref` of upstream's `release.yml`, and compare the runners and features.
7. Run `cargo test --release -p photocraft-format --test large_blob`, make the branch the new `magma`
   (keep the old one under its version's name), then release.

## When to drop the fork

When an official PhotoCraft release saves a document with a blob over 1 GiB. Point the tools that use
this build at the official CLI, then archive both forks.
