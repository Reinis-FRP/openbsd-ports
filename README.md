# Private OpenBSD ports

This overlay adds ports to an existing OpenBSD ports tree. Use a builder with
the same OpenBSD release and architecture as the installation host, and a
matching ports tree and package mirror.

Tested on OpenBSD 8.0-release/amd64.

| Port | Package | Architecture | Contents |
| --- | --- | --- | --- |
| [net/agave](#netagave) | `agave-4.4.1p8` | amd64 | Solana CLI, key generation, local test validator, and optional Ledger support |
| [net/foundry](#netfoundry) | `foundry-cast-1.10.0p6`, `foundry-anvil-1.10.0p2`, `foundry-forge-1.10.0p0`, `foundry-chisel-1.10.0` | amd64 | Ethereum CLI, local node, contract build and test tools, and Solidity REPL |
| [net/iron-proxy](#netiron-proxy) | `iron-proxy-0.61.0p1` | amd64 | Egress proxy with host-bound credential injection, as used by Centaur |
| [net/iron-proxy-ramusnet](#netiron-proxy-ramusnet) | `iron-proxy-ramusnet-0.1.0p5` | amd64 (tested) | RamusNet accounting reads through iron-proxy |
| [lang/solidity](#langsolidity) | `solc0.8.39-0.8.39p0` (latest) | amd64 (tested) | Co-installable static Solidity compilers from 0.1.0 through 0.8.39 |
| [sysutils/ledger-access](#sysutilsledger-access) | `ledger-access-1.0` | amd64 (tested) | Optional Ledger device permissions for Agave and Cast |
| [devel/solana-platform-tools](#develsolana-platform-tools) | `solana-platform-tools-1.57` | amd64 | OpenBSD-hosted Rust cross compiler and Solana SBF target libraries |
| [devel/cargo-build-sbf](#develcargo-build-sbf) | `cargo-build-sbf-4.5.0` | amd64 | Cargo subcommands for building and testing Solana SBF programs |
| [devel/anchor-cli](#develanchor-cli) | `anchor-cli-1.2.2p0` | amd64 | Anchor CLI for building, testing and deploying Solana programs |

## Build a package

OpenBSD searches `/usr/ports/mystuff` for local ports by default. On a builder
where that directory does not yet exist, clone the overlay as your regular user.

```sh
overlay=/usr/ports/mystuff
doas mkdir -m 0755 "$overlay" &&
    doas chown "$(id -un):$(id -gn)" "$overlay" &&
    (umask 022 && git clone git@github.com:Reinis-FRP/openbsd-ports.git "$overlay")
```

If you already use `mystuff` for other ports, clone this repository elsewhere,
set `overlay` to its absolute path, and export
`PORTSDIR_PATH="/usr/ports:/usr/ports/mystuff:$overlay"`.

With `PORTS_PRIVSEP=Yes`, the fetch and build users (by default `_pfetch`
and `_pbuild`) need to read the checkout and traverse its parent directories.
For the `doas.conf` rules and the `fix-permissions` target, see
[bsd.port.mk(5), PORTS_PRIVSEP](https://man.openbsd.org/bsd.port.mk.5#PORTS_PRIVSEP).

The ports framework can build missing dependencies from source. To speed up a
clean build, you can preinstall any of the binary packages listed in the
port's section with `doas pkg_add`.

For eight parallel build jobs, set `MAKE_JOBS=8` in the builder’s `/etc/mk.conf`.
Choose the job count based on the online CPUs (`sysctl -n hw.ncpuonline`) and
available memory.

Check the port's build notes before starting. The following example builds Agave.

```sh
cd "$overlay/net/agave"
make build && make test && make package
```

The ports framework fetches and verifies the distfiles. After an overlay
update, `make clean` clears the port's work directory. If the current package
archive already exists, use `make clean && make repackage` for a fresh build.

## Install a package

Sign the package on the builder, including when installing it there. If the
builder needs its first package-signing key pair, generate it once with
`doas signify -Gns /etc/signify/my-pkg.sec -p /etc/signify/my-pkg.pub`.
This creates a passphrase-free private key that stays on the builder.
From the port directory, sign the archive at its build path. [pkg_sign(1)](https://man.openbsd.org/pkg_sign.1)

```sh
pkgfile=$(make show=PKGFILE)
doas pkg_sign -s signify2 -s /etc/signify/my-pkg.sec -o "$(dirname "$pkgfile")" "$pkgfile"
```

On the builder, install the signed archive directly. For another host,
copy the signed archive there, set `pkgfile` to its path, and provision
`/etc/signify/my-pkg.pub` through a trusted channel. On either host,
verify the signature and preview the installation before installing.

```sh
unset TRUSTED_PKG_PATH
signify -Vz -p /etc/signify/my-pkg.pub -x "$pkgfile" -m /dev/null &&
    pkg_add -n "$pkgfile" && doas pkg_add "$pkgfile"
```

The same commands upgrade an older revision of the same port. If you publish
the package in a repository on `PKG_PATH`, users can also update by name
with `doas pkg_add -u agave`, for example.

## net/agave

### Build considerations

Agave builds the three binaries from pinned sources with Cargo's `--frozen`
option. To preinstall its dependencies, run this in `net/agave` so bindgen
gets the LLVM version selected by the ports tree. `libusb1--` selects the
standard flavor.

```sh
llvm_port=/usr/ports/devel/llvm/$(make show=MODCLANG_VERSION)
doas pkg_add rust cargo-generate-vendor gmake protobuf zstd libhidapi \
    libusb1-- "$(make -C "$llvm_port" show=FULLPKGNAME)"
```

To check the package's library dependencies after packaging, run
`make port-lib-depends-check` and `make lib-depends-check`.

### Runtime notes

- **Ledger access.** For device permissions, see [sysutils/ledger-access](#sysutilsledger-access).
- **Local validator.** RPC, WebSocket, and faucet ports (TCP 8899, 8900, and
  9900 by default) listen on all IPv4 interfaces even with
  `--bind-address 127.0.0.1`. Restrict inbound access with PF when testing
  locally. If startup reports an allocation failure, check the shell's soft
  data limit. A 2 GiB limit has been sufficient for startup.
- **Off-chain signing.** With the Nano X Solana app 1.12.1, Agave 4.4.1's
  `solana sign-offchain-message` can print 64 Base58 `1` characters after
  the device rejects the message. That all-zero signature indicates failure.

### Smoke tests

After installation, run these scripts as a regular user from the checkout.
On a host without the overlay, copy the scripts from `net/agave/files/` and
pass the installed binary directory as their first argument.

```sh
cd "$overlay/net/agave"
sh files/smoke-test /usr/local/bin
sh files/validator-smoke-test /usr/local/bin
```

The first test prints the CLI and keygen versions and verifies a signature
using a temporary keypair. The second starts a disposable validator, waits
for slots to advance, and checks that a local faucet airdrop credits exactly
1,000,000,000 lamports. It stops the validator and removes its ledger on exit.

For an optional hardware check, unlock the Ledger, open its Solana app, and
run `solana-keygen pubkey usb://ledger` from the account configured for Ledger
access. A successful read prints the wallet's public key.

## net/foundry

To preinstall build dependencies, run this in `net/foundry`.

```sh
llvm_port=/usr/ports/devel/llvm/$(make show=MODCLANG_VERSION)
doas pkg_add rust cargo-generate-vendor cmake-core gmake python%3 sqlite3 zstd \
    libusb1-- "$(make -C "$llvm_port" show=FULLPKGNAME)"
```

Cast, Anvil, Forge and Chisel build together and install separately. Select an
archive with `make show=PKGFILE-<tool>`, for example `make show=PKGFILE-chisel`.
Chisel and the Forge regression test use the [Solidity 0.8.39 package](#langsolidity).

With [Ledger access](#sysutilsledger-access) configured, open the Ethereum
app on the device and run `cast wallet address --ledger` as your regular user.

## net/iron-proxy

The only build dependency to preinstall is `unzip`. Either flavor works.
To install the standard flavor, run this command.

```sh
doas pkg_add unzip--
```

This port builds Centaur's pinned iron-proxy release with a checksummed
OpenBSD/amd64 Go 1.27.3 toolchain in the ports work directory. All Go
modules are fetched as distfiles. The package installs the proxy binary,
an `iron_proxy` rc.d service and a loopback-only sample configuration.
The overlay assigns UID and GID 990 to the dedicated `_ironproxy` account.

After installation, see `/usr/local/share/doc/pkg-readmes/iron-proxy`
for CA setup, allowed destinations and client settings.

## net/iron-proxy-ramusnet

To preinstall Go and the standard unzip flavor, run this command.

```sh
doas pkg_add go unzip--
```

This port builds the tagged RamusNet extension with the OpenBSD Go ports
module. Run `make package` in `net/iron-proxy-ramusnet` to fetch the
checksummed sources and build the package.

The package installs the `ramusnet_session` rc.d service and a Python
helper for listing workspaces. The daemon runs as `_ramusnet` (UID/GID
991) and grants helper access to `_ramusread` (GID 992).

After installation, see `/usr/local/share/doc/pkg-readmes/iron-proxy-ramusnet`
for credentials, helper access and proxy configuration.

## lang/solidity

Build the release your project needs from `lang/solidity/<version>`.
The latest packaged compiler is **0.8.39**.

To preinstall the build dependencies for all versions, run this command.

```sh
doas pkg_add cmake-core ninja boost bzip2
```

Each package installs `/usr/local/bin/solc-<version>`. For 0.4.11 and later,
`forge test --offline` finds the version required by the pragma or
`foundry.toml` on `PATH`. Invoke earlier compilers directly.

## sysutils/ledger-access

Install this optional package once for Agave and Cast to grant the `ledgerusb`
group access to supported Ledger devices. To choose another group, set
`LEDGER_GROUP` in the builder’s `/etc/mk.conf`. Hook and boot rescan setup are
documented in `/usr/local/share/doc/pkg-readmes/ledger-access`.
[Package README](sysutils/ledger-access/pkg/README)

## devel/solana-platform-tools

This port builds Anza's v1.57 SBF compiler and target libraries.
You can preinstall its build dependencies with this command.

```sh
doas pkg_add rust cargo-generate-vendor cmake-core ninja gmake bash \
    python%3 libarchive xz curl
```

## devel/cargo-build-sbf

You can preinstall the build dependencies for the two Cargo subcommands.

```sh
doas pkg_add rust cargo-generate-vendor
```

Install the signed [solana-platform-tools](#develsolana-platform-tools) package
before testing or using the subcommands. Running `make test` in
`devel/cargo-build-sbf` invokes `cargo test-sbf --tools-version v1.57 --arch v3`
on the bundled fixture. Its host-side test loads the generated `.so` and
executes it in the Solana bytecode interpreter.

After installation, build the Solana Foundation's native Hello Solana example
from a scratch directory.

```sh
git clone --depth 1 --revision=b8008ebc18d6523f3d4559f0a034766f13e72ddb \
    https://github.com/solana-foundation/program-examples.git
cd program-examples/basics/hello-solana/native
cargo build-sbf --tools-version v1.57 --arch v3 \
    --manifest-path program/Cargo.toml --sbf-out-dir out
```

A successful build produces `out/hello_solana_program.so`.

## devel/anchor-cli

### Build considerations

Anchor builds offline from the v1.2.2 workspace and its locked crates.
You can preinstall its build dependencies with this command.

```sh
doas pkg_add rust cargo-generate-vendor oniguruma zstd
```

### Runtime notes

The CLI uses cargo-build-sbf 4.5.0 with platform-tools 1.57 (architecture v3), Agave
4.4.1 for localnet, host Cargo for IDL generation, and Bash for test scripts.
Leave `RUSTUP_TOOLCHAIN` unset when using packaged Rust.
The debugger can resolve project sources. The packaged SBF compiler omits
the Rust standard-library sources.

New projects resolve their own Cargo and npm dependencies on first use.
Keep `anchor-lang`, `anchor-spl` and `@anchor-lang/core` in the manifests
of projects that use them. The default LiteSVM template uses Rust tests.

### Smoke tests

Both smoke tests use jq. The validator test also uses Node and npm.

Run each check as a regular user with several GiB free in `TMPDIR`. For
the validator test, restrict inbound access as described under
[net/agave](#netagave). Both tests use temporary wallets and workspaces.

```sh
cd "$overlay/devel/anchor-cli"
export PATH="$(make show=WRKINST)/usr/local/bin:$PATH"
sh files/smoke-test litesvm
sh files/smoke-test validator
```

Both commands check the SBF program, IDL and TypeScript types. The first
runs the generated LiteSVM instruction test. The second starts Agave with
`anchor test --validator legacy`, deploys over loopback and checks that
the counter advances from zero to one.
