# skills - signal-listener

Before editing this repo, read the contract-repo, Rust, Nix, and testing
discipline named by the primary workspace. This repo owns only the ordinary
Listener contract, `ethos/ordinary.ethos`.

A change to `ethos/ordinary.ethos` comes with its regenerated
`src/generated.rs`, which `build.rs` checks, a new version and an entry in
UPGRADES.md. Run `nix flake check`.
