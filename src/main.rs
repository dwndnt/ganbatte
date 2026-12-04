
mod data;
mod storage;
mod games;
mod components;
mod rng;

use leptos::prelude::*;
use storage::{AppState, load_state, persist};
use components::*;
use games::{CalmGame, MemoryGame};

#[component]
fn App() -> impl IntoView {
    let initial_state = load_state();

    let (state, set_state) = signal(initial_state);
    let (toast, set_toast) = signal(String::new());
    let (night, set_night) = signal(false);

    let (heart_message, set_heart_message) = signal(false);

    let hug = move |_| {
        set_state.update(|s| s.hugged = true);
        persist(&state.get_untracked());

        set_heart_message.set(true);
        set_toast.set("Peluk hangat terkirim untukmu. ♡".to_string());
    };

    let toggle_theme = move |_| {
        set_night.update(|n| *n = !*n);
    };

    let (grounding_open, set_grounding_open) = signal(false);

    view! {
        <div class:soft-night=move || night.get()>

            <div class="scroll-progress"></div>

            <nav class="navbar">
                <a href="#" class="brand">
                    "ruang"
                    <span>"untukmu"</span>
                    " ♡"
                </a>

                <div class="nav-actions">
                    <a href="#mood">"Untukmu"</a>

                    <button
                        class="theme-toggle"
                        aria-label="Ubah suasana halaman"
                        on:click=toggle_theme
                    >
                        {move || if night.get() { "☾" } else { "☼" }}
                    </button>
                </div>
            </nav>

            <main>
                <section class="hero-section">
                    <div class="hero-copy">
                        <span class="section-kicker">
                            "A LITTLE SPACE JUST FOR YOU"
                        </span>

                        <h1>
                            "Hai, kamu."
                            <br/>
                            <span>"Tarik napas dulu, ya."</span>
                        </h1>

                        <p>
                            "Di tengah dunia yang sering meminta begitu banyak,
                            semoga tempat kecil ini mengingatkanmu bahwa kamu
                            juga layak mendapatkan waktu dan kelembutan."
                        </p>

                        <a href="#mood" class="primary-btn hero-button">
                            "Mulai dari dirimu →"
                        </a>

                        <div class="hero-note">
                            "♡  Tidak harus sempurna untuk menjadi berharga."
                        </div>
                    </div>

                    <div class="hero-art">
                        <div class="hero-circle">
                            <div class="hero-flower">"✿"</div>
                            <span>"you are enough"</span>
                        </div>

                        <div class="floating-heart">"♡"</div>
                        <div class="floating-star">"✧"</div>
                        <div class="floating-flower">"✿"</div>
                    </div>
                </section>

                <div class="container">

                    <ProgressCard state=state/>

                    <AffirmationSection/>

                    <MoodSection
                        state=state
                        set_state=set_state
                        notify=set_toast
                    />

                    <div class="ritual-grid">
                        <BreathingSection
                            state=state
                            set_state=set_state
                            notify=set_toast
                        />

                        <GratitudeSection
                            state=state
                            set_state=set_state
                            notify=set_toast
                        />

                        <GroundingSection
                            state=state
                            set_state=set_state
                            notify=set_toast
                        />
                    </div>

                    <section class="hug-section">
                        <span class="section-kicker">
                            "A WARM LITTLE HUG"
                        </span>

                        <h2>"Kamu sudah melakukan yang terbaik."</h2>

                        <p>
                            "Kalau belum ada yang mengatakannya hari ini,
                            biarkan tempat kecil ini mengingatkanmu."
                        </p>

                        <button
                            class="heart-button"
                            on:click=hug
                        >
                            "♡"
                        </button>

                        <div class="heart-caption">
                            "Tekan untuk mengirim pelukan hangat."
                        </div>

                        {move || {
                            if heart_message.get() {
                                view! {
                                    <p class="hug-message">
                                        "Terima kasih sudah bertahan sejauh ini.
                                        Aku bangga padamu. ♡"
                                    </p>
                                }.into_any()
                            } else {
                                ().into_any()
                            }
                        }}
                    </section>

                    <section class="games-section">
                        <div class="section-heading">
                            <span class="section-kicker">
                                "A MOMENT TO PLAY"
                            </span>

                            <h2>"Mari bermain sebentar"</h2>

                            <p>
                                "Tidak ada skor yang perlu dikejar.
                                Nikmati saja momen kecil ini."
                            </p>
                        </div>

                        <div class="ritual-grid">
                            <CalmGame/>
                            <MemoryGame/>
                        </div>
                    </section>

                    <ClosingSection/>

                </div>
            </main>

            <footer class="footer">
                <div class="footer-symbol">"✿"</div>

                <p>"Dibuat dengan kelembutan, untukmu."</p>

                <span>"Pelan-pelan, ya. Kamu sudah cukup. ♡"</span>
            </footer>

            <div
                class:show=move || !toast.get().is_empty()
                class="toast"
                on:click=move |_| set_toast.set(String::new())
            >
                {move || toast.get()}
            </div>

        </div>
    }
}

fn main() {
    mount_to_body(|| view! { <App/> });
}
