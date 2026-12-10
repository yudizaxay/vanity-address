# npm distribution (CLI)

Publish the **vanity-address** CLI on [npmjs.com](https://www.npmjs.com) so users can run:

```bash
npx vanity-address
npm install -g vanity-address
```

This is a **binary wrapper** (not a JS library). It does not compile Rust. Platform packages ship the same CLI binaries as [GitHub Releases](https://github.com/axayrsingh/vanity-address/releases).

Guides: [vanity-address.online/chains](https://vanity-address.online/chains/). No install? Same engine in the browser: [vanity-address.online/generate](https://vanity-address.online/generate/). Package `homepage` is `https://vanity-address.online/`.

`vanity-app/` stays `private` — desktop app is **not** published to npm.

---

## For users

```bash
npx vanity-address
npx vanity-address --chain sol --suffix axay
npm install -g vanity-address
vanity-address --version
```

Requires **Node.js 18+**. Supported platforms:

| npm package | Platform |
| ----------- | -------- |
| `vanity-address-darwin-arm64` | macOS Apple Silicon |
| `vanity-address-darwin-x64` | macOS Intel |
| `vanity-address-linux-x64` | Linux x86_64 |
| `vanity-address-win32-x64` | Windows x64 |

---

## Programmatic API

The **vanity-address** package ships a **WASM SDK** alongside the CLI — all 49
chains, in-process (no subprocess). On Node it uses a **multi-core
`worker_threads` pool** by default.

Highlights (v0.6+):

- `generateAddress()` / `generateAddresses({ count })`
- `contains` + `*` wildcards (same as CLI)
- `estimateDifficulty()`, `validatePattern()`, `listChains()`, `listDeployModes()`, `isValidChain()`
- Deploy modes: `evm-contract`, `trx-contract`, `sol-mint`, `create2` (`deployer` + `initCodeHash`)
- `wallet.privateKey`, rich `onProgress`, `timeoutMs`, `workers`

See [docs/SDK.md](SDK.md) for the full API and
[npm/vanity-address/README.md](../npm/vanity-address/README.md#programmatic-api)
for a short npm-oriented summary.

The SDK's WebAssembly artifacts (`npm/vanity-address/wasm/`) are pre-built before publishing, not compiled on `npm install`. Build them locally with:

```bash
./scripts/build-wasm.sh
```

This is required as part of the release process (see [RELEASING.md](../RELEASING.md), step 10) before running `prepare-npm.sh`.

---

## Package layout

```text
npm/
├── vanity-address/                 # main — bin shim + optionalDependencies
├── vanity-address-darwin-arm64/
├── vanity-address-darwin-x64/
├── vanity-address-linux-x64/
└── vanity-address-win32-x64/
```

Main package `bin/cli.js` resolves the matching optional package and `spawn`s the native binary. **No `postinstall` script.**

Native binaries are **not** committed — filled by `scripts/prepare-npm.sh`.

---

## For maintainers

### One-time

```bash
npm login
# or: export NPM_TOKEN=...
```

### Every release (after GitHub Release assets exist for tag `vX.Y.Z`)

1. Bump versions in sync (Cargo, app, **and** `npm/*/package.json` — or let prepare script set npm versions):

```bash
./scripts/prepare-npm.sh X.Y.Z
```

2. Dry-run:

```bash
./scripts/publish-npm.sh --dry-run
```

3. Publish (platform packages first, then main):

```bash
./scripts/publish-npm.sh
```

**Docs/metadata-only patch** (no new CLI binaries / no new GitHub Release): bump only `npm/vanity-address/package.json` (leave `optionalDependencies` on the last released binary version), then:

```bash
./scripts/publish-npm.sh --main-only --dry-run
./scripts/publish-npm.sh --main-only
```

### Local smoke test (after prepare)

```bash
./scripts/prepare-npm.sh 0.4.1
cd npm/vanity-address
npm pack
# On matching platform, link platform package:
npm install ../vanity-address-darwin-arm64   # example
node bin/cli.js --version
```

Or:

```bash
npm install -g ./npm/vanity-address
# with platform package installed as optional dep from local paths during test
```

---

## Release checklist add-on

After step “GitHub Release assets verified”:

10. `./scripts/prepare-npm.sh X.Y.Z`
11. `./scripts/publish-npm.sh`

Keep npm version = CLI version (`0.4.1`).

---

## Related

- [INSTALL.md](INSTALL.md)
- [SDK.md](SDK.md) — programmatic API setup/usage
- [RELEASING.md](../RELEASING.md)
- [AGENTS.md](../AGENTS.md)
