# Architecture

signal-listener is the ordinary contract of Listener: the Input a client sends and the Output that answers it. A client writes an Input as a datom to the translator's public socket, `listener-translator.sock`; the translator reads it within its text limits and carries it, with its caller, to the Nexus's ordinary socket, `listener.sock`, which answers it. The translator socket takes the inner `Input`; the Nexus socket takes the framed `listener-wire` `public_call`. `listener-wire`, in the listener repository, wraps this crate's `Input` and `Output` in that envelope, which carries the `Caller`, and holds the contract digest the two sides greet with. Configuration travels the other contract, `meta-signal-listener`.

```text
client -> translator -> Nexus     (Input, carried with its caller)
client <- translator <- Nexus     (Output)
```

## What the crate holds

- `ethos/ordinary.ethos`, the contract: its imports, its eleven inputs, its outputs and its own five types.
- `src/generated.rs`, generated from it by Ethos Zero and committed. `build.rs` regenerates it with the pinned compiler during Cargo and Nix builds, compares the bytes and refuses any hand-written name in the generated contract.
- `src/lib.rs`, which re-exports the generated file and holds the constant `ETHOS`.

The crate holds no I/O, no socket, no state and no behaviour. It generates the traits `Answering` and `Answerable` too, which Listener's Nexus does not use: its owner builds each `Answer` itself. The Nexus, the translator and the clients live in listener. The shared values (`JobId`, `Text`, `Options`, `JobState`, `Past`, `UnknownBackend`, `Level`) live in `listener-library`. Every generated type implements `signal::Contracted` with its own digest, composed with those of the types it names, and `Input` implements `signal::Greeting`. Listener's public socket greets with the outer `listener-wire` envelope, not this nested contract by itself.

## Versioning

A change of a type, an input or an output is a new version of the crate, written in UPGRADES.md. The Nexus, the translator and the clients are deployed together, each on the version of this crate that Listener pins.
