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
pub enum Toggling {
    Began(listener_library::JobId),
    Ended(listener_library::JobId),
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
pub enum Input {
    Toggle,
    ToggleCustom(listener_library::Options),
    Cancel,
    Recall,
    RecallJob(listener_library::JobId),
    Retranscribe(listener_library::JobId),
    Jobs,
    History,
    Subscribe,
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
    InProgress(listener_library::JobState),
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
    Toggled(Toggling),
    CustomToggled(Toggling),
    Cancelled(listener_library::JobId),
    Recalled(listener_library::Text),
    JobRecalled(listener_library::Text),
    Retranscribing(listener_library::JobId),
    JobsListed(alloc::vec::Vec<listener_library::JobState>),
    HistoryListed(alloc::vec::Vec<listener_library::Past>),
    Subscribed(signal::Frame<alloc::vec::Vec<listener_library::JobState>, JobChange>),
    Refused(Refused_Data),
}
#[rustfmt::skip]
#[allow(clippy::large_enum_variant)]
pub enum Answer {
    Once(Output),
    Subscribed(signal::Stream<alloc::vec::Vec<listener_library::JobState>, JobChange>),
}
#[rustfmt::skip]
#[allow(clippy::result_large_err, clippy::ptr_arg, clippy::borrowed_box)]
pub trait Answering {
    fn toggle(&self) -> core::result::Result<Toggling, Output>;
    fn toggle_custom(
        &self,
        options: &listener_library::Options,
    ) -> core::result::Result<Toggling, Output>;
    fn cancel(&self) -> core::result::Result<listener_library::JobId, Output>;
    fn recall(&self) -> core::result::Result<listener_library::Text, Output>;
    fn recall_job(
        &self,
        job_id: &listener_library::JobId,
    ) -> core::result::Result<listener_library::Text, Output>;
    fn retranscribe(
        &self,
        job_id: &listener_library::JobId,
    ) -> core::result::Result<listener_library::JobId, Output>;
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
            Input::Toggle => {
                Answer::Once(
                    nexus.toggle().map_or_else(|refusal| refusal, Output::Toggled),
                )
            }
            Input::ToggleCustom(carried) => {
                Answer::Once(
                    nexus
                        .toggle_custom(carried)
                        .map_or_else(|refusal| refusal, Output::CustomToggled),
                )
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
                        .map_or_else(|refusal| refusal, Output::Retranscribing),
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
        }
    }
}
#[rustfmt::skip]
pub const DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
    ::signal::ContractDigest(-515977483640725193i64),
    &[::listener_library::DIGEST],
);
#[rustfmt::skip]
impl ::signal::Contracted for Input {
    const CONTRACT_DIGEST: ::signal::ContractDigest = DIGEST;
}
