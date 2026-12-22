//! Touches dont l'appui est arrivé jusqu'au système. Leur relâchement ne doit jamais être
//! avalé : le système les croirait enfoncées pour toujours, même une fois l'app quittée.

const WORDS: usize = 12;

/// Ensemble de codes de touches (0 à 767, assez pour les codes evdev). Taille fixe :
/// utilisable dans un hook, sans allocation.
#[derive(Default, Debug)]
pub struct PassedKeys([u64; WORDS]);

impl PassedKeys {
    pub fn insert(&mut self, code: u16) {
        if let Some(word) = self.0.get_mut(usize::from(code) / 64) {
            *word |= 1 << (code % 64);
        }
    }

    /// Retire une touche ; vrai si elle était présente.
    fn remove(&mut self, code: u16) -> bool {
        let Some(word) = self.0.get_mut(usize::from(code) / 64) else {
            return false;
        };
        let bit = 1 << (code % 64);
        let present = *word & bit != 0;
        *word &= !bit;
        present
    }

    /// Corrige la décision du hook (`swallow`) et retient les appuis transmis. Rend vrai
    /// si l'événement doit être avalé.
    pub fn filter(&mut self, code: u16, down: bool, swallow: bool) -> bool {
        if down {
            if !swallow {
                self.insert(code);
            }
            swallow
        } else {
            let passed = self.remove(code);
            swallow && !passed
        }
    }

    /// Vide l'ensemble et rend les touches qu'il contenait (hors du hook : alloue).
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub fn drain(&mut self) -> Vec<u16> {
        (0..(WORDS * 64) as u16)
            .filter(|code| self.remove(*code))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CTRL: u16 = 0xA3;

    #[test]
    fn release_goes_through_when_press_did() {
        let mut p = PassedKeys::default();
        // Enfoncée avant le verrouillage, répétée puis relâchée pendant.
        assert!(!p.filter(CTRL, true, false));
        assert!(p.filter(CTRL, true, true));
        assert!(!p.filter(CTRL, false, true));
        // L'appui suivant est avalé en entier.
        assert!(p.filter(CTRL, true, true));
        assert!(p.filter(CTRL, false, true));
    }

    #[test]
    fn key_already_down_when_hook_starts_is_released() {
        let mut p = PassedKeys::default();
        p.insert(CTRL);
        assert!(p.filter(CTRL + 1, false, true));
        assert!(!p.filter(CTRL, false, true));
        assert!(p.filter(CTRL, false, true));
    }

    #[test]
    fn drain_returns_held_keys_once() {
        let mut p = PassedKeys::default();
        for code in [0, 63, 64, 767, 768, u16::MAX] {
            p.filter(code, true, false);
        }
        assert_eq!(p.drain(), vec![0, 63, 64, 767]);
        assert!(p.drain().is_empty());
    }
}
