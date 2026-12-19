# skills - signal-listener

Before editing this repo, read the contract-repo, Rust, Nix, and testing
discipline named by the primary workspace. This repo owns only the ordinary
Listener contract, `ethos/ordinary.ethos`.

A change to `ethos/ordinary.ethos` comes with its regenerated
`src/generated.rs`, which `build.rs` checks, a new version and an entry in
UPGRADES.md. `build.rs` pins the generator, compares the committed bytes and
requires the list of hand-written names to be empty during both Cargo and Nix builds.
Run `nix flake check`.
