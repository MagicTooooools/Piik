use piik_channel_native::{
    input::SourceView,
    peer::{PreparationAttempt, SourceAudioState},
};
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

#[derive(Serialize)]
#[serde(
    tag = "type",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum ControlEvent {
    PickerReady {
        request_id: String,
        capture_id: Uuid,
    },
    InputState {
        publication_id: Uuid,
        state: SourceView,
    },
    CaptureAudioState {
        publication_id: Uuid,
        state: SourceAudioState,
    },
    CaptureAudioFailed {
        publication_id: Uuid,
    },
    CaptureRebound {
        previous_publication_id: Uuid,
        publication_id: Uuid,
        capture_id: Uuid,
        session_id: Uuid,
        room_id: String,
    },
    CaptureEnded {
        publication_id: Uuid,
        capture_id: Uuid,
        failed: bool,
    },
    NativePreparation {
        attempts: Vec<PreparationAttempt>,
    },
    VoiceShortcut {
        action: Action,
        activated_at_ms: u64,
    },
}

impl ControlEvent {
    pub(super) fn into_value(self) -> Value {
        serde_json::to_value(self).expect("control event serializes to JSON")
    }
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    ToggleMicrophone,
    ToggleListening,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn control_events_match_wire_text() {
        use crate::app::captures::capture_end_event;
        use piik_channel_native::{input::Mode, peer::SourceMicrophoneSettings};

        let publication_id = Uuid::from_u128(1);
        let capture_id = Uuid::from_u128(2);
        let input = |stop_shortcut_label| ControlEvent::InputState {
            publication_id,
            state: SourceView {
                mode: Mode::Off,
                platform: "windows",
                requests: vec![],
                gamepad: None,
                simultaneous: false,
                can_set_stop_shortcut: true,
                stop_shortcut: None,
                stop_shortcut_label,
            },
        };
        for (event, expected) in [
            (
                ControlEvent::NativePreparation { attempts: vec![] },
                r#"{"attempts":[],"type":"native_preparation"}"#,
            ),
            (
                ControlEvent::VoiceShortcut {
                    action: Action::ToggleMicrophone,
                    activated_at_ms: 123,
                },
                r#"{"action":"toggle_microphone","activatedAtMs":123,"type":"voice_shortcut"}"#,
            ),
            (
                ControlEvent::VoiceShortcut {
                    action: Action::ToggleListening,
                    activated_at_ms: 456,
                },
                r#"{"action":"toggle_listening","activatedAtMs":456,"type":"voice_shortcut"}"#,
            ),
            (
                ControlEvent::PickerReady {
                    request_id: "pick".into(),
                    capture_id,
                },
                r#"{"captureId":"00000000-0000-0000-0000-000000000002","requestId":"pick","type":"picker_ready"}"#,
            ),
            (
                input(None),
                r#"{"publicationId":"00000000-0000-0000-0000-000000000001","state":{"canSetStopShortcut":true,"mode":"off","platform":"windows","requests":[],"simultaneous":false},"type":"input_state"}"#,
            ),
            (
                input(Some(None)),
                r#"{"publicationId":"00000000-0000-0000-0000-000000000001","state":{"canSetStopShortcut":true,"mode":"off","platform":"windows","requests":[],"simultaneous":false,"stopShortcutLabel":null},"type":"input_state"}"#,
            ),
            (
                input(Some(Some("F1".into()))),
                r#"{"publicationId":"00000000-0000-0000-0000-000000000001","state":{"canSetStopShortcut":true,"mode":"off","platform":"windows","requests":[],"simultaneous":false,"stopShortcutLabel":"F1"},"type":"input_state"}"#,
            ),
            (
                ControlEvent::CaptureAudioState {
                    publication_id,
                    state: SourceAudioState {
                        source_audio: true,
                        microphone: SourceMicrophoneSettings {
                            enabled: true,
                            device_id: "mic".into(),
                            volume: 0.5,
                        },
                    },
                },
                r#"{"publicationId":"00000000-0000-0000-0000-000000000001","state":{"microphone":{"deviceId":"mic","enabled":true,"volume":0.5},"sourceAudio":true},"type":"capture_audio_state"}"#,
            ),
            (
                ControlEvent::CaptureAudioFailed { publication_id },
                r#"{"publicationId":"00000000-0000-0000-0000-000000000001","type":"capture_audio_failed"}"#,
            ),
            (
                ControlEvent::CaptureRebound {
                    previous_publication_id: Uuid::from_u128(4),
                    publication_id,
                    capture_id,
                    session_id: Uuid::from_u128(3),
                    room_id: "room".into(),
                },
                r#"{"captureId":"00000000-0000-0000-0000-000000000002","previousPublicationId":"00000000-0000-0000-0000-000000000004","publicationId":"00000000-0000-0000-0000-000000000001","roomId":"room","sessionId":"00000000-0000-0000-0000-000000000003","type":"capture_rebound"}"#,
            ),
            (
                capture_end_event(publication_id, capture_id, None),
                r#"{"captureId":"00000000-0000-0000-0000-000000000002","failed":false,"publicationId":"00000000-0000-0000-0000-000000000001","type":"capture_ended"}"#,
            ),
            (
                capture_end_event(publication_id, capture_id, Some(Ok(()))),
                r#"{"captureId":"00000000-0000-0000-0000-000000000002","failed":false,"publicationId":"00000000-0000-0000-0000-000000000001","type":"capture_ended"}"#,
            ),
            (
                capture_end_event(publication_id, capture_id, Some(Err("ended".into()))),
                r#"{"captureId":"00000000-0000-0000-0000-000000000002","failed":true,"publicationId":"00000000-0000-0000-0000-000000000001","type":"capture_ended"}"#,
            ),
        ] {
            assert_eq!(event.into_value().to_string(), expected);
        }
    }
}
