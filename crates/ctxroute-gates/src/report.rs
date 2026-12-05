//! The verdict of one gate.

/// What one gate examined and what it found.
pub struct Report {
    pub gate: &'static str,
    /// How many items the gate examined (anti-vacuity: zero is a failure, never a pass).
    pub examined: usize,
    pub unit: &'static str,
    pub violations: Vec<String>,
    /// What the gate could not judge, said out loud (an unchecked axis is `unknown`, never ok).
    pub note: Option<String>,
}

impl Report {
    pub fn new(gate: &'static str, unit: &'static str) -> Self {
        Self { gate, examined: 0, unit, violations: Vec::new(), note: None }
    }

    /// Green only when something was examined AND nothing was found.
    pub fn passed(&self) -> bool {
        self.examined > 0 && self.violations.is_empty()
    }

    pub fn render(&self) -> String {
        let mut head = format!("{}: {} {} examined", self.gate, self.examined, self.unit);
        if let Some(note) = &self.note {
            head.push_str(&format!(" [{note}]"));
        }
        if self.examined == 0 {
            return format!("{head} -> RED (examined nothing: the gate cannot see)");
        }
        if self.violations.is_empty() {
            return format!("{head} -> ok");
        }
        let mut text = format!("{head} -> RED ({} violation(s))", self.violations.len());
        for v in &self.violations {
            text.push_str("\n  - ");
            text.push_str(v);
        }
        text
    }
}
