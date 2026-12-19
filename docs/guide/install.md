# Install

mandible runs on Linux and macOS, on x86_64 and arm64. Windows is not supported: the limits on what mandible runs
rely on POSIX process groups, and Windows tools have help conventions mandible does not read.

## Homebrew

For macOS and Linux:

```console
brew install as-foss/mandible/mandible
```

Update with `brew upgrade mandible`.

## Debian and Ubuntu

The signed apt repository has amd64 and arm64 packages. Add it once:

```console
sudo curl -fsSL https://as-foss.github.io/mandible-apt/mandible-archive-keyring.gpg \
  -o /usr/share/keyrings/mandible-archive-keyring.gpg
sudo tee /etc/apt/sources.list.d/mandible.sources >/dev/null <<'EOF'
Types: deb
URIs: https://as-foss.github.io/mandible-apt
Suites: stable
Components: main
Architectures: amd64 arm64
Signed-By: /usr/share/keyrings/mandible-archive-keyring.gpg
EOF
sudo apt-get update && sudo apt-get install mandible
```

After that, `sudo apt-get update && sudo apt-get upgrade` updates it. To remove the repository too, delete the two
files the commands above created.

## Fedora and EPEL

```console
sudo dnf copr enable as-foss/mandible
sudo dnf install mandible
```

Updates come with `sudo dnf upgrade`.

## Nix

The `latest` branch always points at the newest release, never at unreleased work. Run mandible without installing it:

```console
nix run github:AS-FOSS/mandible/latest
```

Install it, and update it later:

```console
nix profile add github:AS-FOSS/mandible/latest
nix profile upgrade mandible
```

In a flake, add the input and then the package:

```nix
inputs.mandible.url = "github:AS-FOSS/mandible/latest";
# in environment.systemPackages or home.packages:
inputs.mandible.packages.${pkgs.stdenv.hostPlatform.system}.default
```

`flake.lock` keeps the version you have until you update the input. Rebuilding alone does not look for a new release:

```console
nix flake update mandible
```

Then rebuild as usual. `nix flake update` with no name updates every input.

To stay on one version, use its tag instead of `latest`:

```nix
inputs.mandible.url = "github:AS-FOSS/mandible/v0.9.1";
```

`github:AS-FOSS/mandible`, with nothing after it, follows `main`, including unreleased work.

## Cargo

```console
cargo binstall mandible   # downloads the released binary
cargo install mandible    # builds it, with Rust 1.88 or newer
```

Cargo installs no man page and no shell completions. [Shell Integration](shell.md) has the one command that adds them.

## Direct Download

Every [release](https://github.com/AS-FOSS/mandible/releases/latest) has standalone binaries, `.deb` and `.rpm`
packages, each with a `.sha256` file to check it against.
