//! Local-only progress tracking. No backend, no account, no network: the whole
//! learner profile lives in `localStorage` as one compact string.

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Skill {
    #[default]
    Reading,
    Listening,
    Writing,
    Speaking,
    Exam,
}

impl Skill {
    pub fn label(self) -> &'static str {
        match self {
            Skill::Reading => "Lesen",
            Skill::Listening => "Hören",
            Skill::Writing => "Schreiben",
            Skill::Speaking => "Sprechen",
            Skill::Exam => "Prüfung",
        }
    }
}

#[derive(Clone, Default)]
pub struct Progress {
    pub reading: u32,
    pub listening: u32,
    pub writing: u32,
    pub speaking: u32,
    pub exams: u32,
    pub xp: u32,
    pub streak: u32,
    pub last_day: i64,
}

const STORAGE_KEY: &str = "klartext-b1-progress-v1";

fn day_number() -> i64 {
    (js_sys::Date::now() / 86_400_000.0).floor() as i64
}

fn field(parts: &[&str], index: usize) -> u32 {
    parts.get(index).and_then(|s| s.parse().ok()).unwrap_or(0)
}

impl Progress {
    pub fn load() -> Self {
        let raw = web_sys::window()
            .and_then(|w| w.local_storage().ok().flatten())
            .and_then(|s| s.get_item(STORAGE_KEY).ok().flatten())
            .unwrap_or_default();

        let mut p = Progress::default();
        let parts: Vec<&str> = raw.split('|').collect();
        p.reading = field(&parts, 0);
        p.listening = field(&parts, 1);
        p.writing = field(&parts, 2);
        p.speaking = field(&parts, 3);
        p.exams = field(&parts, 4);
        p.xp = field(&parts, 5);
        p.streak = field(&parts, 6);
        p.last_day = parts
            .get(7)
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);

        // A gap of more than one day breaks the streak.
        if p.last_day != 0 && p.last_day < day_number() - 1 {
            p.streak = 0;
        }
        p
    }

    pub fn save(&self) {
        let raw = format!(
            "{}|{}|{}|{}|{}|{}|{}|{}",
            self.reading,
            self.listening,
            self.writing,
            self.speaking,
            self.exams,
            self.xp,
            self.streak,
            self.last_day
        );
        if let Some(storage) = web_sys::window()
            .and_then(|w| w.local_storage().ok().flatten())
        {
            let _ = storage.set_item(STORAGE_KEY, &raw);
        }
    }

    pub fn best(&self, skill: Skill) -> u32 {
        match skill {
            Skill::Reading => self.reading,
            Skill::Listening => self.listening,
            Skill::Writing => self.writing,
            Skill::Speaking => self.speaking,
            Skill::Exam => self.exams,
        }
    }

    /// Record a new result. Returns the XP gained.
    pub fn record(&mut self, skill: Skill, score: u32) -> u32 {
        let d = day_number();
        if self.last_day != d {
            self.streak = if self.last_day + 1 == d {
                self.streak + 1
            } else {
                1
            };
            self.last_day = d;
        }

        let gained = (score / 10).max(1);
        self.xp += gained;

        match skill {
            Skill::Reading => self.reading = self.reading.max(score),
            Skill::Listening => self.listening = self.listening.max(score),
            Skill::Writing => self.writing = self.writing.max(score),
            Skill::Speaking => self.speaking = self.speaking.max(score),
            Skill::Exam => {
                self.exams += 1;
                self.reading = self.reading.max(score);
                self.listening = self.listening.max(score);
                self.writing = self.writing.max(score);
                self.speaking = self.speaking.max(score);
            }
        }

        self.save();
        gained
    }
}
