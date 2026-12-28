use std::{
    f32::consts::TAU,
    sync::atomic::{AtomicU64, Ordering::Relaxed},
};

use telstar_core::{Level, MuteCue};

use super::crossfade::Crossfade;
use crate::frame::{milliseconds, Frame, SAMPLE_RATE, SILENCE};

const LOW_NOTE: f32 = 440.0;
const HIGH_NOTE: f32 = 659.26;
const NOTE_LENGTH: usize = milliseconds(90);
const ATTACK: usize = milliseconds(6);
const PEAK: f32 = 0.35;

/// Pedido de som de mudo, entregue à linha de áudio num único atômico:
/// número do pedido (31 bits), tipo (1 bit) e ganho (32 bits).
#[derive(Debug, Default)]
pub struct CueTrigger(AtomicU64);

impl CueTrigger {
    pub fn play(&self, cue: MuteCue, volume: f32) {
        let gain = u64::from(Level::new(volume).gain().to_bits());
        let kind = u64::from(cue == MuteCue::Unmuted) << 32;
        // Dois pedidos simultâneos disputam o mesmo número; perder um deles não faz falta.
        let request = (self.0.load(Relaxed) >> 33).wrapping_add(1) << 33;
        self.0.store(request | kind | gain, Relaxed);
    }
}

/// Toca duas notas curtas e suaves: descendo ao mutar, subindo ao desmutar.
#[derive(Debug)]
pub struct CuePlayer {
    seen: u64,
    notes: [f32; 2],
    gain: f32,
    position: usize,
    fade: Crossfade,
}

impl Default for CuePlayer {
    fn default() -> Self {
        Self {
            seen: 0,
            notes: [0.0; 2],
            gain: 0.0,
            position: NOTE_LENGTH * 2,
            fade: Crossfade::default(),
        }
    }
}

impl CuePlayer {
    pub fn poll(&mut self, trigger: &CueTrigger) {
        let request = trigger.0.load(Relaxed);
        if request == self.seen {
            return;
        }
        self.seen = request;
        self.gain = f32::from_bits(request as u32);
        self.notes =
            if request >> 32 & 1 == 1 { [LOW_NOTE, HIGH_NOTE] } else { [HIGH_NOTE, LOW_NOTE] };
        self.position = 0;
        self.fade.begin();
    }

    pub fn is_playing(&self) -> bool {
        self.position < NOTE_LENGTH * 2 || self.fade.is_active()
    }

    pub fn next_frame(&mut self) -> Frame {
        let frame = match self.notes.get(self.position / NOTE_LENGTH) {
            Some(&note) => [self.gain * PEAK * note_sample(note, self.position % NOTE_LENGTH); 2],
            None => SILENCE,
        };
        self.position = (self.position + 1).min(NOTE_LENGTH * 2);
        self.fade.process(frame)
    }
}

fn note_sample(frequency: f32, index: usize) -> f32 {
    let attack = (index as f32 / ATTACK as f32).min(1.0);
    let decay = 1.0 - index as f32 / NOTE_LENGTH as f32;
    let phase = TAU * frequency * index as f32 / SAMPLE_RATE as f32;
    attack * decay * decay * phase.sin()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn play(cue: MuteCue, volume: f32) -> Vec<f32> {
        let trigger = CueTrigger::default();
        let mut player = CuePlayer::default();
        player.poll(&trigger);
        assert!(!player.is_playing());
        trigger.play(cue, volume);
        player.poll(&trigger);
        std::iter::from_fn(|| player.is_playing().then(|| player.next_frame()[0])).collect()
    }

    fn crossings(samples: &[f32]) -> usize {
        samples.windows(2).filter(|pair| pair[0] <= 0.0 && pair[1] > 0.0).count()
    }

    #[test]
    fn muting_goes_down_and_unmuting_goes_up() {
        let muted = play(MuteCue::Muted, 1.0);
        let unmuted = play(MuteCue::Unmuted, 1.0);
        assert!(crossings(&muted[..NOTE_LENGTH]) > crossings(&muted[NOTE_LENGTH..]));
        assert!(crossings(&unmuted[..NOTE_LENGTH]) < crossings(&unmuted[NOTE_LENGTH..]));
    }

    #[test]
    fn is_soft_free_of_clicks_and_follows_the_volume() {
        let peak = |samples: &[f32]| samples.iter().fold(0f32, |peak, s| peak.max(s.abs()));
        let loud = play(MuteCue::Muted, 1.0);
        assert!(peak(&loud) > 0.2 && peak(&loud) < PEAK);
        assert!(loud.windows(2).all(|pair| (pair[1] - pair[0]).abs() < 0.04));
        assert!(peak(&play(MuteCue::Muted, 0.5)) < peak(&loud) / 4.0);
        assert_eq!(peak(&play(MuteCue::Muted, 0.0)), 0.0);
    }
}
