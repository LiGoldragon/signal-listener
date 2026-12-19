# signal-listener

This repository holds the ordinary contract of Listener: `ethos/ordinary.ethos`, `src/generated.rs` generated from it and checked by `build.rs`, and `src/lib.rs`. It holds no runtime; Listener's runtime and tests are in the listener and listener-tests repositories. `build.rs` proves during every Cargo and Nix build that the committed projection is exactly Ethos Zero 52.0.1's output and that generation names no hand-written type, since it refuses any hand-written name in the generated contract.
