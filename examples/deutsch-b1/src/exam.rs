//! The four exam modules and the full mock examination.
//! All state is local signals; completed results are written to localStorage via `Ctx::finish`.

// `view!` needs `Expr::Closure` (not a bare fn path) to emit `render_expression`.
#![allow(clippy::redundant_closure)]

use crate::audio;
use crate::data::{
    ListeningTask, Question, ReadingTask, SpeakingTask, WritingTask, LISTENING_TASKS,
    READING_TASKS, SPEAKING_TASKS, WRITING_TASKS,
};
use crate::progress::Skill;
use crate::{ui, Ctx};
use veloasm::prelude::*;

fn clock_parts(millis: f64) -> String {
    let secs = (millis.max(0.0) / 1000.0).ceil() as u32;
    format!("{:02}:{:02}", secs / 60, secs % 60)
}

#[derive(Clone, Copy)]
struct Quiz {
    idx: RwSignal<usize>,
    picked: RwSignal<Option<usize>>,
    results: RwSignal<Vec<bool>>,
}

impl Quiz {
    fn new() -> Self {
        Quiz {
            idx: signal(0usize),
            picked: signal(None),
            results: signal(Vec::new()),
        }
    }

    fn choose(&self, chosen: usize, answer: usize) {
        if self.picked.get().is_some() {
            return;
        }
        self.picked.set(Some(chosen));
        self.results.update(|v| v.push(chosen == answer));
    }

    fn next(&self) {
        self.picked.set(None);
        self.idx.update(|i| *i += 1);
    }

    fn score(&self, total: usize) -> u32 {
        let correct = self.results.get().iter().filter(|b| **b).count();
        ((correct as f32 / total.max(1) as f32) * 100.0).round() as u32
    }
}

fn question_card(q: &'static Question, quiz: Quiz, ordinal: usize, total: usize) -> DomNode {
    let letters = ["A", "B", "C", "D"];
    let mut options = Vec::new();

    for (i, choice) in q.choices.iter().enumerate() {
        let qz = quiz;
        let is_answer = i == q.answer;
        let letter = letters.get(i).copied().unwrap_or("?");
        options.push(view! {
            <button
                class="option"
                class:selected={ move || qz.picked.get() == Some(i) && !is_answer }
                class:correct={ move || qz.picked.get().is_some() && is_answer }
                class:wrong={ move || qz.picked.get() == Some(i) && !is_answer }
                on:click={ move |_| qz.choose(i, q.answer) }
            >
                <span class="option-key">{ letter }</span>
                <span>{ *choice }</span>
            </button>
        });
    }

    let hint = q.hint;
    let answer = q.answer;
    let feedback = move || match quiz.picked.get() {
        None => DomNode::text(""),
        Some(p) if p == answer => view! {
            <div class="feedback good">"Richtig. " { hint }</div>
        },
        Some(_) => view! {
            <div class="feedback bad">"Noch nicht. " { hint }</div>
        },
    };

    view! {
        <div class="question">
            <div class="question-num">{ format!("Frage {} von {}", ordinal, total) }</div>
            <div class="question-prompt">{ q.prompt }</div>
            <div class="options">{ options }</div>
            { move || feedback() }
        </div>
    }
}

fn quiz_view(
    items: &'static [Question],
    body: DomNode,
    on_finish: impl Fn(u32) + 'static,
) -> DomNode {
    let quiz = Quiz::new();
    let total = items.len();

    let q_render = quiz;
    let current = move || {
        let i = q_render.idx.get().min(total.saturating_sub(1));
        question_card(&items[i], q_render, i + 1, total)
    };

    let q_label = quiz;
    let label = move || {
        if q_label.idx.get() + 1 < total {
            "Nächste Frage".to_string()
        } else {
            "Auswerten".to_string()
        }
    };

    let q_button = quiz;
    let q_progress = quiz;

    view! {
        <div>
            <div class="progress-track">
                <div class="progress-fill" style:width={ move || format!("{}%", ((q_progress.idx.get() + 1) * 100 / total.max(1)).min(100)) }></div>
            </div>
            { body }
            { move || current() }
            <div class="actions">
                <span class="panel-sub">"Wähle eine Antwort, bevor du weitergehst."</span>
                <button class="btn btn-primary" disabled={ quiz.picked.get().is_none() } on:click={ move |_| {
                    if q_button.idx.get() + 1 < total {
                        q_button.next();
                    } else {
                        on_finish(q_button.score(total));
                    }
                }}>{ move || label() }</button>
            </div>
        </div>
    }
}

fn task_chips<T>(
    tasks: &'static [T],
    selected: RwSignal<usize>,
    title: impl Fn(&T) -> String,
) -> DomNode
where
    T: 'static,
{
    let mut chips = Vec::new();
    for (i, task) in tasks.iter().enumerate() {
        let sel = selected;
        let label = title(task);
        chips.push(view! {
            <button class="chip" class:active={ move || sel.get() == i } on:click={ move |_| selected.set(i) }>{ label }</button>
        });
    }
    view! { <div class="toolbar">{ chips }</div> }
}

pub fn reading(ctx: Ctx) -> DomNode {
    let task_index = signal(0usize);
    let ctx_render = ctx.clone();
    let content = move || {
        let i = task_index.get().min(READING_TASKS.len() - 1);
        let task: &'static ReadingTask = &READING_TASKS[i];
        let started = signal(js_sys::Date::now());
        let remaining = memo!(move || {
            ctx_render.tick.get();
            clock_parts(task.minutes as f64 * 60_000.0 - (js_sys::Date::now() - started.get()))
        });
        let body = view! {
            <>
            <div class="panel-head">
                <div><div class="panel-title">{ task.title }</div><div class="panel-sub">{ task.tag }" · " { task.minutes }" Minuten Lesezeit"</div></div>
                <div class="timer">{ remaining }</div>
            </div>
            <div class="reading-text">{ task.text }</div>
            </>
        };
        let ctx_done = ctx_render.clone();
        quiz_view(task.questions, body, move |score| {
            ctx_done.finish(task.title, Skill::Reading, score, vec![(task.title.to_string(), score)]);
        })
    };

    view! {
        <div>
            { ui::section_head("Lesetraining", "Authentische B1-Texte mit Transfer- und Meinungsfragen.") }
            { task_chips(READING_TASKS, task_index, |t: &ReadingTask| t.title.to_string()) }
            <div class="panel">{ move || content() }</div>
        </div>
    }
}

fn wave_bars() -> DomNode {
    let mut bars = Vec::new();
    for k in 0..22 {
        let height = format!("{}px", 8 + (k * 7) % 26);
        bars.push(view! { <i style:height={ height }></i> });
    }
    view! { <div class="wave">{ bars }</div> }
}

pub fn listening(ctx: Ctx) -> DomNode {
    let task_index = signal(0usize);
    let ctx_render = ctx.clone();
    let content = move || {
        let i = task_index.get().min(LISTENING_TASKS.len() - 1);
        let task: &'static ListeningTask = &LISTENING_TASKS[i];
        let started = signal(js_sys::Date::now());
        let remaining = memo!(move || {
            ctx_render.tick.get();
            clock_parts(180_000.0 - (js_sys::Date::now() - started.get()))
        });
        let revealed = signal(false);
        let show_transcript = revealed;

        let body = view! {
            <>
            <div class="panel-head">
                <div><div class="panel-title">{ task.title }</div><div class="panel-sub">{ task.tag }" · " { task.context }</div></div>
                <div class="timer">{ remaining }</div>
            </div>
            <div class="audio-box">
                <div class="audio-title">{ task.title }</div>
                <div class="audio-sub">{ if audio::supported() { "Texte werden von der Sprachausgabe deines Browsers vorgelesen." } else { "Keine Sprachausgabe verfügbar — lies den Text und blende das Transkript ein." } }</div>
                { wave_bars() }
                <div class="toolbar">
                    <button class="btn btn-primary btn-sm" on:click={ move |_| { audio::speak(task.script, 0.92); } }>"Audio abspielen"</button>
                    <button class="btn btn-sm" on:click={ move |_| audio::stop() }>"Stopp"</button>
                    <button class="btn btn-sm" on:click={ move |_| show_transcript.set(!show_transcript.get()) }>"Transkript"</button>
                </div>
                <Show when={ move || revealed.get() } fallback={ DomNode::text("") }>
                    <div class="transcript">{ task.script }</div>
                </Show>
            </div>
            </>
        };

        let ctx_done = ctx_render.clone();
        quiz_view(task.questions, body, move |score| {
            ctx_done.finish(task.title, Skill::Listening, score, vec![(task.title.to_string(), score)]);
        })
    };

    view! {
        <div>
            { ui::section_head("Hörverstehen", "Telefonate, Durchsagen und Podcasts — mit echter Browser-Sprachausgabe.") }
            { task_chips(LISTENING_TASKS, task_index, |t: &ListeningTask| t.title.to_string()) }
            <div class="panel">{ move || content() }</div>
        </div>
    }
}

fn evaluate_writing(text: &str, task: &'static WritingTask) -> (u32, Vec<(String, u32)>) {
    let lower = text.to_lowercase();
    let words = text.split_whitespace().count();
    let word_score = ((words.min(task.min_words * 2) as f32 / task.min_words as f32) * 40.0)
        .min(40.0)
        .round() as u32;

    let kw_hits = task
        .keywords
        .iter()
        .filter(|k| lower.contains(&k.to_lowercase()))
        .count();
    let kw_score = (kw_hits * 25 / task.keywords.len().max(1)) as u32;

    let con_hits = task
        .connectors
        .iter()
        .filter(|c| lower.contains(&c.to_lowercase()))
        .count();
    let con_score = (con_hits * 15 / task.connectors.len().max(1)) as u32;

    let formal = lower.contains("sehr geehrte") || lower.contains("mit freundlichen grüßen");
    let informal = lower.contains("hallo") || lower.contains("liebe grüße") || lower.contains("liebe gruesse");
    let register_score = if formal || informal { 10 } else { 0 };

    let paragraphs = text
        .split("\n\n")
        .filter(|p| !p.trim().is_empty())
        .count();
    let layout_score = if paragraphs >= 3 { 10 } else if paragraphs == 2 { 6 } else if paragraphs == 1 { 3 } else { 0 };

    let total = word_score + kw_score + con_score + register_score + layout_score;
    let parts = vec![
        ("Textlänge".to_string(), word_score),
        ("Inhalt".to_string(), kw_score),
        ("Konjunktionen".to_string(), con_score),
        ("Register".to_string(), register_score),
        ("Gliederung".to_string(), layout_score),
    ];
    (total, parts)
}

pub fn writing(ctx: Ctx) -> DomNode {
    let task_index = signal(0usize);
    let ctx_render = ctx.clone();
    let content = move || {
        let i = task_index.get().min(WRITING_TASKS.len() - 1);
        let task: &'static WritingTask = &WRITING_TASKS[i];
        let draft = signal(String::new());
        let sample = signal(false);
        let word_count = memo!(move || draft.get().split_whitespace().count() as u32);

        let mut hints = Vec::new();
        for (n, req) in task.checklist.iter().enumerate() {
            hints.push(view! {
                <div class="hint"><span class="hint-dot">{ format!("{}", n + 1) }</span><span>{ *req }</span></div>
            });
        }

        let mut keywords = Vec::new();
        for kw in task.keywords {
            let d = draft;
            let needle = kw.to_lowercase();
            let found = memo!(move || d.get().to_lowercase().contains(needle.as_str()));
            keywords.push(view! {
                <span class="kw" class:found={ found }>{ *kw }</span>
            });
        }

        let ctx_done = ctx_render.clone();
        let finish_draft = draft;
        let show_sample = sample;

        view! {
            <>
            <div class="panel-head">
                <div><div class="panel-title">{ task.title }</div><div class="panel-sub">{ task.tag }" · mindestens " { task.min_words } " Wörter"</div></div>
                <div class="timer">{ word_count }" Wörter"</div>
            </div>
            <div class="reading-text" style:white-space={ "normal".to_string() }>
                <strong>"Situation: "</strong>{ task.situation }
                <br></br><br></br>
                <strong>"Aufgabe: "</strong>{ task.prompt }
            </div>
            <textarea class="editor" placeholder="Schreibe hier deinen Text …" bind:value={ draft }></textarea>
            <div class="kw-row">{ keywords }</div>
            <div class="hint-list">{ hints }</div>
            <div class="actions">
                <button class="btn" on:click={ move |_| show_sample.set(!show_sample.get()) }>"Musterantwort"</button>
                <button class="btn btn-primary" on:click={ move |_| {
                    let (score, parts) = evaluate_writing(&finish_draft.get(), task);
                    ctx_done.finish(task.title, Skill::Writing, score, parts);
                } }>"Text bewerten"</button>
            </div>
            <Show when={ move || sample.get() } fallback={ DomNode::text("") }>
                <div class="panel"><div class="panel-sub">"Musterlösung — nicht abschreiben, sondern vergleichen."</div><div class="sample">{ task.sample }</div></div>
            </Show>
            </>
        }
    };

    view! {
        <div>
            { ui::section_head("Schreibtraining", "Formell, informell und Meinung — mit sofortiger Kriterienprüfung.") }
            { task_chips(WRITING_TASKS, task_index, |t: &WritingTask| t.title.to_string()) }
            <div class="panel">{ move || content() }</div>
        </div>
    }
}

pub fn speaking(ctx: Ctx) -> DomNode {
    let task_index = signal(0usize);
    let ctx_render = ctx.clone();
    let content = move || {
        let i = task_index.get().min(SPEAKING_TASKS.len() - 1);
        let task: &'static SpeakingTask = &SPEAKING_TASKS[i];
        let phase = signal(0u8);
        let started = signal(0f64);

        let clock = memo!(move || {
            let _ = ctx_render.tick.get();
            let current_phase = phase.get();
            if current_phase == 0 {
                "Bereit".to_string()
            } else {
                let duration = if current_phase == 1 { task.prep_secs } else { task.speak_secs };
                clock_parts(duration as f64 * 1000.0 - (js_sys::Date::now() - started.get()))
            }
        });

        let mut partner = Vec::new();
        for line in task.partner {
            partner.push(view! {
                <div class="role-line"><span class="role-tag">"Partner"</span><span>{ *line }</span></div>
            });
        }
        let mut yours = Vec::new();
        for line in task.yours {
            yours.push(view! {
                <div class="role-line"><span class="role-tag you">"Du"</span><span>{ *line }</span></div>
            });
        }
        let mut phrases = Vec::new();
        for phrase in task.phrases {
            let p = audio::speak;
            phrases.push(view! {
                <button class="chip" on:click={ move |_| { p(phrase, 0.95); } }>{ *phrase }</button>
            });
        }

        let mut ratings = Vec::new();
        for n in 1..=5u32 {
            let ctx_done = ctx_render.clone();
            ratings.push(view! {
                <button class="btn btn-sm" on:click={ move |_| {
                    let score = n * 20;
                    ctx_done.finish(task.title, Skill::Speaking, score, vec![
                        ("Selbsteinschätzung".to_string(), score),
                        ("Vorbereitung".to_string(), 100),
                    ]);
                } }>{ format!("{}", n) }</button>
            });
        }

        let start_prep = phase;
        let start_talk = phase;

        view! {
            <>
            <div class="panel-head">
                <div><div class="panel-title">{ task.title }</div><div class="panel-sub">{ task.tag }" · Rollenübernahme und Begründung"</div></div>
                <div class="timer">{ task.prep_secs }" s Vorbereitung"</div>
            </div>
            <div class="reading-text" style:white-space={ "normal".to_string() }><strong>"Situation: "</strong>{ task.situation }</div>
            <div class="big-timer">{ clock }</div>
            <div class="toolbar">
                <button class="btn btn-primary btn-sm" on:click={ move |_| { started.set(js_sys::Date::now()); start_prep.set(1); } }>"Vorbereitung starten"</button>
                <button class="btn btn-sm" on:click={ move |_| { started.set(js_sys::Date::now()); start_talk.set(2); } }>"Sprechen starten"</button>
                <button class="btn btn-sm" on:click={ move |_| audio::stop() }>"Stopp"</button>
            </div>
            <div class="method-grid" style:margin-top={ "18px".to_string() }>
                <div class="method-card"><div class="method-num">"GESPRÄCH"</div><div class="role-card">{ partner }</div></div>
                <div class="method-card"><div class="method-num">"DEINE ANTWORTEN"</div><div class="role-card">{ yours }</div></div>
            </div>
            <div class="section-head"><div><h2>"Redemittel"</h2><p>"Klicke auf eine Phrase, um sie dir vorzuhören."</p></div></div>
            <div class="kw-row">{ phrases }</div>
            <Show when={ move || phase.get() >= 2 } fallback={ DomNode::text("") }>
                <div class="panel">
                    <div class="panel-sub">"Wie sicher war deine Antwort? 1 = noch unsicher, 5 = sehr sicher."</div>
                    <div class="toolbar" style:margin-top={ "12px".to_string() }>{ ratings }</div>
                </div>
            </Show>
            </>
        }
    };

    view! {
        <div>
            { ui::section_head("Speaking-Role-Plays", "Vorbereiten, sprechen, einschätzen — mit echten B1-Szenarien.") }
            { task_chips(SPEAKING_TASKS, task_index, |t: &SpeakingTask| t.title.to_string()) }
            <div class="panel">{ move || content() }</div>
        </div>
    }
}

pub fn mock(ctx: Ctx) -> DomNode {
    let step = signal(0usize);
    let scores = signal(vec![0u32; 4]);
    let started = signal(js_sys::Date::now());
    let ctx_tick = ctx.clone();

    let elapsed = memo!(move || {
        ctx_tick.tick.get();
        clock_parts(js_sys::Date::now() - started.get())
    });

    let names = ["Lesen", "Hören", "Schreiben", "Sprechen", "Ergebnis"];
    let mut step_chips = Vec::new();
    for (i, name) in names.iter().copied().enumerate() {
        let s = step;
        step_chips.push(view! {
            <button class="chip" class:active={ move || s.get() == i } on:click={ move |_| step.set(i) }>{ name }</button>
        });
    }

    let ctx_stage = ctx.clone();
    let stage = move || match step.get().min(4) {
        0 => {
            let task: &'static ReadingTask = &READING_TASKS[0];
            let s = scores;
            let n = step;
            quiz_view(task.questions, view! {
                <div class="reading-text">{ task.text }</div>
            }, move |score| {
                s.update(|v| v[0] = score);
                n.set(1);
            })
        }
        1 => {
            let task: &'static ListeningTask = &LISTENING_TASKS[0];
            let s = scores;
            let n = step;
            let body = view! {
                <div class="audio-box">
                    <div class="audio-title">{ task.title }</div>
                    <div class="audio-sub">{ task.context }</div>
                    { wave_bars() }
                    <div class="toolbar"><button class="btn btn-primary btn-sm" on:click={ move |_| { audio::speak(task.script, 0.92); } }>"Audio abspielen"</button></div>
                </div>
            };
            quiz_view(task.questions, body, move |score| {
                s.update(|v| v[1] = score);
                n.set(2);
            })
        }
        2 => {
            let task: &'static WritingTask = &WRITING_TASKS[0];
            let draft = signal(String::new());
            let s = scores;
            let n = step;
            let finish_draft = draft;
            view! {
                <>
                <div class="panel-title">{ task.title }</div>
                <div class="panel-sub">{ task.situation }" " { task.prompt }</div>
                <textarea class="editor" placeholder="Dein Text …" bind:value={ draft }></textarea>
                <div class="actions">
                    <span class="panel-sub">"Mindestens " { task.min_words } " Wörter."</span>
                    <button class="btn btn-primary" on:click={ move |_| {
                        let (score, _) = evaluate_writing(&finish_draft.get(), task);
                        s.update(|v| v[2] = score);
                        n.set(3);
                    } }>"Weiter"</button>
                </div>
                </>
            }
        }
        3 => {
            let task: &'static SpeakingTask = &SPEAKING_TASKS[0];
            let s = scores;
            let n = step;
            let mut ratings = Vec::new();
            for value in 1..=5u32 {
                let sc = s;
                let nx = n;
                ratings.push(view! {
                    <button class="btn btn-sm" on:click={ move |_| {
                        sc.update(|v| v[3] = value * 20);
                        nx.set(4);
                    } }>{ format!("{}", value) }</button>
                });
            }
            let mut yours = Vec::new();
            for line in task.yours {
                yours.push(view! {
                    <div class="role-line"><span class="role-tag you">"Du"</span><span>{ *line }</span></div>
                });
            }
            view! {
                <>
                <div class="panel-title">{ task.title }</div>
                <div class="panel-sub">{ task.situation }</div>
                <div class="role-card">{ yours }</div>
                <div class="panel-sub" style:margin-top={ "18px".to_string() }>"Sprich jetzt 60 Sekunden. Danach bewerte dich selbst."</div>
                <div class="toolbar">{ ratings }</div>
                </>
            }
        }
        _ => {
            let values = scores.get();
            let avg = (values[0] + values[1] + values[2] + values[3]) / 4;
            let parts = vec![
                ("Lesen".to_string(), values[0]),
                ("Hören".to_string(), values[1]),
                ("Schreiben".to_string(), values[2]),
                ("Sprechen".to_string(), values[3]),
            ];
            let ctx_finish = ctx_stage.clone();
            let v0 = values[0];
            let v1 = values[1];
            let v2 = values[2];
            let v3 = values[3];
            let parts_click = parts.clone();
            view! {
                <>
                <div class="stats-row">
                    { ui::bar("Lesen".to_string(), v0) }
                    { ui::bar("Hören".to_string(), v1) }
                    { ui::bar("Schreiben".to_string(), v2) }
                    { ui::bar("Sprechen".to_string(), v3) }
                </div>
                <div class="big-timer">{ avg }" %"</div>
                <div class="actions"><button class="btn btn-primary" on:click={ move |_| {
                    ctx_finish.finish("Vollprobe B1", Skill::Exam, avg, parts_click.clone());
                } }>"Ergebnis speichern"</button></div>
                </>
            }
        }
    };

    view! {
        <div>
            { ui::section_head("Vollprobe B1", "Vier Prüfungsteile, ein Zeitlimit, ein Ergebnis.") }
            <div class="toolbar">{ step_chips }<div class="timer">{ elapsed }</div></div>
            <div class="panel">{ move || stage() }</div>
        </div>
    }
}
