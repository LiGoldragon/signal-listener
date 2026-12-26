# signal-listener

The ordinary contract of the Listener Nexus: the eleven inputs to begin, end, cancel, recall, retranscribe, list and watch recordings and to watch the microphone's level, and the output that answers each. A client writes an input as a datom to the translator's public socket, `listener-translator.sock`. The translator carries it to the Nexus's ordinary socket, `listener.sock`, as a `listener-wire` `public_call` frame that adds the caller, and carries the answer back the same way. The translator socket takes the inner `Input`; the Nexus socket takes the framed `listener-wire` Call.

Every type is generated from `ethos/ordinary.ethos` by the pinned Ethos Zero 54.0.0 into `src/generated.rs`; `build.rs` regenerates it during every Cargo or Nix build, compares the bytes and requires an empty typed omission list. `ETHOS` is the authored source. The values the contract carries (`JobId`, `Text`, `Options`, `JobState`, `Past`, `UnknownBackend`, `Level`, `Handing`, `Try`, `StartDeadline`) are imported from `listener-library`; the crate declares seven types of its own: `JobChange`, `Beginning`, `Ending`, `NoSuchJob`, `NoAudio`, `Handed` and `Retranscription`. It holds no I/O and no behaviour: the Nexus implements it, and `meta-signal-listener` is the contract of the meta socket.

`DIGEST` composes the declaration with `listener_library::DIGEST`. The generated `Input` implements `signal::Greeting` with that digest on Signal 20.0.0.

## Inputs

`Begin` begins a recording job when none is recording, and answers `Begun.Unchanged`, changing nothing, when one is; `BeginCustom.Options` does the same with `Options.{ Option<Delivery> Option<⟦BackendName⟧> }`, the delivery and the backends it names being for the job it begins. `End` ends the recording job, which is then heard as before, or answers `Ended.Unchanged` when nothing is recording. `Cancel` cancels the current recording. `Recall` asks for the text of the newest job that has a text, by its moment; `RecallJob.JobId` asks for the text of one job. Both deliver that text again before they answer, by the job's own delivery: a `Pasted` job's text is pasted into the active window, a `Copied` job's is put on the clipboard, and a `Kept` job's is only returned. A recall can therefore type into the focused application or change the clipboard. `Retranscribe.JobId` transcribes a job's audio again. It answers when the job has settled. `Jobs` lists the retained jobs, `History` the past texts, `Subscribe` opens a stream of job states and their changes, and `Levels` opens a stream of the microphone's level.

```datom
Begin
End
RecallJob.job
Retranscribe.job
Jobs
Subscribe
Levels
```

## Outputs

The n-th output answers the n-th input, positionally: `Begun.Beginning` answers `Begin` and `CustomBegun.Beginning` answers `BeginCustom`, with `Beginning.[ JobId Unchanged ]`; `Ended.Ending` answers `End`, with `Ending.[ JobId Unchanged ]`; `Cancelled.JobId` answers `Cancel`; `Recalled.Handed` and `JobRecalled.Handed` answer `Recall` and `RecallJob`, with `Handed.{ Text Handing }`: the text, and how it was handed (`Pasted`, `Copied`, `Kept`, or `NotPasted` or `NotCopied` with how the call to the program ended); `Retranscribed.Retranscription` answers `Retranscribe`, once the job has settled, with `Retranscription.[ Handed Untranscribed.⟦Try⟧ ]`: the transcript and how it was handed, or each backend's failure; `JobsListed.⟦JobState⟧` answers `Jobs`, `JobState.{ JobId State }`; `HistoryListed.⟦Past⟧` answers `History`, `Past.{ JobId Moment Text }`. `Level.Stream<Level Level>` answers `Levels` with a `signal::Frame<Level, Level>`: `Opened.<n>` carries the newest level (0 before any recording), `Changed.<n>` carries each level every level interval while a capture runs, and `Lagged.<n>` carries the newest level anew after a reader fell behind. A `Level` is the loudest sample of one interval in thousandths of full scale, 0 to 1000, linear. `Subscribed` answers `Subscribe` with a `signal::Frame<Vec<JobState>, JobChange>`: `Opened` carries the retained jobs that are not `Delivered`, `Changed` carries a `JobChange.[ JobState Forgotten.JobId ]`, and `Lagged` carries the whole state anew. In the Nexus the stream is a `signal::Stream`, held by the generated `Answer`. The crate also generates the traits `Answering` and `Answerable`; Listener's Nexus does not use them: its owner matches each Input and builds the `Answer` itself, and its dispatcher writes it out.

`Refused` may answer any input, with `Refused.[ NothingRecording NothingKept NoBackend UnknownBackend NoSuchJob NoAudio JobState NoMicrophone StartDeadline Unwritable ]`. `UnknownBackend` carries the backend name, `NoSuchJob` and `NoAudio` carry the `JobId`, `JobState` carries the state of a job still in progress, and `StartDeadline` the seconds in which the microphone had to begin and did not; the other cases carry nothing.

```datom
Begun.JobId.job
Ended.Unchanged
Cancelled.job
JobsListed.[]
Refused.NoSuchJob.zzzz
Refused.NothingRecording
Recalled.{ «the text» Pasted }
Recalled.{ «the text» NotPasted.PasteCallEnd.PasteExit.NoFocusedWindow }
Retranscribed.Handed.{ «the text» Copied }
```

## Features

`default` is empty. `datom` adds the Datom Codec derives to every generated type but `Answer`, and carries `listener-library/datom` and `signal/datom`. The rkyv derives are always on, on the same types. `Answer` lives only inside the Nexus: it can hold a `signal::Stream`, and has neither derive.
