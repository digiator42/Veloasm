//! Browser-native audio: text-to-speech for the listening exam and model answers.
//! No audio files, no CDN, no backend — the browser voice does the work.

pub fn speak(text: &str, rate: f32) -> bool {
    let window = match web_sys::window() {
        Some(w) => w,
        None => return false,
    };
    let synth = match window.speech_synthesis() {
        Ok(s) => s,
        Err(_) => return false,
    };
    let utterance = match web_sys::SpeechSynthesisUtterance::new_with_text(text) {
        Ok(u) => u,
        Err(_) => return false,
    };
    utterance.set_lang("de-DE");
    utterance.set_rate(rate);
    utterance.set_pitch(1.0);
    synth.cancel();
    synth.speak(&utterance);
    true
}

pub fn stop() {
    if let Some(window) = web_sys::window() {
        if let Ok(synth) = window.speech_synthesis() {
            synth.cancel();
        }
    }
}

pub fn supported() -> bool {
    web_sys::window()
        .and_then(|w| w.speech_synthesis().ok())
        .is_some()
}
