
use crate::rng::SimpleRng;

pub const AFFIRMATIONS: &[&str] = &[
    "Kamu tidak terlambat. Kamu sedang tumbuh dengan caramu sendiri.",
    "Perempuan hebat juga boleh beristirahat. Dunia bisa menunggu sebentar.",
    "Kamu sudah menjadi seseorang yang dulu sangat kamu butuhkan.",
    "Tidak harus sempurna untuk pantas dicintai. Kamu cukup, sekarang.",
    "Lihat semua yang sudah kamu lewati. Kamu lebih kuat dari yang kamu kira.",
    "Langkah kecil tetap membawamu ke tempat yang lebih baik.",
    "Kamu boleh memulai lagi, sebanyak yang kamu perlukan.",
    "Ada kelembutan dalam caramu terus mencoba. Jangan lupakan itu.",
    "Nilaimu tidak ditentukan oleh seberapa banyak yang berhasil kamu selesaikan.",
    "Kamu tidak perlu punya semua jawabannya hari ini.",
    "Berhenti sejenak juga bagian dari perjalanan.",
    "Kamu boleh meminta bantuan. Kamu tidak harus memikul semuanya sendiri.",
    "Perasaanmu datang dan pergi; kamu tetap dirimu yang berharga.",
    "Satu hal kecil yang selesai tetap sebuah pencapaian.",
    "Kamu pantas menerima kasih sayang, termasuk dari dirimu sendiri.",
    "Tak apa jika kemajuanmu tidak terlihat oleh orang lain.",
    "Hari yang berat bukan bukti bahwa kamu gagal.",
    "Kamu boleh berkata tidak pada hal yang mengurasmu.",
    "Tak perlu membandingkan bab hidupmu dengan cerita orang lain.",
    "Kamu sudah bertahan melewati banyak hari yang pernah terasa mustahil.",
    "Lembut pada diri sendiri bukan berarti menyerah.",
    "Kamu boleh mengubah arah dan tetap menyebutnya bertumbuh.",
    "Kamu tidak harus mendapatkan istirahat dengan cara bekerja lebih keras.",
    "Ada keberanian dalam mencoba lagi dengan tenaga yang tersisa.",
    "Hari ini cukup dijalani satu napas, satu langkah.",
    "Kamu layak dirayakan, bahkan saat tidak sedang produktif.",
    "Tidak apa-apa jika yang terbaik hari ini terlihat berbeda dari kemarin.",
    "Kamu boleh merasa bangga tanpa mengecilkan perjuanganmu.",
    "Masa lalu menjelaskan sebagian ceritamu, bukan menentukan seluruhnya.",
    "Kamu sedang belajar; kamu tidak harus langsung mahir.",
    "Semoga kamu berbicara pada dirimu seperti pada seseorang yang kamu sayangi.",
    "Kamu punya hak untuk tumbuh dengan tempo yang terasa aman bagimu.",
    "Kamu berharga saat bersemangat, dan tetap berharga saat kehabisan tenaga.",
    "Tak semua hal perlu dibereskan malam ini.",
    "Kamu tidak sendirian dalam membutuhkan jeda.",
    "Terima kasih sudah terus mencoba, bahkan dengan cara yang kecil.",
];

pub const GROUNDING_STEPS: &[&str] = &[
    "Sebutkan 5 hal yang bisa kamu lihat di sekitarmu.",
    "Perhatikan 4 hal yang bisa kamu rasakan dengan sentuhan.",
    "Dengarkan 3 suara yang hadir di dekatmu.",
    "Temukan 2 aroma yang bisa kamu cium, atau bayangkan aroma yang menenangkan.",
    "Sadari 1 rasa di mulutmu, atau pilih satu kata yang menggambarkan kebutuhanmu saat ini.",
];

pub const CLOSING_MESSAGES: &[&str] = &[
    "Satu langkah kecilmu hari ini tetap berarti. Kamu tidak harus menyelesaikan semuanya sekarang.",
    "Saat lelah, istirahatlah. Saat siap, kamu boleh melanjutkan dengan langkahmu sendiri.",
    "Dunia terasa luas, tapi kamu hanya perlu menghadapi satu momen pada satu waktu.",
    "Kamu pantas mendapatkan kelembutan, bukan hanya saat berhasil, tapi juga saat berjuang.",
    "Pelan-pelan, ya. Tidak semua hal harus selesai hari ini.",
];

pub fn mood_messages(mood: &str) -> &'static [&'static str] {
    match mood {
        "lelah" => &[
            "Kamu boleh mengurangi tempo. Istirahat bukan sesuatu yang harus kamu dapatkan dulu.",
            "Tubuhmu sedang meminta jeda; dengarkan dengan lembut, tanpa menyalahkan diri.",
            "Hari ini tak perlu ditaklukkan sekaligus. Pilih satu hal, atau pilih beristirahat.",
            "Kamu sudah berusaha. Tidak apa-apa kalau sekarang yang kamu lakukan hanya memulihkan tenaga.",
        ],
        "cemas" => &[
            "Coba lihat sekelilingmu: saat ini, temukan satu hal yang terasa aman atau akrab.",
            "Kamu tak perlu menyelesaikan semua kemungkinan sekarang. Kembali ke satu langkah yang nyata.",
            "Rasa cemas terasa kuat, tapi ia bukan ramalan. Beri dirimu waktu dan ruang.",
            "Letakkan telapak kaki di lantai. Kamu berada di sini, satu momen pada satu waktu.",
        ],
        "sedih" => &[
            "Kamu tak harus buru-buru merasa lebih baik. Perasaan ini boleh mendapat ruang.",
            "Kalau bisa, cari sedikit kehangatan: minum, selimut, atau seseorang yang kamu percaya.",
            "Menangis atau merasa rapuh tidak menghapus semua kekuatanmu.",
            "Hari ini mungkin berat. Kamu tetap pantas ditemani, termasuk oleh dirimu sendiri.",
        ],
        "kewalahan" => &[
            "Mari kecilkan bebannya: apa satu hal yang benar-benar perlu dilakukan sekarang?",
            "Kamu boleh menunda, membagi tugas, atau meminta bantuan. Tidak semuanya harus kamu tanggung.",
            "Tarik perhatianmu dari seluruh daftar ke satu langkah paling kecil.",
            "Berhenti sebentar bukan membuatmu tertinggal. Itu cara memberi ruang untuk berpikir.",
        ],
        "biasa" => &[
            "Hari yang biasa juga bagian dari hidup yang berharga. Kamu hadir, dan itu berarti.",
            "Kamu tak harus membuat hari ini istimewa untuk pantas merasa cukup.",
            "Boleh jadi hari ini tenang. Biarkan dirimu menikmati hal yang sederhana.",
            "Terima kasih sudah menjalani hari ini dengan caramu sendiri.",
        ],
        "lumayan" => &[
            "Sedikit lebih ringan tetaplah kemajuan. Nikmati tanpa perlu buru-buru.",
            "Senang mendengar ada bagian kecil yang terasa lumayan. Semoga ia tumbuh perlahan.",
            "Tidak harus sempurna untuk menjadi lebih baik. Langkahmu tetap berarti.",
            "Simpan rasa hangat ini sebagai pengingat: keadaan bisa berubah sedikit demi sedikit.",
        ],
        "bangga" => &[
            "Berhenti sejenak dan akui usahamu. Kamu boleh bangga tanpa mengecilkannya.",
            "Apa pun ukuran pencapaiannya, kamu tahu berapa banyak tenaga yang kamu berikan.",
            "Rayakan dirimu—bukan hanya hasilnya, tapi juga keberanian untuk mencoba.",
            "Bangga pada diri sendiri bukan sombong. Itu cara melihat perjuanganmu dengan jujur.",
        ],
        "bahagia" => &[
            "Biarkan dirimu menikmati rasa bahagia ini tanpa merasa harus minta maaf.",
            "Kamu pantas mendapatkan momen yang cerah. Rasakan sepenuhnya, pelan-pelan.",
            "Simpan satu detail kecil dari hari ini untuk dikenang nanti.",
            "Semoga kegembiraan ini menjadi teman yang lembut, bukan tuntutan agar selalu baik-baik saja.",
        ],
        _ => &[],
    }
}

pub fn choose_random(items: &[&str]) -> String {
    if items.is_empty() {
        return String::new();
    }
    let mut rng = SimpleRng::new();
    let idx = rng.gen_range(0, items.len());
    items[idx].to_string()
}

pub fn choose_different(items: &[&str], current: &str) -> String {
    let choices: Vec<&str> = items
        .iter()
        .cloned()
        .filter(|item| *item != current)
        .collect();

    if choices.is_empty() {
        return items.first().unwrap_or(&"").to_string();
    }

    let mut rng = SimpleRng::new();
    let idx = rng.gen_range(0, choices.len());
    choices[idx].to_string()
}

pub fn choose_mood_message(mood: &str, current: &str) -> String {
    let messages = mood_messages(mood);

    if messages.is_empty() {
        return String::new();
    }

    choose_different(messages, current)
}
