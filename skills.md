# skills - signal-listener

Before editing this repo, read the contract-repo, Rust, Nix, and testing
discipline named by the primary workspace. This repo owns only the ordinary
Listener contract, `logos/ordinary.logos`.

A change to `logos/ordinary.logos` comes with its regenerated
`src/generated.rs`, which `build.rs` checks, a new version and an entry in
UPGRADES.md. `build.rs` pins the generator, compares the committed bytes and
requires the typed omission list to be empty during both Cargo and Nix builds.
Run `nix flake check`.
