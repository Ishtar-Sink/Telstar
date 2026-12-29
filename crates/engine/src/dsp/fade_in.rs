use crate::frame::{milliseconds, Frame};

const LENGTH: usize = milliseconds(1500);

/// Subida do silêncio ao volume normal, para dar tempo de reagir a um som alto demais.
#[derive(Debug, Default)]
pub struct FadeIn {
    elapsed: usize,
}

impl FadeIn {
    pub fn restart(&mut self) {
        self.elapsed = 0;
    }

    pub fn process(&mut self, block: &mut [Frame]) {
        for frame in block {
            if self.elapsed >= LENGTH {
                return;
            }
            // Ao quadrado, a subida soa por igual do começo ao fim.
            let gain = (self.elapsed as f32 / LENGTH as f32).powi(2);
            *frame = frame.map(|sample| sample * gain);
            self.elapsed += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rises_without_jumps_and_then_leaves_the_sound_alone() {
        let mut fade = FadeIn::default();
        for _ in 0..2 {
            fade.restart();
            let mut block = vec![[1.0, -1.0]; LENGTH + 10];
            fade.process(&mut block);
            assert_eq!(block[0][0], 0.0);
            assert!(block.windows(2).all(|pair| (0.0..0.001).contains(&(pair[1][0] - pair[0][0]))));
            assert_eq!(block[LENGTH..], [[1.0, -1.0]; 10]);
        }
    }
}
