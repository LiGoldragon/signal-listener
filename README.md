# signal-listener

The ordinary contract of the Listener Nexus: the nine inputs to toggle, cancel, recall, retranscribe, list and watch recordings, and the output that answers each. A client writes an input as a datom to the translator's public socket, `listener-translator.sock`. The translator carries it to the Nexus's ordinary socket, `listener.sock`, as a `listener-wire` `public_call` frame that adds the caller, and carries the answer back the same way. The translator socket takes the inner `Input`; the Nexus socket takes the framed `listener-wire` Call.

Every type is generated from `ethos/ordinary.ethos` by the pinned Ethos Zero 41.0.0 into `src/generated.rs`; `build.rs` regenerates it during every Cargo or Nix build, compares the bytes and requires an empty typed omission list. `ETHOS` is the authored source. The values the contract carries (`JobId`, `Text`, `Options`, `JobState`, `Past`, `UnknownBackend`) are imported from `listener-library` 0.4.2; the crate declares four types of its own: `JobChange`, `Toggling`, `NoSuchJob` and `NoAudio`. It holds no I/O and no behaviour: the Nexus implements it, and `meta-signal-listener` is the contract of the meta socket.

`DIGEST` is the generated digest of this declaration composed with `listener_library::DIGEST`; with the library 0.4.2 it is `-8848538009228306974` (the declaration alone, before composition, is `-515977483640725193`). The generated `Input` implements `signal::Contracted` with that digest. The number belongs to this schema: it changes whenever the library's declarations change.

## Inputs

`Toggle` starts a recording, or releases the current recording; `ToggleCustom.Options` does the same with `Options.{ Option<Delivery> Option<⟦BackendName⟧> }`, the delivery and the backends it names are for this toggle. `Cancel` cancels the current recording. `Recall` asks for the text of the newest job that has a text, by its moment; `RecallJob.JobId` asks for the text of one job. Both deliver that text again before they answer, by the job's own delivery: a `Pasted` job's text is pasted into the active window, a `Copied` job's is put on the clipboard, and a `Kept` job's is only returned. A recall can therefore type into the focused application or change the clipboard. `Retranscribe.JobId` transcribes a job's audio again. `Jobs` lists the retained jobs, `History` the past texts, and `Subscribe` opens a stream of job states and their changes.

```datom
Toggle
RecallJob.job
Retranscribe.job
Jobs
Subscribe
```

## Outputs

The n-th output answers the n-th input: `Toggled.Toggling` answers `Toggle` and `CustomToggled.Toggling` answers `ToggleCustom`, with `Toggling.[ Began.JobId Ended.JobId ]`; `Cancelled.JobId` answers `Cancel`; `Recalled.Text` and `JobRecalled.Text` answer `Recall` and `RecallJob`; `Retranscribing.JobId` answers `Retranscribe`; `JobsListed.⟦JobState⟧` answers `Jobs`, `JobState.{ JobId State }`; `HistoryListed.⟦Past⟧` answers `History`, `Past.{ JobId Moment Text }`. `Subscribed` answers `Subscribe` with a `signal::Frame<Vec<JobState>, JobChange>`: `Opened` carries the retained jobs that are not `Delivered`, `Changed` carries a `JobChange.[ JobState Forgotten.JobId ]`, and `Lagged` carries the whole state anew. In the Nexus the stream is a `signal::Stream`, held by the generated `Answer`. The crate also generates the traits `Answering` and `Answerable`; Listener's Nexus does not use them: its owner matches each Input and builds the `Answer` itself, and its dispatcher writes it out.

`Refused` may answer any input, with `Refused.[ NothingRecording NothingKept NoBackend UnknownBackend NoSuchJob NoAudio InProgress.JobState NoMicrophone Unwritable ]`. `UnknownBackend` carries the backend name, `NoSuchJob` and `NoAudio` carry the `JobId`, and `InProgress` carries the job's `JobState`; the other cases carry nothing.

```datom
Toggled.Began.job
Cancelled.job
JobsListed.[]
Refused.NoSuchJob.zzzz
Refused.NothingRecording
```

## Features

`default` is empty. `datom` adds the Datom Codec derives to every generated type but `Answer`, and carries `listener-library/datom` and `signal/datom`. The rkyv derives are always on, on the same types. `Answer` lives only inside the Nexus: it can hold a `signal::Stream`, and has neither derive.
