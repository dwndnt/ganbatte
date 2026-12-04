
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use crate::data::*;
use crate::storage::{AppState, persist};

#[component]
pub fn ProgressCard(state: ReadSignal<AppState>) -> impl IntoView {
    view! {
        <div class="progress-card">
            <div class="progress-info">
                <span>"Perjalanan kecil hari ini"</span>
                <strong>
                    {move || format!("{}/3", state.get().progress())}
                </strong>
            </div>

            <div class="progress-track">
                <div
                    class="progress-fill"
                    style:width=move || format!(
                        "{}%",
                        state.get().progress() * 100 / 3
                    )
                ></div>
            </div>

            <small>"Setiap langkah kecil tetap berarti."</small>
        </div>
    }
}

#[component]
pub fn MoodSection(
    state: ReadSignal<AppState>,
    set_state: WriteSignal<AppState>,
) -> impl IntoView {
    let (response, set_response) = signal(String::new());

    let moods = [
        ("lelah", "☁", "Lelah"),
        ("cemas", "🌿", "Cemas"),
        ("sedih", "🌧", "Sedih"),
        ("kewalahan", "🫧", "Kewalahan"),
        ("biasa", "🌼", "Biasa saja"),
        ("lumayan", "🌤", "Lumayan"),
        ("bangga", "🌷", "Bangga"),
        ("bahagia", "☀", "Bahagia"),
    ];

    view! {
        <section class="section mood-section" id="mood">
            <div class="section-heading">
                <span class="section-kicker">"CHECK IN WITH YOURSELF"</span>
                <h2>"Bagaimana perasaanmu hari ini?"</h2>
                <p>
                    "Tidak ada jawaban yang salah. Dengarkan dirimu sendiri."
                </p>
            </div>

            <div class="mood-grid">
                {moods.into_iter().map(|(key, icon, label)| {
                    let key = key.to_string();
                    let class_key = key.clone();
                    let aria_key = key.clone();

                    view! {
                        <button
                            class="mood-option"
                            class:selected=move || state.get().mood == class_key
                            aria-pressed=move || (
                                state.get().mood == aria_key
                            ).to_string()
                            on:click=move |_| {
                                set_state.update(|s| {
                                    s.mood = key.clone();
                                });

                                set_response.set(
                                    choose_mood_message(&key, "")
                                );

                                persist(&state.get_untracked());
                            }
                        >
                            <span class="mood-icon">{icon}</span>
                            <span>{label}</span>
                        </button>
                    }
                }).collect_view()}
            </div>

            <div class="mood-response">
                {move || {
                    let text = response.get();

                    if text.is_empty() {
                        "Apa pun yang kamu rasakan, kamu tetap berharga.".to_string()
                    } else {
                        text
                    }
                }}
            </div>
        </section>
    }
}

#[component]
pub fn AffirmationSection() -> impl IntoView {
    let (current, set_current) = signal(
        choose_random(AFFIRMATIONS)
    );

    view! {
        <section class="affirmation-section" id="affirmation">
            <span class="section-kicker">"A GENTLE REMINDER"</span>

            <div class="affirmation-icon">"✿"</div>

            <h2>"Sebuah pengingat untukmu"</h2>

            <p class="affirmation-title">
                {move || current.get()}
            </p>

            <button
                class="secondary-btn"
                on:click=move |_| {
                    set_current.set(
                        choose_different(
                            AFFIRMATIONS,
                            &current.get()
                        )
                    );
                }
            >
                "Pengingat lainnya ↗"
            </button>
        </section>
    }
}

#[component]
pub fn BreathingSection(
    state: ReadSignal<AppState>,
    set_state: WriteSignal<AppState>,
    notify: WriteSignal<String>,
) -> impl IntoView {
    let (active, set_active) = signal(false);
    let (phase, set_phase) = signal("siap?");
    let (seconds, set_seconds) = signal(60u32);

    let start = move |_| {
        if active.get() {
            set_active.set(false);
            set_phase.set("siap?");
            return;
        }

        set_active.set(true);
        set_seconds.set(60);
        set_phase.set("tarik napas");

        let window = web_sys::window().unwrap();

        let phase_signal = set_phase;
        let seconds_signal = set_seconds;
        let seconds_read_signal = seconds;
        let active_signal = set_active;
        let state_signal = set_state;
        let state_read_signal = state;
        let notify_signal = notify;

        let callback = wasm_bindgen::closure::Closure::<dyn FnMut()>::new(
            move || {
                let remaining = seconds_read_signal.get();

                if remaining <= 1 {
                    active_signal.set(false);
                    phase_signal.set("indah, ya");

                    state_signal.update(|s| s.hugged = true);
                    persist(&state_read_signal.get_untracked());

                    notify_signal.set(
                        "Kamu memberi dirimu satu menit yang berharga. ♡".to_string()
                    );
                } else {
                    seconds_signal.set(remaining - 1);

                    let elapsed = 60 - remaining;

                    phase_signal.set(match (elapsed / 4) % 3 {
                        0 => "tarik napas",
                        1 => "tahan sebentar",
                        _ => "hembuskan",
                    });
                }
            }
        );

        let _ = window.set_interval_with_callback_and_timeout_and_arguments_0(
            callback.as_ref().unchecked_ref(),
            1000,
        );

        // Callback disimpan selama sesi latihan berlangsung.
        callback.forget();
    };

    view! {
        <section class="ritual-card breathing-card">
            <span class="section-kicker">"BREATHE WITH ME"</span>

            <h3>"Mari bernapas sejenak"</h3>

            <p>
                "Berikan dirimu satu menit untuk berhenti dan bernapas."
            </p>

            <div class="breathing-orb" class:breathing=move || active.get()>
                <span>{move || phase.get()}</span>
                <small>
                    {move || format!("{} detik", seconds.get())}
                </small>
            </div>

            <button class="primary-btn" on:click=start>
                {move || if active.get() {
                    "Akhiri latihan".to_string()
                } else {
                    "Mulai bernapas →".to_string()
                }}
            </button>
        </section>
    }
}

#[component]
pub fn GratitudeSection(
    state: ReadSignal<AppState>,
    set_state: WriteSignal<AppState>,
    notify: WriteSignal<String>,
) -> impl IntoView {
    let (input, set_input) = signal(String::new());

    view! {
        <section class="ritual-card gratitude-card" id="gratitude">
            <span class="section-kicker">"LITTLE THINGS MATTER"</span>

            <h3>"Satu hal yang ingin kamu syukuri"</h3>

            <p>
                "Tidak perlu sesuatu yang besar. Hal sederhana juga berarti."
            </p>

            <textarea
                class="gratitude-input"
                placeholder="Hari ini aku bersyukur karena..."
                prop:value=move || input.get()
                on:input=move |event| {
                    set_input.set(event_target_value(&event));
                }
            ></textarea>

            <button
                class="primary-btn"
                on:click=move |_| {
                    let value = input.get().trim().to_string();

                    if value.is_empty() {
                        notify.set(
                            "Tuliskan satu hal kecil yang ingin kamu rayakan.".to_string()
                        );
                        return;
                    }

                    set_state.update(|s| s.gratitude = value.clone());
                    persist(&state.get_untracked());

                    set_input.set(String::new());

                    notify.set(
                        "Satu hal kecilmu sudah tersimpan dengan baik. ♡".to_string()
                    );
                }
            >
                "Simpan catatan ♡"
            </button>

            <div class="gratitude-status">
                {move || {
                    let value = state.get().gratitude;

                    if value.is_empty() {
                        "Belum ada catatan hari ini.".to_string()
                    } else {
                        format!("Tersimpan: {}", value)
                    }
                }}
            </div>
        </section>
    }
}

#[component]
pub fn GroundingSection(
    state: ReadSignal<AppState>,
    set_state: WriteSignal<AppState>,
    notify: WriteSignal<String>,
) -> impl IntoView {
    let (step, set_step) = signal(0usize);

    view! {
        <section class="ritual-card grounding-card">
            <span class="section-kicker">"COME BACK TO NOW"</span>

            <h3>"Kembali ke momen ini"</h3>

            <p>"Lima langkah kecil untuk mengenali sekelilingmu."</p>

            <div class="grounding-prompt">
                {move || {
                    if step.get() == 0 {
                        "Saat siap, kita mulai pelan-pelan.".to_string()
                    } else if step.get() <= GROUNDING_STEPS.len() {
                        GROUNDING_STEPS[step.get() - 1].to_string()
                    } else {
                        "Kamu sudah menyelesaikan lima langkah kecil. Terima kasih sudah hadir untuk dirimu sendiri.".to_string()
                    }
                }}
            </div>

            <div class="grounding-progress">
                {move || {
                    if step.get() == 0 || step.get() > 5 {
                        "5 langkah kecil · tanpa terburu-buru".to_string()
                    } else {
                        format!("Langkah {} dari 5", step.get())
                    }
                }}
            </div>

            <button
                class="primary-btn"
                on:click=move |_| {
                    if step.get() >= 5 {
                        set_step.set(0);
                    } else {
                        let next = step.get() + 1;
                        set_step.set(next);

                        if next == 5 {
                            set_state.update(|s| s.hugged = true);
                            persist(&state.get_untracked());

                            notify.set(
                                "Terima kasih sudah kembali ke momen ini. ♡".to_string()
                            );
                        }
                    }
                }
            >
                {move || {
                    if step.get() == 0 {
                        "Mulai grounding →".to_string()
                    } else if step.get() >= 5 {
                        "Mulai lagi ↻".to_string()
                    } else {
                        "Langkah berikutnya →".to_string()
                    }
                }}
            </button>
        </section>
    }
}

#[component]
pub fn ClosingSection() -> impl IntoView {
    let (message, set_message) = signal(
        choose_random(CLOSING_MESSAGES)
    );

    view! {
        <section class="closing-content">
            <span class="section-kicker">"A LETTER FOR YOU"</span>

            <div class="closing-heart">"♡"</div>

            <h2>"Sebelum kamu pergi..."</h2>

            <p class="closing-message">
                {move || message.get()}
            </p>

            <button
                class="secondary-btn"
                on:click=move |_| {
                    set_message.set(
                        choose_different(
                            CLOSING_MESSAGES,
                            &message.get()
                        )
                    );
                }
            >
                "Baca pesan lainnya"
            </button>
        </section>
    }
}
