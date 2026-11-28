# Packaging mu downloads

The public downloads live under `static/downloads/mu/<commit>/` and are served by
mg-server at `/static/downloads/mu/<commit>/`. Keep each commit's archives in
place so published links do not change. The source and binaries in one directory
must come from the same mu commit. The wiki's install section names the snapshot
and links to its archives and checksum file.

From this repository, with a clean, committed mu checkout and Rust installed:

```sh
rustup target add x86_64-unknown-linux-musl
bash scripts/package-mu.sh /path/to/mu COMMIT x86_64-unknown-linux-musl static/downloads/mu
```

The script creates a source archive, binary archive and `SHA256SUMS`. It excludes
mu's external `docs/wiki` symlink from the source archive and refuses to replace
an existing archive with different bytes. Verify the extracted source builds and
the binary runs; update the wiki links and the download-route test for a new
snapshot. Commit the archives and source changes together. A server deployment
must actually copy `static/downloads` as well as the wiki content.

For macOS, run the same script on the Mac with either `aarch64-apple-darwin` or
`x86_64-apple-darwin` as the target and the exact same mu commit. Transfer the
resulting binary archive here, verify its checksum and architecture, then add it
to the corresponding directory, regenerate `SHA256SUMS`, and add its link and
installation instructions. Test the binary on a matching Mac before publishing;
notarization and Gatekeeper behavior are not verified by the packaging script.
