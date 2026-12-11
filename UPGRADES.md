# Upgrades

## 1.0.6 — on listener-library 0.4.1

On listener-library 0.4.1 (885c77c). 1.0.4 and 1.0.5 were built on
listener-library 0.4.0, in which `Delivery.Copied` had become a payload arm, so
`Options` was not the same on the wire as in 1.0.3, contrary to what 1.0.4
said. 0.4.1 makes it a unit arm again, and with it this contract's wire forms
are those of 1.0.3. No type of this crate changes.

To upgrade: repin the crate together with listener-library 0.4.1; do not use
1.0.4 or 1.0.5.

## 1.0.5 — the docs corrected after audit

From ListenerAstra's audit of 1.0.3 (sgav). The README names the endpoints: a
client writes its datom to the translator's public socket, and the translator
carries it to the Nexus's socket in a `public_call` frame. It says what a
recall does: it delivers the text again by the job's delivery, so it can paste
or change the clipboard, and `Recall` takes the newest job that has a text. It
says that Listener's Nexus builds its `Answer` itself rather than through the
generated `Answering` and `Answerable`, and that `Answer` has neither the Datom
nor the rkyv derives. The types are unchanged.

To upgrade: repin the crate. Nothing else changes for a user or an operator.

## 1.0.4 — on listener-library 0.4.0; no type changes

On listener-library 0.4.0 (25e2d2b), so that Listener 1.3.0 builds one
listener-library. None of the types this contract imports changed (`JobId`,
`Text`, `Options`, `JobState`, `Past`, `UnknownBackend`), so its wire forms are
those of 1.0.3.

To upgrade: repin the crate together with listener-library 0.4.0.

## 1.0.3 — the docs describe the current contract

The README and ARCHITECTURE (and AGENTS and skills) were rewritten to the
current contract: they described an older one. The types are unchanged.

To upgrade: repin the crate. Nothing else changes for a user or an operator.

## 1.0.2 — the train; no type changes

On listener-library 0.3.0, Signal 13 (5864ab8), datom-codec 0.40
(740e59ca) and Ethos Zero 36 (e6081fcc). The Ethos source writes vectors
as `⟦T⟧`. The ordinary operations, outputs and types are unchanged.

To upgrade: repin the crate. Nothing else changes for a user or an operator.
Listener 1.2.0 takes this version, and its Nexus and translator are
deployed together, for the wire forms they carry between them changed.
