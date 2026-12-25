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
pub struct Transcribed_Data {
    pub text: listener_library::Text,
    pub handing: listener_library::Handing,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Retranscription {
    Transcribed(Transcribed_Data),
    Untranscribed(alloc::vec::Vec<listener_library::Try>),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Input {
    Begin,
    BeginCustom(listener_library::Options),
    End,
    Cancel,
    Recall,
    RecallJob(listener_library::JobId),
    Retranscribe(listener_library::JobId),
    Jobs,
    History,
    Subscribe,
    Levels,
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
    CustomBegun(Beginning),
    Ended(Ending),
    Cancelled(listener_library::JobId),
    Recalled(listener_library::Text),
    JobRecalled(listener_library::Text),
    Retranscribed(Retranscription),
    JobsListed(alloc::vec::Vec<listener_library::JobState>),
    HistoryListed(alloc::vec::Vec<listener_library::Past>),
    Subscribed(signal::Frame<alloc::vec::Vec<listener_library::JobState>, JobChange>),
    Level(signal::Frame<listener_library::Level, listener_library::Level>),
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
    fn begin_custom(
        &self,
        options: &listener_library::Options,
    ) -> core::result::Result<Beginning, Output>;
    fn end(&self) -> core::result::Result<Ending, Output>;
    fn cancel(&self) -> core::result::Result<listener_library::JobId, Output>;
    fn recall(&self) -> core::result::Result<listener_library::Text, Output>;
    fn recall_job(
        &self,
        job_id: &listener_library::JobId,
    ) -> core::result::Result<listener_library::Text, Output>;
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
            Input::BeginCustom(carried) => {
                Answer::Once(
                    nexus
                        .begin_custom(carried)
                        .map_or_else(|refusal| refusal, Output::CustomBegun),
                )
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
        }
    }
}
#[rustfmt::skip]
pub const DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
    ::signal::ContractDigest(-1661464344893010016i64),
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
