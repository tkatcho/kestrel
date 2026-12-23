//! Headless client state store for Kestrel (100% independent of `gpui`).
//!
//! Keeps all navigation, thread (side drawer + inline Reddit branch), multi-stream
//! grid/focus, and persisted per-user stream audio preferences cleanly unit-testable.

use std::collections::{HashMap, HashSet};

use kestrel_proto::ids::{ChannelId, MessageId, ServerId, StreamId, UserId, VoiceRoomId};
use kestrel_proto::wire::{AudioRoute, UserStreamAudioPref};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum RailTab {
    #[default]
    All,
    Chat,
    Servers,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum StreamLayout {
    #[default]
    Split,
    Theater,
    Chat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum StreamViewMode {
    #[default]
    Grid,
    Focus,
}

#[derive(Debug, Clone, Default)]
pub struct ClientStore {
    pub rail_tab: RailTab,
    pub active_server: Option<ServerId>,
    pub active_channel: Option<ChannelId>,
    pub active_voice_room: Option<VoiceRoomId>,
    pub self_muted: bool,
    pub self_deafened: bool,
    pub sharing_screen: bool,

    /// Right-side Thread Drawer (opened when clicking a thread title).
    pub side_thread_root: Option<MessageId>,
    /// Inline Reddit-style expanded thread branches (toggled via the `>` arrow).
    pub inline_expanded_threads: HashSet<MessageId>,

    /// Multi-stream watching state across Split, Theater, and Chat (+ PiP).
    pub stream_layout: StreamLayout,
    pub stream_view_mode: StreamViewMode,
    pub watched_streams: Vec<StreamId>,
    pub focused_stream: Option<StreamId>,
    pub stream_audio_route: AudioRoute,

    /// Persisted per-user stream volume (`0..=200%`) and mute state across sessions.
    pub user_stream_prefs: HashMap<UserId, UserStreamAudioPref>,
}

impl ClientStore {
    #[must_use]
    pub fn new() -> Self {
        Self {
            stream_audio_route: AudioRoute::AppOnly,
            ..Self::default()
        }
    }

    /// Clicking a thread title opens it on the right side drawer.
    pub fn open_side_thread(&mut self, root_id: MessageId) {
        self.side_thread_root = Some(root_id);
    }

    pub fn close_side_thread(&mut self) {
        self.side_thread_root = None;
    }

    /// Clicking the `>` arrow drops replies inline under a Reddit-style tree rail.
    pub fn toggle_inline_thread(&mut self, root_id: MessageId) -> bool {
        if self.inline_expanded_threads.contains(&root_id) {
            self.inline_expanded_threads.remove(&root_id);
            false
        } else {
            self.inline_expanded_threads.insert(root_id);
            true
        }
    }

    /// Watches a stream concurrently (supporting 1–3+ simultaneous streams).
    pub fn watch_stream(&mut self, stream_id: StreamId) {
        if !self.watched_streams.contains(&stream_id) {
            self.watched_streams.push(stream_id);
        }
        if self.focused_stream.is_none() {
            self.focused_stream = Some(stream_id);
        }
    }

    /// Clicking any stream tile switches spotlight focus cleanly to that stream.
    pub fn focus_stream(&mut self, stream_id: StreamId) {
        self.watch_stream(stream_id);
        self.stream_view_mode = StreamViewMode::Focus;
        self.focused_stream = Some(stream_id);
    }

    /// Updates & remembers a specific streamer's volume (0–200%) and mute flag.
    pub fn set_user_stream_audio(
        &mut self,
        target_user_id: UserId,
        volume_percent: u16,
        muted: bool,
    ) {
        let clamped = volume_percent.min(200);
        self.user_stream_prefs.insert(
            target_user_id,
            UserStreamAudioPref {
                target_user_id,
                volume_percent: clamped,
                muted: muted || clamped == 0,
            },
        );
    }

    #[must_use]
    pub fn user_stream_audio(&self, target_user_id: UserId) -> UserStreamAudioPref {
        self.user_stream_prefs
            .get(&target_user_id)
            .copied()
            .unwrap_or(UserStreamAudioPref {
                target_user_id,
                volume_percent: 100,
                muted: false,
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supports_dual_thread_ux_and_multistream_focus_switching() {
        let mut store = ClientStore::new();
        let root = MessageId::new();

        // Arrow toggles inline Reddit-style branch without opening side drawer
        assert!(store.toggle_inline_thread(root));
        assert!(store.side_thread_root.is_none());

        // Clicking title opens right-side drawer
        store.open_side_thread(root);
        assert_eq!(store.side_thread_root, Some(root));

        // Multi-stream watching & click-to-focus switching
        let s1 = StreamId::new();
        let s2 = StreamId::new();
        store.watch_stream(s1);
        store.watch_stream(s2);
        assert_eq!(store.watched_streams.len(), 2);

        store.focus_stream(s2);
        assert_eq!(store.stream_view_mode, StreamViewMode::Focus);
        assert_eq!(store.focused_stream, Some(s2));

        // Persisted per-user stream volume (clamped to 200%)
        let maren = UserId::new();
        store.set_user_stream_audio(maren, 250, false);
        let pref = store.user_stream_audio(maren);
        assert_eq!(pref.volume_percent, 200);
        assert!(!pref.muted);
    }
}
