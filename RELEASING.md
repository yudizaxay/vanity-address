# Releasing

Maintainers cut releases by pushing a version tag. GitHub Actions builds binaries and publishes a GitHub Release automatically.

## One-command release

After bumping versions in all packages and adding the `CHANGELOG.md` section, commit and run:

```bash
./scripts/release.sh --dry-run   # preflight + plan, changes nothing
./scripts/release.sh             # push main → CI → tag → Release workflow → Homebrew → crates.io → npm
```

Each stage waits for the previous one to succeed. It is idempotent — after a failure fix the
problem and re-run the same command. Options: `--yes`, `--skip-local`, `--skip-npm`, optional explicit version.
Requires `gh` auth, `cargo`/`npm` logins, `wasm-pack`, and the tap repo at `../homebrew-tap`.

## Checklist (manual reference)

1. Ensure `main` is green on CI (`make check-ci` or see README)
2. Bump version in **all** packages (keep in sync):
   - `vanity-core/Cargo.toml`
   - `vanity-address/Cargo.toml`
   - `vanity-app/package.json`
   - `vanity-app/src-tauri/Cargo.toml`
   - `vanity-app/src-tauri/tauri.conf.json`
   - `npm/*/package.json` (or let `prepare-npm.sh` set versions)
   - `vanity-address/src/banner.rs`, `vanity-app/index.html`, demo SVGs
3. Update `CHANGELOG.md` with the new version section
4. Update Homebrew formula: `./scripts/update-homebrew-formula.sh X.Y.Z` (see [docs/HOMEBREW.md](docs/HOMEBREW.md))
5. Commit, push to `main`
6. Create and push the tag:

```bash
git tag -a v0.3.7 -m "v0.3.7"
git push origin v0.3.7
```

7. Watch the [Release workflow](https://github.com/axayrsingh/vanity-address/actions/workflows/release.yml)
8. Verify assets on the [Releases](https://github.com/axayrsingh/vanity-address/releases) page
9. Publish crates.io (`vanity-core` then `vanity-address`)
10. Build the SDK's wasm artifacts: `./scripts/build-wasm.sh` (writes into
    `npm/vanity-address/wasm/` — required before packing/publishing since
    the SDK entry points load these at runtime).
11. Sync Homebrew tap: `./scripts/sync-homebrew-tap.sh --push "vanity-address X.Y.Z"`
12. Publish npm: `./scripts/prepare-npm.sh X.Y.Z` then `./scripts/publish-npm.sh` (see [docs/NPM.md](docs/NPM.md))

## Release assets

| Asset on GitHub | Who should download |
| --------------- | ------------------- |
| `VanityAddress-<ver>-Mac-AppleSilicon-Desktop.dmg` | Mac M1–M4 — desktop app |
| `VanityAddress-<ver>-Windows-Desktop.exe` | Windows 10/11 — desktop app (NSIS installer) |
| `VanityAddress-<ver>-Mac-AppleSilicon-CLI.tar.gz` | Mac M1–M4 — terminal |
| `VanityAddress-<ver>-Mac-Intel-CLI.tar.gz` | Intel Mac — terminal |
| `VanityAddress-<ver>-Windows-CLI.zip` | Windows — terminal |
| `VanityAddress-<ver>-Linux-CLI.tar.gz` | Linux — terminal |

Each binary has a matching `.sha256` checksum file (optional).

## Archive contents (CLI)

- `vanity-address` binary (or `vanity-address.exe` on Windows)
- `README.md`
- `LICENSE`
- `SECURITY.md`

## Homebrew

Full guide: [docs/HOMEBREW.md](docs/HOMEBREW.md)

After tagging `vX.Y.Z`:

```bash
./scripts/update-homebrew-formula.sh X.Y.Z
git add Formula/vanity-address.rb
```

**One-time:** create GitHub repo `axayrsingh/homebrew-tap`, clone to `../homebrew-tap`, then after each release:

```bash
./scripts/sync-homebrew-tap.sh --push "vanity-address X.Y.Z"
```

Users install via tap:

```bash
brew tap axayrsingh/tap
brew trust axayrsingh/tap
brew install vanity-address
```

Local test without tap:

```bash
brew install --build-from-source ./Formula/vanity-address.rb
```

## Publishing to npm

Full guide: [docs/NPM.md](docs/NPM.md)

After GitHub Release CLI assets exist for `vX.Y.Z`:

```bash
./scripts/prepare-npm.sh X.Y.Z
./scripts/publish-npm.sh --dry-run
./scripts/publish-npm.sh
```

Requires `npm login`. Publishes four platform packages, then main `vanity-address`.

## Publishing to crates.io

1. Create an API token at [crates.io/settings/tokens](https://crates.io/settings/tokens)
2. Log in locally:

```bash
cargo login
# paste the token when prompted
```

3. Commit the version bump, then publish **`vanity-core` first**, wait ~1 minute for the index, then **`vanity-address`**:

```bash
cargo publish -p vanity-core
# wait until https://crates.io/crates/vanity-core shows the new version
cargo publish -p vanity-address
```

Users can then install with:

```bash
cargo install vanity-address
```

## Notes

- Tags must match `v*` (e.g. `v0.3.7`) to trigger the workflow
- **CI green ≠ Release published** — push to `main` only runs CI; Release runs on **tag push** or manual dispatch
- **Manual release (no tag push):** Actions → **Release** → **Run workflow** → enter version `0.3.7` → Run
- After CI fixes, **move the tag** to the latest commit or run workflow manually from `main`:
  ```bash
  git tag -fa v0.3.7 -m "v0.3.7"
  git push origin v0.3.7 --force   # requires axayrsingh account
  ```
- Desktop `.dmg` is built on macOS arm64 runners; Windows desktop NSIS `.exe` on `windows-latest`
- Intel macOS CLI is cross-compiled on `macos-latest` with `x86_64-apple-darwin`
- Linux builds target `x86_64-unknown-linux-gnu` (glibc)
