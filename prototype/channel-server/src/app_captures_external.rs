use super::*;

impl PageCaptures<'_> {
    pub(in crate::app) fn prepare_external_input(
        &mut self,
        id: &str,
        publication_id: Uuid,
        room_id: String,
    ) -> Result<Option<Value>> {
        anyhow::ensure!(
            piik_channel_native::peer::supports_external_input(),
            "external_input_unavailable"
        );
        if let Some(permit) = self.external_page.permits.get(&publication_id) {
            anyhow::ensure!(
                permit.room == room_id && !permit.stopped(),
                "capture_room_mismatch"
            );
            return Ok(Some(permit.descriptor(self.port)));
        }
        let commands = self.commands.clone();
        let capture = self.publications.entry(publication_id).or_default();
        let (cancel, registration) =
            capture.prepare(SourceKind::External, capture.audio_settings)?;
        let id = id.to_owned();
        self.external_authorizations.push(
            async move {
                let authority = Abortable::new(
                    async {
                        session::request(commands.reserve().await, |result| {
                            HostCommand::AuthorizeInput {
                                publication_id,
                                room_id: room_id.clone(),
                                result,
                            }
                        })
                        .await?
                        .map_err(anyhow::Error::msg)
                    },
                    registration,
                )
                .await
                .unwrap_or_else(|_| Err(anyhow!("capture_cancelled")));
                (id, publication_id, room_id, cancel, authority)
            }
            .boxed(),
        );
        Ok(None)
    }

    pub(super) fn finish_authorization(
        &mut self,
        (id, publication_id, room_id, cancel, authority): Authorization,
    ) -> Vec<Value> {
        let cancelled = cancel.is_aborted();
        if !cancelled {
            if let Some(capture) = self.publications.get_mut(&publication_id) {
                capture.pending = None;
            }
        }
        let result = authority.and_then(|authority| {
            anyhow::ensure!(!cancelled, "capture_cancelled");
            anyhow::ensure!(authority.is_current(), "room_unavailable");
            if let Some(permit) = self.external_page.permits.get(&publication_id) {
                anyhow::ensure!(
                    permit.room == room_id && !permit.stopped(),
                    "capture_room_mismatch"
                );
                return Ok(permit.descriptor(self.port));
            }
            let permit = self.inputs.permit(
                publication_id,
                room_id,
                self.external_requests.clone(),
                authority,
            );
            let watching = permit.clone();
            self.external_revocations.push(
                async move {
                    let mut authority = watching.authority.clone();
                    let mut cancelled = watching.cancelled();
                    tokio::select! {
                        _ = authority.retired() => {},
                        _ = cancelled.wait_for(|cancelled| *cancelled) => {},
                    }
                    (watching.publication, watching.id)
                }
                .boxed(),
            );
            let descriptor = permit.descriptor(self.port);
            self.external_page.permits.insert(publication_id, permit);
            Ok(descriptor)
        });
        vec![control_reply(id, result)]
    }

    pub(super) fn finish_revocation(
        &mut self,
        (publication_id, permit_id): (Uuid, Uuid),
    ) -> Vec<Value> {
        if !self
            .external_page
            .permits
            .get(&publication_id)
            .is_some_and(|permit| permit.id == permit_id)
        {
            return Vec::new();
        }
        self.external_page.remove(publication_id);
        let event = external_input_event(publication_id, None, None, true, None);
        vec![event]
    }

    pub(super) fn finish_request(&mut self, request: whip::Request) -> Vec<Value> {
        match request {
            whip::Request::Inspect {
                permit,
                generation,
                response,
            } => {
                let result =
                    if permit.stopped() {
                        Err(StatusCode::GONE)
                    } else if self.external_page.resources.get(&generation).is_some_and(
                        |resource| resource.permit == permit.id && !resource.control.is_stopped(),
                    ) {
                        Ok(())
                    } else {
                        Err(StatusCode::NOT_FOUND)
                    };
                let _ = response.send(result);
            }
            whip::Request::Offer {
                permit,
                offer,
                response,
            } => {
                if permit.stopped()
                    || !self
                        .external_page
                        .permits
                        .get(&permit.publication)
                        .is_some_and(|p| Arc::ptr_eq(p, &permit))
                {
                    let _ = response.send(Err(StatusCode::GONE));
                    return Vec::new();
                }
                let commands = self.commands.clone();
                let capture = self.publications.entry(permit.publication).or_default();
                let Ok((cancel, registration)) =
                    capture.prepare(SourceKind::External, capture.audio_settings)
                else {
                    let _ = response.send(Err(StatusCode::CONFLICT));
                    return Vec::new();
                };
                let replaces = capture.source().map(SourceLease::producer_id);
                self.external_offers.push(
                    async move {
                        let mut response = response;
                        let result = whip::prepare(
                            &permit,
                            commands,
                            offer,
                            replaces,
                            registration,
                            &mut response,
                        )
                        .await;
                        (permit, cancel, response, result)
                    }
                    .boxed(),
                );
            }
            whip::Request::Delete {
                permit,
                generation,
                response,
            } => {
                let Some(resource) = self
                    .external_page
                    .resources
                    .get_mut(&generation)
                    .filter(|r| r.permit == permit.id)
                else {
                    response.send_replace(Some(StatusCode::NOT_FOUND));
                    return Vec::new();
                };
                if resource.termination.request_delete(response) {
                    resource.control.stop();
                }
            }
        }

        Vec::new()
    }

    pub(super) fn finish_offer(
        &mut self,
        (permit, cancel, response, prepared): Offer,
    ) -> Vec<Value> {
        let publication_id = permit.publication;
        if cancel.is_aborted() || permit.stopped() || response.is_closed() {
            if !cancel.is_aborted() {
                if let Some(capture) = self.publications.get_mut(&publication_id) {
                    capture.pending = None;
                }
            }
            drop(prepared);
            let _ = response.send(Err(StatusCode::GONE));
            return Vec::new();
        }
        match prepared {
            Ok(mut prepared) => {
                let generation = prepared.lease.id;
                let (cancel, registration) = AbortHandle::new_pair();
                let pending = self
                    .publications
                    .get_mut(&publication_id)
                    .unwrap()
                    .pending
                    .as_mut()
                    .unwrap();
                pending.request = cancel.clone();
                pending.phase = CapturePhase::WaitingForExternal(generation);
                let ended = prepared
                    .lease
                    .ended
                    .take()
                    .expect("external generation owns completion");
                self.external_page.resources.insert(
                    generation,
                    whip::Resource {
                        permit: permit.id,
                        control: prepared.lease.control(),
                        termination: Default::default(),
                    },
                );
                self.external_ends.push(
                    async move {
                        (
                            publication_id,
                            generation,
                            ended
                                .await
                                .unwrap_or_else(|_| Err("external_input_stopped".into())),
                        )
                    }
                    .boxed(),
                );
                if response.send(Ok((generation, prepared.answer))).is_err() {
                    prepared.lease.stop();
                }
                self.external_ready.push(
                    async move {
                        let mut revoked = permit.cancelled();
                        let work = async {
                            prepared.lease.ready().await?;
                            Ok(prepared.lease)
                        };
                        let result = tokio::select! {
                            result = Abortable::new(work, registration) => result.unwrap_or_else(|_| Err(anyhow!("capture_cancelled"))),
                            _ = revoked.wait_for(|value| *value) => Err(anyhow!("capture_cancelled")),
                        };
                        (permit, generation, cancel, result)
                    }
                    .boxed(),
                );
            }
            Err(error) => {
                if let Some(capture) = self.publications.get_mut(&publication_id) {
                    capture.pending = None;
                }
                let _ = response.send(Err(StatusCode::UNPROCESSABLE_ENTITY));
                let reason = error.to_string();
                let retired = reason == "room_unavailable";
                if retired {
                    self.external_page.remove(publication_id);
                }
                let event = self
                    .publications
                    .get(&publication_id)
                    .unwrap()
                    .external_event(publication_id, false, retired, Some(&reason));
                return vec![event];
            }
        }

        Vec::new()
    }

    pub(super) fn finish_ready(
        &mut self,
        (permit, generation, cancel, result): Readiness,
    ) -> Vec<Value> {
        let publication_id = permit.publication;
        let Some(capture) = self.publications.get_mut(&publication_id) else {
            drop(result);
            return Vec::new();
        };
        let Some(pending) = capture.pending_for(generation) else {
            drop(result);
            return Vec::new();
        };
        if cancel.is_aborted() || permit.stopped() {
            capture.pending = None;
            drop(result);
            return Vec::new();
        }
        let event = match result {
            Ok(lease) if !lease.is_stopped() => {
                pending.phase = CapturePhase::Prepared(SourceLease::External(lease));
                capture.external_event(publication_id, true, false, None)
            }
            // The producer ended after reporting readiness. Its terminal
            // result owns the error and retirement of this generation.
            Ok(_) => return Vec::new(),
            Err(error) => {
                let error = error.to_string();
                let retired = error == "room_unavailable";
                capture.pending = None;
                if retired {
                    self.external_page.remove(publication_id);
                }
                let event = capture.external_event(publication_id, false, retired, Some(&error));
                match self.external_page.resources.get(&generation) {
                    Some(resource) => {
                        external_format_event(event, resource.control.unsupported_video_format())
                    }
                    None => event,
                }
            }
        };
        vec![event]
    }

    pub(super) fn finish_end(
        &mut self,
        (publication_id, generation, ended): ExternalEnd,
    ) -> Vec<Value> {
        let Some(resource) = self.external_page.resources.get_mut(&generation) else {
            return Vec::new();
        };
        resource.termination.finish(ended);
        if self
            .publications
            .get_mut(&publication_id)
            .and_then(|capture| capture.pending_for(generation))
            .is_some_and(|pending| matches!(pending.phase, CapturePhase::Committing(_)))
        {
            return Vec::new();
        }
        self.retire_external(publication_id, generation)
            .into_iter()
            .collect()
    }
}
