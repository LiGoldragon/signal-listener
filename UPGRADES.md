# Upgrades

## 1.0.7 — one contract generator

The unchanged `ethos/ordinary.ethos` is regenerated with Ethos Zero 41.0.0
(ab7a180) on listener-library 0.3.2 (6dfdf19), matching the generator used
throughout the Signal 16 and Nexus 0.17 dependency graph. The generated Rust
and `DIGEST` are byte-for-byte unchanged from 1.0.6; this revision removes the
second Ethos Zero version from the build closure. Generation reports no
omitted imports.

## 1.0.6 — generated nested contract digest

Regenerated the unchanged `ethos/ordinary.ethos` with Ethos Zero 41.0.1 on
listener-library 0.3.1 and the named 5sxa cohort: Signal 16.0.0 (f8483cd),
Datom Codec 0.41.0 (f95ddde) and Protos 0.37.0 (e1d7e96).

The Rust API now exports `DIGEST`, composed from the ordinary declaration's
own digest (`-515977483640725193`) and `listener_library::DIGEST`, and the
generated `Input` implements `signal::Contracted`. The authored Ethos, its
operations and outputs, the Datom vocabulary and the rkyv wire layout are
unchanged. Generation reports no omitted imports.

This inner contract is carried by Listener's `public_call` envelope, whose
digest is the one greeted on the public socket. Do not move this crate alone:
regenerate and deploy the outer contract, Nexus, translator, CLIs and outside
clients together. The inner addition does not independently move the socket's
greeting.

## 1.0.2 — the train; no type changes

On listener-library 0.3.0, Signal 13 (5864ab8), datom-codec 0.40
(740e59ca) and Ethos Zero 36 (e6081fcc). The Ethos source writes vectors
as `⟦T⟧`. The ordinary operations, outputs and types are unchanged.

To upgrade: repin the crate. Nothing else changes for a user or an operator.
Listener 1.2.0 takes this version, and its Nexus and translator are
deployed together, for the wire forms they carry between them changed.
