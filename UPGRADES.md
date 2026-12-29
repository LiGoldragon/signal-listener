# Upgrades

## 6.1.0 — the declaration moves to Logos

`logos/ordinary.logos` replaces `ethos/ordinary.ethos`, and the public Rust
constant `LOGOS` replaces `ETHOS`. The source text, generated contract and
wire digest are unchanged. The generator is Logos Zero 55.0.0.

This release pairs with listener-library 0.13.1.

## 6.0.0 — a recording is begun in one way

The ordinary contract of Listener 5.0.0, on listener-library 0.13.0.

- `BeginCustom` and its answer `CustomBegun` are gone, with `Options`. A recording takes the delivery and the
  `Order` that are set.
- `PasteExit`, in how a text was handed, is `Delivered` or `FailedTool.{ <exit code> <standard error> }`.

Deploy the Nexus, the translator and the clients together.

## 5.0.1 — the translator's mends

listener-library 0.12.1, which pins the chosen translator at its mended revision. No type changes.

## 5.0.0 — said as it is

The ordinary contract of Listener 4.0.0, on listener-library 0.12.0. `ethos/ordinary.ethos` stands. The Nexus reads
an `Input` and says an `Output` with no greeting before it, and no envelope around it: another Nexus dials the
socket `nexus` in the Listener's place.

Deploy the Nexus and the translator together: nothing checks that they fit.

## 4.0.0 — a text that was not handed says how its program ended

The ordinary contract of Listener 3.0.0, on listener-library 0.11.0. `ethos/ordinary.ethos` stands; what it
imports changed: `Handing.Failing` is `Handing.NotPasted` or `Handing.NotCopied`, and `KeyUnsupplied` in a
`Try` is a type.

```datom
Recalled.{ «the text» NotPasted.PasteCallEnd.PasteExit.NoFocusedWindow }
Recalled.{ «the text» NotPasted.PasteCallEnd.Unstarted.NotFound }
```

The digest changes with the types: deploy the Nexus, the translator and the clients together.

## 3.0.0 — a recall says how the text was handed

The ordinary contract of Listener 2.0.0, on listener-library 0.10.0.

- `Recalled` and `JobRecalled` carry `Handed.{ Text Handing }` where they carried the text alone. `Handing` has
  a fourth case, `Failing`: the text was not handed, and why.
- `Retranscription.Transcribed` is `Retranscription.Handed`, the same type.
- `Refused.StartDeadline.<seconds>`: the microphone did not begin in time. It was `NoMicrophone`.

```datom
Recalled.{ «the text» Pasted }
Retranscribed.Handed.{ «the text» Copied }
Refused.StartDeadline.2
```

The digest changes with the types: deploy the Nexus, the translator and the clients together.

## 2.0.0 — typed names with the new Ethos

Write `Begun.JobId.<job>` and `Ended.JobId.<job>` in place of the old
`Began` and `Ended` inner heads. `Refused.JobState` replaces
`Refused.InProgress`. The positions and payloads are unchanged; the
Datom names, Rust variants and digest change. `Ended.Unchanged` stays.

Regenerate and deploy the paired Listener and clients together with
listener-library 0.9.0, Ethos Zero 54.0.0, Datom Codec 0.43.0 and Signal
20.0.0. The generated `Input` now implements `Greeting`.

## 1.4.0 — on listener-library 0.8.0

The ordinary contract of Listener 1.8.0. No source change: `ethos/ordinary.ethos`
and what it declares stand. The crate repins listener-library 0.8.0, whose
digest changed with the words that left it, so the exported `DIGEST` and the
outer Listener greeting change with it: move the Nexus, translator, CLIs and
outside clients together. 1.3 is a version of the line
`notion-emission-digest`, which is not main.

To upgrade: repin this crate together with listener-library 0.8.0.

## 1.2.0 — Retranscribe answers when the job has settled

The ordinary contract of Listener 1.5.0, on listener-library 0.6.0
(`f9e0d521`). `ethos/ordinary.ethos` and `src/generated.rs` change.

- `Retranscribe` now answers when the job has settled, with
  `Retranscribed.Retranscription`, where it answered `Retranscribing.JobId` at
  once. `Retranscribing` is gone.
- `Retranscription.[ Transcribed.{ Text Handing } Untranscribed.⟦Try⟧ ]` is
  declared here: `Transcribed` carries the transcript and how it was handed
  (`Copied`, `Pasted` or `Kept`); `Untranscribed` carries each backend's
  failure.
- The crate imports `Handing` and `Try` from listener-library.

The declaration's own digest changes from -7658928631102603115 to
625556714035674953, and the exported `DIGEST`, composed with
`listener_library::DIGEST`, changes with the library. The outer Listener
greeting digests change with it: move the Nexus, translator, CLIs and outside
clients together.

To upgrade: repin this crate together with listener-library 0.6.0 and
regenerate; a client reads `Retranscribed.Transcribed.{ Text Handing }` or
`Retranscribed.Untranscribed.⟦Try⟧` where it read `Retranscribing.JobId`.

## 1.1.0 — Begin, End and Levels replace Toggle

The ordinary contract of the Listener proposal 2.2.0, on listener-library 0.5.0
(`<rev>`). `ethos/ordinary.ethos` and `src/generated.rs` change.

- `Begin`, `BeginCustom.Options` and `End` replace `Toggle` and
  `ToggleCustom`; `Levels` is new. There are eleven inputs, where there were
  nine.
- The outputs are positional: `Begun.Beginning`, `CustomBegun.Beginning`,
  `Ended.Ending`, ..., `Level.Stream<Level Level>`, with
  `Beginning.[ Began.JobId Unchanged ]` and
  `Ending.[ Ended.JobId Unchanged ]`. `Toggled`, `CustomToggled` and
  `Toggling` are gone; `Beginning` and `Ending` are declared here, so the
  crate declares five types of its own.
- `Begin` begins a job when none is recording, else answers `Begun.Unchanged`
  and changes nothing. `End` ends the recording job (`Ended.Ended.<job>`, the
  job heard as before) or answers `Ended.Unchanged`.
- `Levels` answers `Level.Opened.<n>`, the newest level (0 before any
  recording), then `Level.Changed.<n>` every level interval while a capture
  runs, and `Level.Lagged.<n>` after a reader fell behind. A `Level`, imported
  from listener-library, is the loudest sample of one interval in thousandths
  of full scale, 0 to 1000, linear.

The declaration's own digest changes from `-515977483640725193` to
`-7658928631102603115`, and the exported `DIGEST`, which composes
`listener_library::DIGEST`, changes with it and with the library. The outer
Listener greeting digests change: move the Nexus, translator, CLIs and outside
clients together.

To upgrade: repin this crate together with listener-library 0.5.0; a client
that sent `Toggle` or `ToggleCustom` sends `Begin`, `BeginCustom` or `End`.

## 1.0.8 — the j820 and m83j lines meet

Merges 1.0.6 on listener-library 0.4.1 (j820: the documentation corrected after
audit; the typed `Failure` and `Wording` reach this contract only through the
library) with 1.0.7 (m83j: one contract generator and the exported `DIGEST`).
`ethos/ordinary.ethos` is unchanged by both lines; `src/generated.rs`,
regenerated by Ethos Zero 41.0.0 (ab7a180), is byte-for-byte what 1.0.7
committed.

Dependencies are the m83j cohort: Signal 16.0.0 (f8483cd), Datom Codec 0.41.0
(f95ddde), protos e1d7e966, Ethos Zero 41.0.0 (ab7a180) only, on listener-library
0.4.2 (6abf835), the merge of its two lines, pinned by git revision.

The declaration's own digest is still `-515977483640725193`. Composed with
`listener_library::DIGEST` (4584414928507636790 in listener-library 0.4.2) the
exported `DIGEST` is **-8848538009228306974**. It replaces the 1.0.7 value,
which composed the older library schema. The outer Listener greeting digests
change with it: move the Nexus, translator, CLIs and outside clients together.

To upgrade: repin this crate together with listener-library 0.4.2.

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
