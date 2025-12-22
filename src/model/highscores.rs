use super::*;

const MAX_HIGH_SCORES: usize = 5;

#[turbo::serialize]
pub struct HighScores {
    pub scores: Vec<u32>,
}

impl Default for HighScores {
    fn default() -> Self {
        Self::new()
    }
}

impl HighScores {
    pub fn new() -> Self {
        Self {
            scores: Vec::with_capacity(MAX_HIGH_SCORES),
        }
    }

    /// Load high scores from local storage
    pub fn load_from_storage() -> Self {
        match local::load() {
            Ok(bytes) => {
                // Try to deserialize the bytes into HighScores
                if let Ok(scores) = borsh::from_slice::<HighScores>(&bytes) {
                    scores
                } else {
                    Self::new()
                }
            }
            Err(_) => Self::new(),
        }
    }

    /// Save high scores to local storage
    pub fn save_to_storage(&self) {
        if let Ok(bytes) = borsh::to_vec(self) {
            let _ = local::save(&bytes);
        }
    }

    /// Add a new score and return true if it's a new high score
    pub fn add_score(&mut self, score: u32) -> bool {
        if score == 0 {
            return false;
        }

        let is_high_score = self.scores.is_empty() 
            || self.scores.len() < MAX_HIGH_SCORES 
            || score > *self.scores.last().unwrap_or(&0);

        self.scores.push(score);
        self.scores.sort_by(|a, b| b.cmp(a)); // Sort descending
        self.scores.truncate(MAX_HIGH_SCORES);
        self.save_to_storage();

        is_high_score
    }

    /// Get the highest score
    pub fn best(&self) -> u32 {
        *self.scores.first().unwrap_or(&0)
    }

    /// Check if a score would be a new high score
    pub fn is_new_high_score(&self, score: u32) -> bool {
        score > 0 && (self.scores.is_empty() || score > self.best())
    }
}
