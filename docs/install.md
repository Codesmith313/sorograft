# Install

sorograft is a single Rust binary. It needs Rust 1.91 or later.

```sh
cargo install --locked --git https://github.com/sorograft-labs/sorograft
sorograft --version
```

From a clone:

```sh
git clone https://github.com/sorograft-labs/sorograft
cd sorograft
cargo install --locked --path .
```

Prebuilt binaries and a crates.io release will follow the first tagged version.

## Shell completions

```sh
# zsh: put it on your $fpath
sorograft completions zsh > ~/.zfunc/_sorograft
# bash
sorograft completions bash > ~/.local/share/bash-completion/completions/sorograft
# fish
sorograft completions fish > ~/.config/fish/completions/sorograft.fish
# PowerShell: add to your profile
sorograft completions powershell | Out-String | Invoke-Expression
```

## Getting the two wasm files

**The new build:** `stellar contract build` writes it to `target/wasm32v1-none/release/<name>.wasm`.

**The deployed build:** fetch it from the network by contract ID with stellar-cli:

```sh
stellar contract fetch --id CABC... --network mainnet -o deployed.wasm
```

Or keep the wasm of each release in your repository (for example `releases/v1.wasm`). That makes the CI check work offline and pins exactly what was deployed.
