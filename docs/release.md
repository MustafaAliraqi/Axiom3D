# Desktop release process

Axiom3D desktop packages are built for Linux, Windows and macOS by
.github/workflows/desktop-release.yml.

- A push to main that changes desktop, agent-runtime, Blender-host or release
  workflow code builds all three platforms and uploads CI artifacts. It does
  not publish a GitHub Release.
- A version tag matching v* triggers the same three-platform build matrix.
  Only after all matrix jobs succeed does one publisher job download the three
  platform artifacts and attach installer files to a single GitHub Release.
- A branch named release/vX.Y.Z or release/vX.Y.Z-suffix also triggers the
  matrix and publisher. The publisher creates the matching vX.Y.Z tag from that
  branch commit; a suffix such as -alpha.1 marks it as a prerelease. This lets
  the release be prepared through a normal branch update without racing the
  platform build jobs.
- A tag containing a hyphen (for example, v0.1.0-rc.1) is marked as a prerelease.
- Installer assets are restricted to MSI/EXE, DMG, DEB/RPM and AppImage files;
  application bundle internals are not uploaded as individual release assets.

The first successful all-platform package build was
[workflow run 49706208468](https://github.com/MustafaAliraqi/Axiom3D/actions/runs/49706208468).
It produced Axiom3D-windows, Axiom3D-macos and Axiom3D-linux artifacts. That run
verified the Blender desktop host but predates the initial provider-backed
Ask Agent integration; the latest source must pass the matrix again before a
release tag is created.

No published release is claimed until the tag-triggered publisher job completes.
