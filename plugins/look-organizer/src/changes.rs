use plugins::prelude::*;

/// The parts of the look that the player changed and may not have saved.
#[derive(Debug, Default)]
pub struct Changes(Vec<LookPart>);

impl Changes {
    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    /// Adds what is not the same in both looks.
    pub fn note(&mut self, before: &Look, after: &Look) {
        if before == after {
            return;
        }
        for &part in LookPart::ALL {
            if before.garment(part) != after.garment(part) && !self.0.contains(&part) {
                self.0.push(part);
            }
        }
    }

    /// What is worn now with only the changes of the one that is tried on. The clothes of a gender do not go with those of the other.
    pub fn over(&self, tried: &Look, now: &Look) -> Look {
        if tried.gender != now.gender {
            return tried.clone();
        }
        let mut look = now.clone();
        look.take_from(tried, &self.0);
        look
    }
}
