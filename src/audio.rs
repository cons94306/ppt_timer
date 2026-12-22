use rodio::{DeviceSinkBuilder, MixerDeviceSink, Player};
use std::fs::File;
use std::io::{BufReader, Cursor};
use std::path::Path;
use std::sync::{Arc, Mutex};

const DEFAULT_RING_WAV: &[u8] = include_bytes!("../ring.wav");

pub struct SoundPlayer {
    sink: Option<MixerDeviceSink>,
    active_players: Arc<Mutex<Vec<Player>>>,
}

impl SoundPlayer {
    pub fn new() -> Self {
        let sink = DeviceSinkBuilder::open_default_sink().ok();
        Self {
            sink,
            active_players: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub fn play(&mut self, file_path: &str) {
        if self.sink.is_none() {
            self.sink = DeviceSinkBuilder::open_default_sink().ok();
        }
        let Some(sink) = &self.sink else {
            return;
        };

        // Prune finished players
        if let Ok(mut players) = self.active_players.lock() {
            players.retain(|p| !p.empty());
        }

        let trimmed = file_path.trim();
        let player_res = if !trimmed.is_empty() && Path::new(trimmed).exists() {
            match File::open(trimmed) {
                Ok(f) => rodio::play(sink.mixer(), BufReader::new(f)),
                Err(_) => rodio::play(sink.mixer(), Cursor::new(DEFAULT_RING_WAV)),
            }
        } else {
            rodio::play(sink.mixer(), Cursor::new(DEFAULT_RING_WAV))
        };

        if let Ok(player) = player_res {
            if let Ok(mut players) = self.active_players.lock() {
                players.push(player);
            }
        }
    }

    pub fn stop(&self) {
        if let Ok(mut players) = self.active_players.lock() {
            for p in players.drain(..) {
                p.stop();
            }
        }
    }
}
