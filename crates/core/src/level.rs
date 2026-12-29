use serde::{Deserialize, Serialize};

use crate::Mix;

/// Volume de um controle, de 0 a 1 na posição do controle deslizante, e não em ganho.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Level {
    volume: f32,
    pub muted: bool,
    /// Segura o volume; o mudo continua livre. Só vale para os canais e o geral.
    #[serde(default)]
    pub locked: bool,
}

impl Level {
    /// Não muda nada no som.
    pub const FULL: Self = Self { volume: 1.0, muted: false, locked: false };

    pub fn new(volume: f32) -> Self {
        Self { volume: clamp(volume), muted: false, locked: false }
    }

    pub fn volume(&self) -> f32 {
        self.volume
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.volume = clamp(volume);
    }

    /// Ganho linear. A curva cúbica acompanha o ouvido: metade do curso soa como metade do volume.
    pub fn gain(&self) -> f32 {
        if self.muted {
            0.0
        } else {
            self.volume.powi(3)
        }
    }
}

fn clamp(volume: f32) -> f32 {
    if volume.is_finite() {
        volume.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Os níveis de um controle nas duas mixagens, independentes entre si.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct MixLevels {
    pub monitor: Level,
    pub stream: Level,
}

impl MixLevels {
    pub fn uniform(volume: f32) -> Self {
        Self { monitor: Level::new(volume), stream: Level::new(volume) }
    }

    pub fn get(&self, mix: Mix) -> &Level {
        match mix {
            Mix::Monitor => &self.monitor,
            Mix::Stream => &self.stream,
        }
    }

    pub fn get_mut(&mut self, mix: Mix) -> &mut Level {
        match mix {
            Mix::Monitor => &mut self.monitor,
            Mix::Stream => &mut self.stream,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn volume_is_kept_inside_the_slider_range() {
        assert_eq!(Level::new(1.7).volume(), 1.0);
        assert_eq!(Level::new(-0.2).volume(), 0.0);
        assert_eq!(Level::new(f32::NAN).volume(), 0.0);
    }

    #[test]
    fn muting_silences_without_losing_the_volume() {
        let mut level = Level::new(0.5);
        level.muted = true;
        assert_eq!(level.gain(), 0.0);
        assert_eq!(level.volume(), 0.5);
    }
}
