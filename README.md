# signal-listener

The Signal of the Listener Nexus's ordinary socket: the nine inputs a client sends to toggle, cancel, recall, retranscribe, list and watch recordings, and the output that answers each.

Every type is generated from `ethos/ordinary.ethos` by the pinned Ethos Zero
41.0.0 into `src/generated.rs`; `build.rs` regenerates it during every Cargo or Nix build, compares the bytes
and requires an empty typed omission list. `ETHOS` is the
authored source. The values the contract carries (`JobId`, `Text`, `Options`,
`JobState`, `Past`, `UnknownBackend`) are imported from `listener-library`;
the crate declares four types of its own: `JobChange`, `Toggling`, `NoSuchJob`
and `NoAudio`. It holds no I/O and no behaviour: the Nexus implements it, and
`meta-signal-listener` is the contract of the meta socket.

`DIGEST` is the generated digest of this declaration composed with
`listener_library::DIGEST`. The generated `Input` implements
`signal::Contracted` with that digest.

## Inputs

`Toggle` starts a recording, or releases the current recording; `ToggleCustom.Options` does the same with `Options.{ Option<Delivery> Option<⟦BackendName⟧> }`, the delivery and the backends it names are for this toggle. `Cancel` cancels the current recording. `Recall` asks for the text of the last job; `RecallJob.JobId` asks for the text of one job. `Retranscribe.JobId` transcribes a job's audio again. `Jobs` lists the retained jobs, `History` the past texts, and `Subscribe` opens a stream of job states and their changes.

```datom
Toggle
RecallJob.job
Retranscribe.job
Jobs
Subscribe
```

## Outputs

The n-th output answers the n-th input: `Toggled.Toggling` answers `Toggle` and `CustomToggled.Toggling` answers `ToggleCustom`, with `Toggling.[ Began.JobId Ended.JobId ]`; `Cancelled.JobId` answers `Cancel`; `Recalled.Text` and `JobRecalled.Text` answer `Recall` and `RecallJob`; `Retranscribing.JobId` answers `Retranscribe`; `JobsListed.⟦JobState⟧` answers `Jobs`, `JobState.{ JobId State }`; `HistoryListed.⟦Past⟧` answers `History`, `Past.{ JobId Moment Text }`. `Subscribed` answers `Subscribe` with a `signal::Frame<Vec<JobState>, JobChange>`: `Opened` carries the retained jobs that are not `Delivered`, `Changed` carries a `JobChange.[ JobState Forgotten.JobId ]`, and `Lagged` carries the whole state anew. The Nexus holds the same stream as `signal::Stream`, in the `Answer` the generated `Answerable` returns after the Nexus implements the generated `Answering`.

`Refused` may answer any input, with `Refused.[ NothingRecording NothingKept NoBackend UnknownBackend NoSuchJob NoAudio InProgress.JobState NoMicrophone Unwritable ]`. `UnknownBackend` carries the backend name, `NoSuchJob` and `NoAudio` carry the `JobId`, and `InProgress` carries the job's `JobState`; the other cases carry nothing.

```datom
Toggled.Began.job
Cancelled.job
JobsListed.[]
Refused.NoSuchJob.zzzz
Refused.NothingRecording
```

## Features

`default` is empty. `datom` adds the Datom Codec derives to every type, and carries `listener-library/datom` and `signal/datom`. The rkyv derives are always on.
