//! Fim da cauda de um filtro.

/// -400 dB: muito abaixo do que se ouve e muito acima do que deixa a conta lenta.
const INAUDIBLE: f32 = 1e-20;

/// Zera a memória de um filtro que já se calou.
///
/// No silêncio, ela encolhe para sempre até números que o processador calcula dezenas de vezes mais
/// devagar. Chamar a cada poucos quadros basta para nunca chegar lá.
pub fn cut_tail<'a>(memory: impl IntoIterator<Item = &'a mut f32>) {
    for value in memory {
        if value.abs() < INAUDIBLE {
            *value = 0.0;
        }
    }
}
