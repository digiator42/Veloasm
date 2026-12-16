use veloasm::prelude::*;
use wasm_bindgen::prelude::wasm_bindgen;

mod audio;
mod data;
mod exam;
mod progress;
mod ui;

use progress::{Progress, Skill};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Home,
    Reading,
    Listening,
    Writing,
    Speaking,
    Exam,
    Results,
    Progress,
}

#[derive(Clone, Default)]
pub struct ResultSummary {
    pub title: String,
    pub score: u32,
    pub xp: u32,
    pub skill: Skill,
    pub breakdown: Vec<(String, u32)>,
}

#[derive(Clone)]
pub struct Ctx {
    pub screen: RwSignal<Screen>,
    pub progress: RwSignal<Progress>,
    pub tick: RwSignal<u32>,
    pub last: RwSignal<ResultSummary>,
}

impl Ctx {
    pub fn go(&self, screen: Screen) {
        audio::stop();
        self.screen.set(screen);
    }

    pub fn finish(
        &self,
        title: &str,
        skill: Skill,
        score: u32,
        breakdown: Vec<(String, u32)>,
    ) {
        audio::stop();
        let mut p = self.progress.get();
        let xp = p.record(skill, score);
        self.progress.set(p);
        self.last.set(ResultSummary {
            title: title.to_string(),
            score,
            xp,
            skill,
            breakdown,
        });
        self.screen.set(Screen::Results);
    }
}

fn nav_button(ctx: &Ctx, target: Screen, label: &'static str) -> DomNode {
    let active = ctx.clone();
    let click = ctx.clone();
    view! {
        <button class="nav-pill" class:active={ move || active.screen.get() == target } on:click={ move |_| click.go(target) }>{ label }</button>
    }
}

fn nav(ctx: Ctx) -> DomNode {
    let mut items = Vec::new();
    for (target, label) in [
        (Screen::Home, "Start"),
        (Screen::Reading, "Lesen"),
        (Screen::Listening, "Hören"),
        (Screen::Writing, "Schreiben"),
        (Screen::Speaking, "Sprechen"),
        (Screen::Exam, "Prüfung"),
        (Screen::Progress, "Fortschritt"),
    ] {
        items.push(nav_button(&ctx, target, label));
    }

    let status = ctx.clone();
    let brand = ctx.clone();
    let xp_label = memo!(move || {
        let p = status.progress.get();
        format!("{} XP · {} Tage", p.xp, p.streak)
    });

    view! {
        <header class="topbar">
            <div class="topbar-inner">
                <div class="brand" on:click={ move |_| brand.go(Screen::Home) }>
                    <div class="brand-mark">"K"</div>
                    <div class="brand-name">"Klartext " <span>"B1"</span></div>
                </div>
                <nav class="nav">{ items }</nav>
                <div class="xp-chip">{ xp_label }</div>
            </div>
        </header>
    }
}

fn skill_tile(
    tag: &'static str,
    title: &'static str,
    desc: &'static str,
    meta: &'static str,
    glow: &'static str,
    mut open: impl FnMut() + 'static,
) -> DomNode {
    view! {
        <div class="skill-card" style:background={ format!("linear-gradient(160deg, var(--panel), {}), var(--bg-soft)", glow) } on:click={ move |_| open() }>
            <div class="card-icon">{ tag }</div>
            <div class="card-title">{ title }</div>
            <div class="card-desc">{ desc }</div>
            <div class="card-meta">{ meta }</div>
            <span class="card-arrow">"→"</span>
        </div>
    }
}

fn home(ctx: Ctx) -> DomNode {
    let p = ctx.progress.get();
    let start = ctx.clone();
    let read = ctx.clone();
    let listen = ctx.clone();
    let write = ctx.clone();
    let speak = ctx.clone();
    let exam = ctx.clone();
    let progress = ctx.clone();

    let avg = (p.reading + p.listening + p.writing + p.speaking) / 4;

    let tiles = vec![
        skill_tile("01 · LESEN", "Texte verstehen", "Zeitungen, E-Mails und Meinungstexte mit echten B1-Transferfragen.", "7 Texte · 6–7 Min.", "rgba(76,201,240,.10)", move || read.go(Screen::Reading)),
        skill_tile("02 · HÖREN", "Gespräche folgen", "Telefonate, Durchsagen und Podcasts — vorgelesen von deiner Browserstimme.", "7 Hörtexte · 3 Fragen", "rgba(167,139,250,.10)", move || listen.go(Screen::Listening)),
        skill_tile("03 · SCHREIBEN", "Klar formulieren", "Formelle Mails, Meinungstexte und persönliche Nachrichten mit Sofort-Check.", "6 Aufgaben · 70+ Wörter", "rgba(61,220,151,.10)", move || write.go(Screen::Writing)),
        skill_tile("04 · SPRECHEN", "Sicher reagieren", "Role-Plays mit Vorbereitungszeit, Sprechzeit und nützlichen Redemitteln.", "6 Szenarien · Timer", "rgba(255,200,87,.10)", move || speak.go(Screen::Speaking)),
    ];

    view! {
        <div>
            <section class="hero">
                <div class="eyebrow">"Goethe · telc · ZDH — Niveau B1"</div>
                <h1>"Deutsch, das "<em>"sitzt."</em></h1>
                <p>"Keine A1-Wortlisten. Echte B1-Prüfungsaufgaben mit Lesetexten, Hörverstehen, Schreibtrainings und Speaking-Rollen — komplett offline im Browser."</p>
                <div class="hero-actions">
                    <button class="btn btn-primary" on:click={ move |_| start.go(Screen::Exam) }>"Vollprobe starten"</button>
                    <button class="btn btn-ghost" on:click={ move |_| progress.go(Screen::Progress) }>"Fortschritt ansehen"</button>
                </div>
            </section>

            <div class="section-head">
                <div><h2>"Die vier Prüfungsteile"</h2><p>"Wähle ein Modul für gezieltes Training."</p></div>
            </div>
            <div class="grid">{ tiles }</div>

            <div class="section-head">
                <div><h2>"So trainierst du"</h2><p>"Ein System, das dich nicht einfach nur fragt, sondern Antworten begründet."</p></div>
            </div>
            <div class="method-grid">
                <div class="method-card"><div class="method-num">"SCHRITT 01"</div><h3>"Ziel wählen"</h3><p>"Trainiere ein Modul oder starte die komplette Probe mit allen vier Teilen."</p></div>
                <div class="method-card"><div class="method-num">"SCHRITT 02"</div><h3>"Unter Druck üben"</h3><p>"Jede Aufgabe läuft mit realistischer Zeit. Antworten werden erst nach der Wahl aufgedeckt."</p></div>
                <div class="method-card"><div class="method-num">"SCHRITT 03"</div><h3>"Feedback nutzen"</h3><p>"Du siehst nicht nur richtig oder falsch, sondern warum — mit Hinweisen zum Text."</p></div>
                <div class="method-card"><div class="method-num">"SCHRITT 04"</div><h3>"Dranbleiben"</h3><p>"XP, Serie und Bestwerte werden lokal gespeichert. Deine Daten verlassen nie das Gerät."</p></div>
            </div>

            <div class="section-head">
                <div><h2>"Dein Stand"</h2><p>"Beste Ergebnisse pro Fertigkeit."</p></div>
                <button class="btn btn-sm" on:click={ move |_| exam.go(Screen::Exam) }>"Prüfung simulieren"</button>
            </div>
            <div class="panel">
                <div class="stats-row">
                    <div class="stat"><div class="stat-label">"Durchschnitt"</div><div class="stat-value">{ avg }" %"</div></div>
                    <div class="stat"><div class="stat-label">"XP"</div><div class="stat-value">{ p.xp }</div></div>
                    <div class="stat"><div class="stat-label">"Serie"</div><div class="stat-value">{ p.streak }</div></div>
                    <div class="stat"><div class="stat-label">"Proben"</div><div class="stat-value">{ p.exams }</div></div>
                </div>
                { ui::bar("Lesen".to_string(), p.reading) }
                { ui::bar("Hören".to_string(), p.listening) }
                { ui::bar("Schreiben".to_string(), p.writing) }
                { ui::bar("Sprechen".to_string(), p.speaking) }
            </div>
        </div>
    }
}

fn results(ctx: Ctx) -> DomNode {
    let r = ctx.last.get();
    let again = ctx.clone();
    let home = ctx.clone();
    let verdict = if r.score >= 80 {
        "Sehr sicher — B1 sitzt."
    } else if r.score >= 65 {
        "Gut unterwegs. Ein paar Details noch festigen."
    } else if r.score >= 45 {
        "Solide Basis. Wiederhole die schwierigen Teile."
    } else {
        "Noch nicht B1 — aber ein klarer Startpunkt."
    };

    let bars: Vec<DomNode> = r
        .breakdown
        .iter()
        .map(|(label, score)| ui::bar(label.clone(), *score))
        .collect();

    view! {
        <div>
            <section class="hero" style:padding={ "34px 0 16px".to_string() }>
                <div class="eyebrow">"Auswertung"</div>
                <h1>{ r.title.clone() }</h1>
                <p>"Dein Ergebnis wird sofort lokal gespeichert — kein Login, kein Server."</p>
            </section>
            <div class="panel">
                <div class="panel-head">
                    <div>
                        <div class="panel-title">{ r.skill.label() }</div>
                        <div class="panel-sub">{ verdict }</div>
                    </div>
                    <div class="score-big">{ r.score }" %"</div>
                </div>
                <div class="stats-row">
                    <div class="stat"><div class="stat-label">"XP erhalten"</div><div class="stat-value">{ r.xp }</div></div>
                    <div class="stat"><div class="stat-label">"Bestwert"</div><div class="stat-value">{ ctx.progress.get().best(r.skill) }" %"</div></div>
                    <div class="stat"><div class="stat-label">"Serie"</div><div class="stat-value">{ ctx.progress.get().streak }</div></div>
                </div>
                { bars }
                <div class="actions">
                    <button class="btn" on:click={ move |_| again.go(Screen::Exam) }>"Noch eine Probe"</button>
                    <button class="btn btn-primary" on:click={ move |_| home.go(Screen::Home) }>"Zur Startseite"</button>
                </div>
            </div>
        </div>
    }
}

fn progress_view(ctx: Ctx) -> DomNode {
    let p = ctx.progress.get();
    let home = ctx.clone();
    let total = p.reading + p.listening + p.writing + p.speaking;
    let level = if total >= 300 { "B1 bereit" } else if total >= 180 { "B1 nah dran" } else { "Auf dem Weg zu B1" };

    view! {
        <div>
            <section class="hero" style:padding={ "40px 0 12px".to_string() }>
                <div class="eyebrow">"Lernstand"</div>
                <h1>{ level }</h1>
                <p>"Alles wird ausschließlich in diesem Browser gespeichert. Lösche die Seite, und die Daten sind weg — genau wie versprochen."</p>
            </section>
            <div class="panel">
                <div class="stats-row">
                    <div class="stat"><div class="stat-label">"Gesamtpunkte"</div><div class="stat-value">{ total }</div></div>
                    <div class="stat"><div class="stat-label">"XP"</div><div class="stat-value">{ p.xp }</div></div>
                    <div class="stat"><div class="stat-label">"Serie in Tagen"</div><div class="stat-value">{ p.streak }</div></div>
                    <div class="stat"><div class="stat-label">"Vollproben"</div><div class="stat-value">{ p.exams }</div></div>
                </div>
                { ui::bar("Lesen".to_string(), p.reading) }
                { ui::bar("Hören".to_string(), p.listening) }
                { ui::bar("Schreiben".to_string(), p.writing) }
                { ui::bar("Sprechen".to_string(), p.speaking) }
                <div class="actions"><button class="btn btn-primary" on:click={ move |_| home.go(Screen::Home) }>"Zurück zur Startseite"</button></div>
            </div>
        </div>
    }
}

fn screen(ctx: Ctx, which: Screen) -> DomNode {
    match which {
        Screen::Home => home(ctx),
        Screen::Reading => exam::reading(ctx),
        Screen::Listening => exam::listening(ctx),
        Screen::Writing => exam::writing(ctx),
        Screen::Speaking => exam::speaking(ctx),
        Screen::Exam => exam::mock(ctx),
        Screen::Results => results(ctx),
        Screen::Progress => progress_view(ctx),
    }
}

#[wasm_bindgen(start)]
pub fn main() {
    let tick = signal(0u32);
    let ticker = tick;
    let handle = interval(1000, move || ticker.update(|t| *t = t.wrapping_add(1)));
    std::mem::forget(handle);

    let ctx = Ctx {
        screen: signal(Screen::Home),
        progress: signal(Progress::load()),
        tick,
        last: signal(ResultSummary::default()),
    };

    let view_ctx = ctx.clone();
    let shell = view! {
        <div class="shell">
            { nav(ctx.clone()) }
            <main>{ move || screen(view_ctx.clone(), view_ctx.screen.get()) }</main>
            <div class="footer-note">"Klartext B1 — offline, lokal und ohne Server. Für die Prüfung gemacht."</div>
        </div>
    };
    mount(shell);
}
