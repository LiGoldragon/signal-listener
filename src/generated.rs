#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    unused_extern_crates,
    clippy::type_complexity
)]
#[rustfmt::skip]
extern crate alloc;
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum JobChange {
    JobState(listener_library::JobState),
    Forgotten(listener_library::JobId),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Beginning {
    JobId(listener_library::JobId),
    Unchanged,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Ending {
    JobId(listener_library::JobId),
    Unchanged,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct NoSuchJob(pub listener_library::JobId);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct NoAudio(pub listener_library::JobId);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Retryability {
    Retryable,
    Unavailable,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum RetryPhase {
    Preparing,
    Sending,
    WaitingForText,
    HandingText,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Transferred(pub listener_library::Milliseconds);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct CompletedPieces(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct RetryProgress {
    pub backend_name_option: core::option::Option<listener_library::BackendName>,
    pub retry_phase: RetryPhase,
    pub transferred: Transferred,
    pub completed_pieces: CompletedPieces,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct FailedTry {
    pub moment: listener_library::Moment,
    pub r#try: listener_library::Try,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct LegacyTry {
    pub backend_name: listener_library::BackendName,
    pub legacy_reason: LegacyReason,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum LegacyReason {
    Failure(LegacyFailure),
    Unsubmitted,
    Unadmitted,
    Undecodable,
    Unanswered,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum LegacyFailure {
    ProgramUnstarted(listener_library::Detail),
    ProgramWithoutInput,
    ProgramUnobserved(listener_library::Detail),
    TextUnsupplied(listener_library::Detail),
    ProgramEnded(listener_library::Detail),
    KeyUnsupplied,
    AudioUnreadable,
    DeadlineReached,
    AddressRefused,
    ModelInvalid,
    ExchangeIncomplete,
    ServiceStatus(i64),
    ResponseMalformed,
    LiveUnsupported,
    FormatInvalid,
    StallInvalid,
    ReopeningsInvalid,
    LiveAudioUnreadable,
    LiveAddressRefused,
    LiveEventMalformed,
    StreamStalled,
    LiveDeadlineReached,
    ServiceClosedOpening,
    ServiceClosedSegments,
    SessionRejected,
    Network(listener_library::Detail),
    Service(listener_library::Detail),
    RuntimeUnbuilt(listener_library::Detail),
    BusUnreachable(listener_library::Detail),
    NotificationFailed(listener_library::Detail),
    NotificationUnidentified,
    Described(listener_library::Detail),
    NothingHeard,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum QualityWarning {
    EmptyPiece,
    RepeatedPhrase,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct JobView {
    pub job_state: listener_library::JobState,
    pub moment: listener_library::Moment,
    pub milliseconds_option: core::option::Option<listener_library::Milliseconds>,
    pub text_option: core::option::Option<listener_library::Text>,
    pub retryability: Retryability,
    pub retry_progress_option: core::option::Option<RetryProgress>,
    pub failed_try_vector: alloc::vec::Vec<FailedTry>,
    pub legacy_try_vector: alloc::vec::Vec<LegacyTry>,
    pub quality_warning_vector: alloc::vec::Vec<QualityWarning>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Handed {
    pub text: listener_library::Text,
    pub handing: listener_library::Handing,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Suspect_Data {
    pub handed_option: core::option::Option<Handed>,
    pub quality_warning_vector: alloc::vec::Vec<QualityWarning>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Retranscription {
    Handed(Handed),
    Untranscribed(alloc::vec::Vec<listener_library::Try>),
    Suspect(Suspect_Data),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Input {
    Begin,
    End,
    Cancel,
    Recall,
    RecallJob(listener_library::JobId),
    Retranscribe(listener_library::JobId),
    Jobs,
    History,
    Subscribe,
    Levels,
    JobViews,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Refused_Data {
    NothingRecording,
    NothingKept,
    NoBackend,
    UnknownBackend(listener_library::UnknownBackend),
    NoSuchJob(NoSuchJob),
    NoAudio(NoAudio),
    JobState(listener_library::JobState),
    NoMicrophone,
    StartDeadline(listener_library::StartDeadline),
    Unwritable,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Output {
    Begun(Beginning),
    Ended(Ending),
    Cancelled(listener_library::JobId),
    Recalled(Handed),
    JobRecalled(Handed),
    Retranscribed(Retranscription),
    JobsListed(alloc::vec::Vec<listener_library::JobState>),
    HistoryListed(alloc::vec::Vec<listener_library::Past>),
    Subscribed(signal::Frame<alloc::vec::Vec<listener_library::JobState>, JobChange>),
    Level(signal::Frame<listener_library::Level, listener_library::Level>),
    JobsViewed(alloc::vec::Vec<JobView>),
    Refused(Refused_Data),
}
#[rustfmt::skip]
#[allow(clippy::large_enum_variant)]
pub enum Answer {
    Once(Output),
    Subscribed(signal::Stream<alloc::vec::Vec<listener_library::JobState>, JobChange>),
    Level(signal::Stream<listener_library::Level, listener_library::Level>),
}
#[rustfmt::skip]
#[allow(clippy::result_large_err, clippy::ptr_arg, clippy::borrowed_box)]
pub trait Answering {
    fn begin(&self) -> core::result::Result<Beginning, Output>;
    fn end(&self) -> core::result::Result<Ending, Output>;
    fn cancel(&self) -> core::result::Result<listener_library::JobId, Output>;
    fn recall(&self) -> core::result::Result<Handed, Output>;
    fn recall_job(
        &self,
        job_id: &listener_library::JobId,
    ) -> core::result::Result<Handed, Output>;
    fn retranscribe(
        &self,
        job_id: &listener_library::JobId,
    ) -> core::result::Result<Retranscription, Output>;
    fn jobs(
        &self,
    ) -> core::result::Result<alloc::vec::Vec<listener_library::JobState>, Output>;
    fn history(
        &self,
    ) -> core::result::Result<alloc::vec::Vec<listener_library::Past>, Output>;
    fn subscribe(
        &self,
    ) -> core::result::Result<
        signal::Stream<alloc::vec::Vec<listener_library::JobState>, JobChange>,
        Output,
    >;
    fn levels(
        &self,
    ) -> core::result::Result<
        signal::Stream<listener_library::Level, listener_library::Level>,
        Output,
    >;
    fn job_views(&self) -> core::result::Result<alloc::vec::Vec<JobView>, Output>;
}
#[rustfmt::skip]
pub trait Answerable {
    type Answer;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Self::Answer;
}
#[rustfmt::skip]
impl Answerable for Input {
    type Answer = Answer;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Answer {
        match self {
            Input::Begin => {
                Answer::Once(nexus.begin().map_or_else(|refusal| refusal, Output::Begun))
            }
            Input::End => {
                Answer::Once(nexus.end().map_or_else(|refusal| refusal, Output::Ended))
            }
            Input::Cancel => {
                Answer::Once(
                    nexus.cancel().map_or_else(|refusal| refusal, Output::Cancelled),
                )
            }
            Input::Recall => {
                Answer::Once(
                    nexus.recall().map_or_else(|refusal| refusal, Output::Recalled),
                )
            }
            Input::RecallJob(carried) => {
                Answer::Once(
                    nexus
                        .recall_job(carried)
                        .map_or_else(|refusal| refusal, Output::JobRecalled),
                )
            }
            Input::Retranscribe(carried) => {
                Answer::Once(
                    nexus
                        .retranscribe(carried)
                        .map_or_else(|refusal| refusal, Output::Retranscribed),
                )
            }
            Input::Jobs => {
                Answer::Once(
                    nexus.jobs().map_or_else(|refusal| refusal, Output::JobsListed),
                )
            }
            Input::History => {
                Answer::Once(
                    nexus.history().map_or_else(|refusal| refusal, Output::HistoryListed),
                )
            }
            Input::Subscribe => {
                nexus.subscribe().map_or_else(Answer::Once, Answer::Subscribed)
            }
            Input::Levels => nexus.levels().map_or_else(Answer::Once, Answer::Level),
            Input::JobViews => {
                Answer::Once(
                    nexus.job_views().map_or_else(|refusal| refusal, Output::JobsViewed),
                )
            }
        }
    }
}
#[rustfmt::skip]
pub const DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
    ::signal::ContractDigest(-3661972876644462844i64),
    &[::listener_library::DIGEST],
);
#[rustfmt::skip]
impl ::signal::Contracted for Input {
    const CONTRACT_DIGEST: ::signal::ContractDigest = DIGEST;
}
#[rustfmt::skip]
impl ::signal::Greeting for Input {
    const GREETING: ::signal::ContractDigest = DIGEST;
}
