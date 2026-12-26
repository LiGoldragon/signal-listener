# Architecture

signal-listener is the ordinary contract of Listener: the Input a client sends and the Output that answers it. A client writes an Input as a datom to the socket `translator` in the Listener's place; the translator says it as a signal on the socket `nexus`, and the Nexus says its Output, or one after the other for a stream. Nothing wraps either. Configuration travels the other contract, `meta-signal-listener`.

```text
client -> translator -> Nexus     (Input, carried with its caller)
client <- translator <- Nexus     (Output)
```

## What the crate holds

- `ethos/ordinary.ethos`, the contract: its imports, its eleven inputs, its outputs and its own five types.
- `src/generated.rs`, generated from it by Ethos Zero and committed. `build.rs` regenerates it with the pinned compiler during Cargo and Nix builds, compares the bytes and refuses any typed import omission.
- `src/lib.rs`, which re-exports the generated file and holds the constant `ETHOS`.

The crate holds no I/O, no socket, no state and no behaviour. It generates the traits `Answering` and `Answerable` too, which Listener's Nexus does not use: its owner builds each `Answer` itself. The Nexus, the translator and the clients live in listener. The shared values (`JobId`, `Text`, `Options`, `JobState`, `Past`, `UnknownBackend`, `Level`) live in `listener-library`. Its generated `DIGEST` composes that library's `DIGEST`, and `Input` implements `signal::Greeting`. Listener says neither.

## Versioning

A change of a type, an input or an output is a new version of the crate, written in UPGRADES.md. The Nexus, the translator and the clients are deployed together, each on the version of this crate that Listener pins.
