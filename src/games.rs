
use leptos::prelude::*;
use crate::rng::SimpleRng;

#[component]
pub fn CalmGame() -> impl IntoView {
    let symbols = ["✦", "✧", "♡", "✿", "❋", "✦", "✧"];

    let encouragements = [
        "Satu cahaya tertangkap. Kamu boleh mengambil jeda kecil.",
        "Pelan-pelan saja. Perhatianmu kembali ke hal sederhana.",
        "Kamu sedang memberi ruang untuk satu momen yang lebih ringan.",
        "Tak perlu cepat. Kamu yang menentukan ritmenya.",
        "Satu cahaya lagi tumbuh dari perhatian kecilmu.",
        "Kamu melakukan ini dengan caramu sendiri. Itu cukup.",
        "Lihat, taman kecilmu tumbuh satu demi satu.",
    ];

    let (started, set_started) = signal(false);
    let (count, set_count) = signal(0usize);
    let (lights, set_lights) = signal(Vec::<String>::new());

    let start = move |_| {
        let mut deck: Vec<String> =
            symbols.iter().map(|s| s.to_string()).collect();

        let mut rng = SimpleRng::new();
        rng.shuffle(&mut deck);

        set_lights.set(deck);
        set_count.set(0);
        set_started.set(true);
    };

    view! {
        <section class="ritual-card game-card">
            <span class="section-kicker">"A LITTLE MOMENT OF JOY"</span>
            <h3>"Taman Cahaya Kecil"</h3>

            <p>
                "Sentuh tujuh cahaya kecil dan biarkan pikiranmu beristirahat."
            </p>

            {move || {
                if !started.get() {
                    view! {
                        <button class="primary-btn" on:click=start>
                            "Mulai permainan ✨"
                        </button>
                    }.into_any()
                } else {
                    view! {
                        <div class="game-sky">
                            {move || {
                                lights.get().into_iter().enumerate().map(
                                    |(index, symbol)| {
                                        let encouragement =
                                            encouragements[index].to_string();

                                        view! {
                                            <button
                                                class="game-light"
                                                on:click=move |_| {
                                                    set_count.update(|n| *n += 1);
                                                    set_lights.update(|items| {
                                                        if index < items.len() {
                                                            items.remove(index);
                                                        }
                                                    });
                                                }
                                            >
                                                {symbol}
                                            </button>
                                        }
                                    }
                                ).collect_view()
                            }}
                        </div>

                        <p class="game-counter">
                            {move || format!("Cahaya ditemukan: {}", count.get())}
                        </p>

                        <p class="game-message">
                            {move || {
                                if count.get() >= 7 {
                                    "Semua cahaya telah ditemukan. Kamu hebat!".to_string()
                                } else {
                                    encouragements[
                                        count.get().min(6)
                                    ].to_string()
                                }
                            }}
                        </p>

                        <button class="secondary-btn" on:click=start>
                            "Main lagi ↻"
                        </button>
                    }.into_any()
                }
            }}
        </section>
    }
}

#[component]
pub fn MemoryGame() -> impl IntoView {
    let symbols = ["✿", "☀", "♡", "✿", "☀", "♡"];

    let (deck, set_deck) = signal(Vec::<String>::new());
    let (opened, set_opened) = signal(Vec::<usize>::new());
    let (matched, set_matched) = signal(Vec::<usize>::new());
    let (playing, set_playing) = signal(false);

    let start = move |_| {
        let mut cards: Vec<String> =
            symbols.iter().map(|s| s.to_string()).collect();

        let mut rng = SimpleRng::new();
        rng.shuffle(&mut cards);

        set_deck.set(cards);
        set_opened.set(Vec::new());
        set_matched.set(Vec::new());
        set_playing.set(true);
    };

    let select_card = move |index: usize| {
        if !playing.get() {
            return;
        }

        if matched.get().contains(&index)
            || opened.get().contains(&index)
            || opened.get().len() >= 2
        {
            return;
        }

        let mut current = opened.get();
        current.push(index);

        if current.len() == 2 {
            let cards = deck.get();

            if cards[current[0]] == cards[current[1]] {
                let mut found = matched.get();
                found.extend(current.clone());

                set_matched.set(found);
                set_opened.set(Vec::new());
            } else {
                set_opened.set(current);
            }
        } else {
            set_opened.set(current);
        }
    };

    view! {
        <section class="ritual-card memory-card">
            <span class="section-kicker">"A LITTLE MEMORY GAME"</span>
            <h3>"Temukan Pasangannya"</h3>

            <p>
                "Buka dua kartu dan temukan pasangan yang sama."
            </p>

            <button class="primary-btn" on:click=start>
                "Mulai / Ulangi"
            </button>

            {move || {
                if playing.get() {
                    view! {
                        <div class="memory-board">
                            {move || {
                                (0..6).map(|index| {
                                    let is_open =
                                        opened.get().contains(&index)
                                        || matched.get().contains(&index);

                                    let symbol = deck.get()
                                        .get(index)
                                        .cloned()
                                        .unwrap_or_default();

                                    view! {
                                        <button
                                            class="memory-tile"
                                            class:is-flipped=is_open
                                            class:is-matched=move ||
                                                matched.get().contains(&index)
                                            on:click=move |_| select_card(index)
                                        >
                                            {if is_open {
                                                symbol
                                            } else {
                                                "✧".to_string()
                                            }}
                                        </button>
                                    }
                                }).collect_view()
                            }}
                        </div>

                        <p class="game-counter">
                            {move || format!(
                                "Pasangan ditemukan: {} dari 3",
                                matched.get().len() / 2
                            )}
                        </p>

                        {move || {
                            if matched.get().len() == 6 {
                                view! {
                                    <p class="success-message">
                                        "Semua pasangan bertemu! ♡"
                                    </p>
                                }.into_any()
                            } else {
                                view! {
                                    <p>"Tidak perlu terburu-buru. Nikmati permainannya."</p>
                                }.into_any()
                            }
                        }}
                    }.into_any()
                } else {
                    view! {
                        <p>"Permainan belum dimulai."</p>
                    }.into_any()
                }
            }}
        </section>
    }
}
