use super::*;
use futures_util::future::Aborted;
use piik_channel_native::{
    capture::VideoCodec,
    session::{CommitCapture, EditCapture, PrepareCapture, PublishCaptureSettings, TransferSource},
};

type StartCompletion = (String, Uuid, AbortHandle, Result<CaptureResult>);

#[derive(Default)]
pub(super) struct PageCaptures {
    starts: FuturesUnordered<BoxFuture<'static, StartCompletion>>,
    pub(super) publications: BTreeMap<Uuid, Capture>,
}

impl PageCaptures {
    pub(super) async fn next(&mut self) -> Option<StartCompletion> {
        self.starts.next().await
    }

    pub(super) fn prepare(
        &mut self,
        id: &str,
        publication_id: Uuid,
        room_id: String,
        options: CaptureOptions,
        audio_settings: SourceAudioSettings,
        commands: &mpsc::Sender<HostCommand>,
        picker: Option<&mpsc::Sender<Value>>,
    ) -> Result<()> {
        let capture = self.publications.entry(publication_id).or_default();
        let (cancel, registration) = capture.prepare(SourceKind::Capture, audio_settings)?;
        let replaces = capture.source().map(SourceLease::producer_id);
        let id = id.to_owned();
        let picker = picker.cloned();
        let commands = commands.clone();
        self.starts.push(
            async move {
                let result = Abortable::new(
                    prepare_capture(
                        &commands,
                        publication_id,
                        room_id,
                        options,
                        replaces,
                        picker.as_ref().map(|events| (events, id.as_str())),
                    ),
                    registration,
                )
                .await
                .unwrap_or_else(|_| Err(anyhow!("capture_cancelled")));
                (id, publication_id, cancel, result)
            }
            .boxed(),
        );
        Ok(())
    }

    pub(super) fn commit(
        &mut self,
        id: &str,
        publication_id: Uuid,
        capture_id: Uuid,
        lifetime: CaptureLifetime,
        commands: &mpsc::Sender<HostCommand>,
    ) -> Result<()> {
        let capture = self
            .publications
            .get_mut(&publication_id)
            .ok_or_else(|| anyhow!("capture_unavailable"))?;
        let pending = capture
            .pending
            .as_mut()
            .ok_or_else(|| anyhow!("capture_unavailable"))?;
        let replacing = capture.active.is_some();
        let lease =
            match std::mem::replace(&mut pending.phase, CapturePhase::Committing(capture_id)) {
                CapturePhase::Prepared(lease)
                    if lease.id() == capture_id && !lease.is_stopped() =>
                {
                    lease
                }
                phase => {
                    pending.phase = phase;
                    bail!("capture_unavailable");
                }
            };
        let (cancel, registration) = AbortHandle::new_pair();
        pending.request.abort();
        pending.request = cancel.clone();
        let id = id.to_owned();
        let commands = commands.clone();
        self.starts.push(
            async move {
                let result = Abortable::new(
                    commit_capture(&commands, lease, replacing, lifetime),
                    registration,
                )
                .await
                .unwrap_or_else(|_| Err(anyhow!("capture_cancelled")))
                .map(CaptureResult::Committed);
                (id, publication_id, cancel, result)
            }
            .boxed(),
        );
        Ok(())
    }

    pub(super) fn install_prepared(
        &mut self,
        publication_id: Uuid,
        mut lease: CaptureLease,
        codec: VideoCodec,
    ) -> Result<Value> {
        let capture = self
            .publications
            .get_mut(&publication_id)
            .expect("a live capture request owns its slot");
        let value = json!({"captureId":lease.id,"sessionId":lease.session_id,"codec":codec});
        if let Some(audio) = lease.audio.take() {
            capture.audio = Some(audio);
        }
        if let Some(audio) = &capture.audio {
            audio.configure(capture.audio_settings)?;
        }
        let pending = capture
            .pending
            .as_mut()
            .expect("a live capture request owns its pending slot");
        pending.phase = CapturePhase::Prepared(SourceLease::Capture(lease));
        Ok(value)
    }
}

#[derive(Default)]
pub(super) struct Capture {
    pub(super) active: Option<SourceLease>,
    pub(super) pending: Option<PendingCapture>,
    pub(super) audio: Option<CaptureAudio>,
    pub(super) audio_settings: SourceAudioSettings,
}
pub(super) enum SourceLease {
    Capture(CaptureLease),
    External(ExternalLease),
}
impl SourceLease {
    pub(super) fn external_identity(&self) -> Option<(Uuid, Uuid)> {
        match self {
            Self::External(lease) if !lease.is_stopped() => Some((lease.id, lease.session_id)),
            _ => None,
        }
    }
    pub(super) fn id(&self) -> Uuid {
        match self {
            Self::Capture(lease) => lease.id,
            Self::External(lease) => lease.id,
        }
    }
    pub(super) fn producer_id(&self) -> Uuid {
        match self {
            Self::Capture(lease) => lease.producer_id(),
            Self::External(lease) => lease.id,
        }
    }
    pub(super) fn is_stopped(&self) -> bool {
        match self {
            Self::Capture(lease) => lease.is_stopped(),
            Self::External(lease) => lease.is_stopped(),
        }
    }
    pub(super) fn scope(&self) -> &piik_channel_native::peer::CaptureScope {
        match self {
            Self::Capture(lease) => &lease.scope,
            Self::External(lease) => &lease.scope,
        }
    }
    fn capture(&self) -> Option<&CaptureLease> {
        match self {
            Self::Capture(lease) => Some(lease),
            _ => None,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum SourceKind {
    Capture,
    External,
}
pub(super) struct PendingCapture {
    pub(super) kind: SourceKind,
    pub(super) request: AbortHandle,
    pub(super) phase: CapturePhase,
}
pub(super) enum CapturePhase {
    Preparing,
    WaitingForExternal(Uuid),
    Prepared(SourceLease),
    // The host result owns a submitted switch even if the source ends first.
    Committing(Uuid),
}
impl CapturePhase {
    pub(super) fn candidate_id(&self) -> Option<Uuid> {
        match self {
            Self::Preparing => None,
            Self::WaitingForExternal(id) | Self::Committing(id) => Some(*id),
            Self::Prepared(lease) => Some(lease.id()),
        }
    }

    pub(super) fn prepared(&self) -> Option<&SourceLease> {
        match self {
            Self::Prepared(lease) => Some(lease),
            _ => None,
        }
    }
}
pub(super) enum CaptureResult {
    Prepared {
        lease: CaptureLease,
        codec: VideoCodec,
    },
    Committed(SourceLease),
}
impl Capture {
    pub(super) fn pending_for(&mut self, producer: Uuid) -> Option<&mut PendingCapture> {
        self.pending
            .as_mut()
            .filter(|pending| pending.phase.candidate_id() == Some(producer))
    }
    pub(super) fn retire_producer(&mut self, producer: Uuid) -> bool {
        let active = self
            .active
            .as_ref()
            .is_some_and(|source| source.id() == producer);
        let pending = self.pending_for(producer).is_some();
        if active {
            self.active = None;
        }
        if pending {
            self.pending = None;
        }
        active || pending
    }
    pub(super) fn external_event(
        &self,
        publication: Uuid,
        prepared: bool,
        closed: bool,
        error: Option<&str>,
    ) -> Value {
        external_input_event(
            publication,
            self.active
                .as_ref()
                .and_then(SourceLease::external_identity),
            prepared
                .then(|| {
                    self.pending
                        .as_ref()
                        .and_then(|pending| pending.phase.prepared())
                        .and_then(SourceLease::external_identity)
                })
                .flatten(),
            closed,
            error,
        )
    }
    pub(super) fn lease(&self) -> Option<&CaptureLease> {
        self.source().and_then(SourceLease::capture)
    }
    pub(super) fn source(&self) -> Option<&SourceLease> {
        self.active.as_ref().filter(|lease| !lease.is_stopped())
    }
    pub(super) fn prepare(
        &mut self,
        kind: SourceKind,
        settings: SourceAudioSettings,
    ) -> Result<(AbortHandle, futures_util::future::AbortRegistration)> {
        settings.validate()?;
        anyhow::ensure!(self.pending.is_none(), "capture_pending");
        if self.lease().is_none() {
            self.audio_settings = settings;
        }
        let (request, registration) = AbortHandle::new_pair();
        self.pending = Some(PendingCapture {
            kind,
            request: request.clone(),
            phase: CapturePhase::Preparing,
        });
        Ok((request, registration))
    }
    pub(super) fn configure_audio(&mut self, settings: SourceAudioSettings) -> Result<()> {
        settings.validate()?;
        anyhow::ensure!(
            self.lease().is_some() || self.pending.is_some(),
            "capture_unavailable"
        );
        if let Some(audio) = self.audio.as_ref().filter(|audio| !audio.is_stopped()) {
            audio.configure(settings)?;
        } else {
            anyhow::ensure!(self.pending.is_some(), "capture_unavailable");
        }
        self.audio_settings = settings;
        Ok(())
    }
}

impl Drop for PendingCapture {
    fn drop(&mut self) {
        self.request.abort();
    }
}

pub(super) fn capture_end_event(
    publication_id: Uuid,
    producer_id: Uuid,
    current: Option<(Uuid, Uuid)>,
    result: Option<Result<(), String>>,
) -> Option<Value> {
    let (_, capture_id) = current.filter(|(current, _)| *current == producer_id)?;
    Some(
        json!({"type":"capture_ended","publicationId":publication_id,"captureId":capture_id,"failed":result.is_some_and(|result| result.is_err())}),
    )
}

pub(super) async fn next_state<K, T: Clone>(
    key: K,
    mut changed: watch::Receiver<T>,
) -> (K, watch::Receiver<T>, Option<T>) {
    let state = changed
        .changed()
        .await
        .ok()
        .map(|_| changed.borrow_and_update().clone());
    (key, changed, state)
}

pub(super) async fn prepare_capture(
    commands: &mpsc::Sender<HostCommand>,
    publication_id: Uuid,
    room_id: String,
    options: CaptureOptions,
    replaces: Option<Uuid>,
    picker: Option<(&mpsc::Sender<Value>, &str)>,
) -> Result<CaptureResult> {
    options.settings.validate()?;
    let mut lease = session::request(commands.reserve().await, |result| {
        HostCommand::PrepareCapture(PrepareCapture {
            publication_id,
            room_id,
            options,
            replaces,
            result,
        })
    })
    .await?
    .map_err(anyhow::Error::msg)?;
    if let Some((events, request_id)) = picker {
        events
            .send(json!({"type":"picker_ready","requestId":request_id,"captureId":lease.id}))
            .await?;
    }
    lease.ready().await.map_err(|error| {
        if error.is::<Aborted>() {
            anyhow!("capture_cancelled")
        } else {
            anyhow!("capture_failed")
        }
    })?;
    Ok(CaptureResult::Prepared {
        codec: lease.video_codec()?,
        lease,
    })
}

async fn commit_capture(
    commands: &mpsc::Sender<HostCommand>,
    mut lease: SourceLease,
    replacing: bool,
    lifetime: CaptureLifetime,
) -> Result<SourceLease> {
    anyhow::ensure!(!lease.is_stopped(), "capture_cancelled");
    let capture = lease.capture();
    let retaining = capture.is_some_and(CaptureLease::retains_video);
    let video_settings = capture.and_then(CaptureLease::video_settings);
    let input = session::request(commands.reserve().await, |result| {
        HostCommand::CommitCapture(CommitCapture {
            scope: lease.scope().clone(),
            capture_id: lease.id(),
            lifetime,
            replacing,
            retaining,
            video_settings,
            result,
        })
    })
    .await?
    .map_err(anyhow::Error::msg)?;
    if let SourceLease::Capture(lease) = &mut lease {
        lease.remote = input.remote;
        lease.input_state = input.state;
    }
    Ok(lease)
}
pub(super) async fn transfer_source(
    commands: &mpsc::Sender<HostCommand>,
    scope: piik_channel_native::peer::CaptureScope,
    capture_id: Uuid,
    to_session_id: Uuid,
) -> Result<()> {
    session::request(commands.reserve().await, |result| {
        HostCommand::TransferSource(TransferSource {
            scope,
            capture_id,
            to_session_id,
            result,
        })
    })
    .await?
    .map_err(anyhow::Error::msg)
}

pub(super) async fn edit_capture(
    commands: &mpsc::Sender<HostCommand>,
    scope: piik_channel_native::peer::CaptureScope,
    capture_id: Uuid,
    edit: CaptureEdit,
) -> Result<()> {
    session::request(commands.reserve().await, |result| {
        HostCommand::EditCapture(EditCapture {
            scope,
            capture_id,
            edit,
            result,
        })
    })
    .await?
    .map_err(anyhow::Error::msg)
}

pub(super) async fn publish_capture_settings(
    commands: &mpsc::Sender<HostCommand>,
    scope: piik_channel_native::peer::CaptureScope,
    capture_id: Uuid,
    settings: piik_channel_core::wire::VideoSettings,
) -> Result<()> {
    session::request(commands.reserve().await, |result| {
        HostCommand::PublishCaptureSettings(PublishCaptureSettings {
            scope,
            capture_id,
            settings,
            result,
        })
    })
    .await?
    .map_err(anyhow::Error::msg)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn publication_audio_settings_survive_pending_picture_work_and_end_with_the_page_capture() {
        let old = SourceAudioSettings {
            bitrate: 96_000,
            gain: 1.0,
        };
        let muted = SourceAudioSettings { gain: 0.0, ..old };
        let mut capture = Capture::default();
        assert_eq!(
            capture.configure_audio(muted).unwrap_err().to_string(),
            "capture_unavailable"
        );
        let (_request, _registration) = capture.prepare(SourceKind::Capture, old).unwrap();
        capture.configure_audio(muted).unwrap();
        assert_eq!(capture.audio_settings, muted);
        // A duplicate preparation cannot replace accepted audio intent while
        // the existing request owns its first frame/commit wait.
        assert_eq!(
            capture
                .prepare(SourceKind::Capture, old)
                .unwrap_err()
                .to_string(),
            "capture_pending"
        );
        assert_eq!(capture.audio_settings, muted);
        assert!(capture
            .configure_audio(SourceAudioSettings {
                gain: f32::NAN,
                ..old
            })
            .is_err());
        assert_eq!(capture.audio_settings, muted);
        capture.pending = None;
        assert_eq!(
            capture.configure_audio(old).unwrap_err().to_string(),
            "capture_unavailable"
        );
        let mut captures = BTreeMap::from([(Uuid::new_v4(), capture)]);
        captures.retain(|_, capture| capture.pending.is_some() || capture.active.is_some());
        assert!(captures.is_empty());
    }

    #[cfg(feature = "capture")]
    #[test]
    fn old_external_ready_and_end_cannot_retire_the_successor_pending_source() {
        let mut capture = Capture::default();
        let first = Uuid::new_v4();
        let second = Uuid::new_v4();
        let (old, _) = capture
            .prepare(SourceKind::External, SourceAudioSettings::default())
            .unwrap();
        capture.pending.as_mut().unwrap().phase = CapturePhase::WaitingForExternal(first);
        capture.pending = None;
        let (current, _) = capture
            .prepare(SourceKind::External, SourceAudioSettings::default())
            .unwrap();
        capture.pending.as_mut().unwrap().phase = CapturePhase::WaitingForExternal(second);
        assert!(old.is_aborted());
        assert!(capture.pending_for(first).is_none());
        assert!(!capture.retire_producer(first));
        assert_eq!(
            capture.pending.as_ref().unwrap().phase.candidate_id(),
            Some(second)
        );
        assert!(!current.is_aborted());
        assert!(capture.retire_producer(second));
        assert!(current.is_aborted());
        assert!(capture.pending.is_none());
    }

    #[cfg(feature = "capture")]
    #[tokio::test]
    async fn capture_completion_follows_the_active_producer_and_current_lease() {
        let publication = Uuid::new_v4();
        let producer = Uuid::new_v4();
        let audio_replacement = Uuid::new_v4();
        let (finished, ended) = oneshot::channel();
        let mut completions = FuturesUnordered::new();
        completions.push(async move { (producer, ended.await.ok()) });
        finished
            .send(Err("private codec failure".to_owned()))
            .unwrap();
        let (completed, result) = completions.next().await.unwrap();
        assert_eq!(
            capture_end_event(
                publication,
                completed,
                Some((producer, audio_replacement)),
                result
            ),
            Some(json!({
                "type":"capture_ended", "publicationId":publication, "captureId":audio_replacement, "failed":true,
            }))
        );
        assert!(capture_end_event(
            publication,
            producer,
            Some((Uuid::new_v4(), Uuid::new_v4())),
            Some(Err("retired codec".into()))
        )
        .is_none());
        assert!(capture_end_event(
            publication,
            producer,
            None,
            Some(Err("stopped codec".into()))
        )
        .is_none());
        for result in [Some(Ok(())), None] {
            assert_eq!(
                capture_end_event(
                    publication,
                    producer,
                    Some((producer, audio_replacement)),
                    result
                )
                .unwrap()["failed"],
                false
            );
        }
    }
}
