const affirmations = [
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
  "Terima kasih sudah terus mencoba, bahkan dengan cara yang kecil."
];

const moodMessages = {
  lelah: [
    "Kamu boleh mengurangi tempo. Istirahat bukan sesuatu yang harus kamu dapatkan dulu.",
    "Tubuhmu sedang meminta jeda; dengarkan dengan lembut, tanpa menyalahkan diri.",
    "Hari ini tak perlu ditaklukkan sekaligus. Pilih satu hal, atau pilih beristirahat.",
    "Kamu sudah berusaha. Tidak apa-apa kalau sekarang yang kamu lakukan hanya memulihkan tenaga."
  ],
  cemas: [
    "Coba lihat sekelilingmu: saat ini, temukan satu hal yang terasa aman atau akrab.",
    "Kamu tak perlu menyelesaikan semua kemungkinan sekarang. Kembali ke satu langkah yang nyata.",
    "Rasa cemas terasa kuat, tapi ia bukan ramalan. Beri dirimu waktu dan ruang.",
    "Letakkan telapak kaki di lantai. Kamu berada di sini, satu momen pada satu waktu."
  ],
  sedih: [
    "Kamu tak harus buru-buru merasa lebih baik. Perasaan ini boleh mendapat ruang.",
    "Kalau bisa, cari sedikit kehangatan: minum, selimut, atau seseorang yang kamu percaya.",
    "Menangis atau merasa rapuh tidak menghapus semua kekuatanmu.",
    "Hari ini mungkin berat. Kamu tetap pantas ditemani, termasuk oleh dirimu sendiri."
  ],
  kewalahan: [
    "Mari kecilkan bebannya: apa satu hal yang benar-benar perlu dilakukan sekarang?",
    "Kamu boleh menunda, membagi tugas, atau meminta bantuan. Tidak semuanya harus kamu tanggung.",
    "Tarik perhatianmu dari seluruh daftar ke satu langkah paling kecil.",
    "Berhenti sebentar bukan membuatmu tertinggal. Itu cara memberi ruang untuk berpikir."
  ],
  biasa: [
    "Hari yang biasa juga bagian dari hidup yang berharga. Kamu hadir, dan itu berarti.",
    "Kamu tak harus membuat hari ini istimewa untuk pantas merasa cukup.",
    "Boleh jadi hari ini tenang. Biarkan dirimu menikmati hal yang sederhana.",
    "Terima kasih sudah menjalani hari ini dengan caramu sendiri."
  ],
  lumayan: [
    "Sedikit lebih ringan tetaplah kemajuan. Nikmati tanpa perlu buru-buru.",
    "Senang mendengar ada bagian kecil yang terasa lumayan. Semoga ia tumbuh perlahan.",
    "Tidak harus sempurna untuk menjadi lebih baik. Langkahmu tetap berarti.",
    "Simpan rasa hangat ini sebagai pengingat: keadaan bisa berubah sedikit demi sedikit."
  ],
  bangga: [
    "Berhenti sejenak dan akui usahamu. Kamu boleh bangga tanpa mengecilkannya.",
    "Apa pun ukuran pencapaiannya, kamu tahu berapa banyak tenaga yang kamu berikan.",
    "Rayakan dirimu—bukan hanya hasilnya, tapi juga keberanian untuk mencoba.",
    "Bangga pada diri sendiri bukan sombong. Itu cara melihat perjuanganmu dengan jujur."
  ],
  bahagia: [
    "Biarkan dirimu menikmati rasa bahagia ini tanpa merasa harus minta maaf.",
    "Kamu pantas mendapatkan momen yang cerah. Rasakan sepenuhnya, pelan-pelan.",
    "Simpan satu detail kecil dari hari ini untuk dikenang nanti.",
    "Semoga kegembiraan ini menjadi teman yang lembut, bukan tuntutan agar selalu baik-baik saja."
  ]
};

const groundingSteps = [
  "Sebutkan 5 hal yang bisa kamu lihat di sekitarmu.",
  "Perhatikan 4 hal yang bisa kamu rasakan dengan sentuhan.",
  "Dengarkan 3 suara yang hadir di dekatmu.",
  "Temukan 2 aroma yang bisa kamu cium, atau bayangkan aroma yang menenangkan.",
  "Sadari 1 rasa di mulutmu, atau pilih satu kata yang menggambarkan kebutuhanmu saat ini."
];

const closingMessages = [
  "Satu langkah kecilmu hari ini tetap berarti. Kamu tidak harus menyelesaikan semuanya sekarang.",
  "Saat lelah, istirahatlah. Saat siap, kamu boleh melanjutkan dengan langkahmu sendiri.",
  "Dunia terasa luas, tapi kamu hanya perlu menghadapi satu momen pada satu waktu.",
  "Kamu pantas mendapatkan kelembutan, bukan hanya saat berhasil, tapi juga saat berjuang.",
  "Pelan-pelan, ya. Tidak semua hal harus selesai hari ini."
];

function chooseDifferent(items, current) {
  const choices = items.filter((item) => item !== current);
  return choices[Math.floor(Math.random() * choices.length)];
}

function chooseMoodMessage(mood, currentMessage = "") {
  const messages = moodMessages[mood] || [];
  return chooseDifferent(messages, currentMessage) || messages[0] || "";
}

const today = new Date().toLocaleDateString("en-CA");
const storageKey = "ruang-untukmu-state";
const defaultState = { date: today, mood: "", gratitude: "", hugged: false };
let state;
try {
  const saved = JSON.parse(localStorage.getItem(storageKey) || "null");
  state = saved && saved.date === today ? { ...defaultState, ...saved } : defaultState;
} catch (error) {
  console.warn("Tidak dapat membaca catatan tersimpan:", error);
  state = defaultState;
}

function persist() {
  try {
    localStorage.setItem(storageKey, JSON.stringify(state));
  } catch (error) {
    console.warn("Tidak dapat menyimpan catatan:", error);
    showToast("Catatan tidak dapat disimpan di perangkat ini.");
  }
}

function updateProgress() {
  const completed = Number(Boolean(state.mood)) + Number(Boolean(state.gratitude)) + Number(state.hugged);
  document.querySelector("#progress-count").textContent = `${completed}/3`;
  document.querySelector(".progress-ring").style.setProperty("--progress", `${completed * 120}deg`);
  document.querySelector(".progress-ring").setAttribute("aria-valuenow", String(completed));
}

function showToast(message) {
  const toast = document.querySelector("#toast");
  toast.textContent = message;
  toast.classList.add("show");
  window.clearTimeout(showToast.timeout);
  showToast.timeout = window.setTimeout(() => toast.classList.remove("show"), 2600);
}

document.querySelector("#affirmation-next").addEventListener("click", () => {
  const text = document.querySelector("#affirmation-title");
  const current = text.textContent;
  text.animate([{ opacity: 1, transform: "translateY(0)" }, { opacity: 0, transform: "translateY(8px)" }], { duration: 180, fill: "forwards" }).onfinish = () => {
    text.textContent = chooseDifferent(affirmations, current);
    text.animate([{ opacity: 0, transform: "translateY(-8px)" }, { opacity: 1, transform: "translateY(0)" }], { duration: 350, fill: "forwards" });
  };
});

document.querySelectorAll(".mood-option").forEach((button) => {
  button.setAttribute("aria-pressed", "false");
  button.addEventListener("click", () => {
    state.mood = button.dataset.mood;
    document.querySelectorAll(".mood-option").forEach((option) => {
      option.classList.toggle("selected", option === button);
      option.setAttribute("aria-pressed", String(option === button));
    });
    const response = document.querySelector("#mood-response");
    response.textContent = chooseMoodMessage(state.mood, response.textContent);
    persist();
    updateProgress();
  });
});

if (state.mood) {
  const selectedMood = document.querySelector(`[data-mood="${state.mood}"]`);
  if (selectedMood) {
    selectedMood.classList.add("selected");
    selectedMood.setAttribute("aria-pressed", "true");
    document.querySelector("#mood-response").textContent = chooseMoodMessage(state.mood);
  }
}

let breathingTimer;
let breathingStopper;
document.querySelector("#breathe-button").addEventListener("click", (event) => {
  const button = event.currentTarget;
  const orb = document.querySelector("#breathing-orb");
  const label = document.querySelector("#breath-label");
  if (orb.classList.contains("breathing")) {
    window.clearInterval(breathingTimer);
    window.clearTimeout(breathingStopper);
    orb.classList.remove("breathing");
    label.textContent = "siap?";
    button.innerHTML = 'mulai bernapas <span aria-hidden="true">→</span>';
    return;
  }
  let phaseIndex = 0;
  const phases = ["tarik napas", "tahan sebentar", "hembuskan"];
  orb.classList.add("breathing");
  button.textContent = "akhiri latihan";
  label.textContent = phases[0];
  breathingTimer = window.setInterval(() => {
    phaseIndex = (phaseIndex + 1) % phases.length;
    label.textContent = phases[phaseIndex];
  }, 4000);
  breathingStopper = window.setTimeout(() => {
    window.clearInterval(breathingTimer);
    orb.classList.remove("breathing");
    label.textContent = "indah, ya";
    button.innerHTML = 'mulai lagi <span aria-hidden="true">→</span>';
    state.hugged = true;
    persist();
    updateProgress();
    showToast("Kamu memberi dirimu satu menit yang berharga.");
  }, 60000);
});

document.querySelector("#gratitude-form").addEventListener("submit", (event) => {
  event.preventDefault();
  const input = document.querySelector("#gratitude-input");
  const value = input.value.trim();
  if (!value) {
    input.focus();
    showToast("Tuliskan satu hal kecil yang ingin kamu rayakan.");
    return;
  }
  state.gratitude = value;
  persist();
  updateProgress();
  document.querySelector("#gratitude-status").textContent = "Tersimpan. Kamu boleh bangga pada dirimu.";
  input.value = "";
  showToast("Satu hal kecilmu sudah tersimpan dengan baik.");
});

let groundingStep = 0;
const groundingPrompt = document.querySelector("#grounding-prompt");
const groundingProgress = document.querySelector("#grounding-progress");
const groundingButton = document.querySelector("#grounding-button");
groundingButton.addEventListener("click", () => {
  if (groundingStep >= groundingSteps.length) {
    groundingStep = 0;
    groundingPrompt.textContent = "Saat siap, kita mulai pelan-pelan.";
    groundingProgress.textContent = "5 langkah kecil · tanpa terburu-buru";
    groundingButton.innerHTML = 'mulai grounding <span aria-hidden="true">→</span>';
    groundingButton.removeAttribute("aria-label");
    return;
  }

  groundingPrompt.textContent = groundingSteps[groundingStep];
  groundingStep += 1;
  groundingProgress.textContent = `langkah ${groundingStep} dari ${groundingSteps.length}`;
  if (groundingStep === groundingSteps.length) {
    state.hugged = true;
    persist();
    updateProgress();
    groundingButton.innerHTML = 'selesai · mulai lagi <span aria-hidden="true">↻</span>';
    groundingButton.setAttribute("aria-label", "Ulangi latihan grounding");
    showToast("Terima kasih sudah kembali ke momen ini, satu langkah demi satu.");
    return;
  }
  groundingButton.innerHTML = 'langkah berikutnya <span aria-hidden="true">→</span>';
});

if (state.gratitude) {
  document.querySelector("#gratitude-status").textContent = "Tersimpan: " + state.gratitude;
}
updateProgress();

document.querySelector("#heart-button").addEventListener("click", (event) => {
  const button = event.currentTarget;
  const bounds = button.getBoundingClientRect();
  for (let index = 0; index < 9; index += 1) {
    const heart = document.createElement("span");
    heart.className = "heart-particle";
    heart.textContent = index % 3 === 0 ? "✦" : "♥";
    heart.style.left = `${bounds.left + bounds.width / 2 + (Math.random() * 44 - 22)}px`;
    heart.style.top = `${bounds.top + bounds.height / 3}px`;
    heart.style.setProperty("--drift", `${Math.random() * 90 - 45}px`);
    document.body.appendChild(heart);
    heart.addEventListener("animationend", () => heart.remove(), { once: true });
  }
  state.hugged = true;
  persist();
  updateProgress();
  document.querySelector("#journal-entry").hidden = false;
  document.querySelector("#journal-entry").textContent = "Terima kasih sudah bertahan sejauh ini. Aku memelukmu erat—dan aku bangga padamu.";
  showToast("Peluk hangat terkirim untukmu. ♡");
});

document.querySelector("#theme-toggle").addEventListener("click", () => {
  const isNight = document.body.classList.toggle("soft-night");
  document.querySelector("#theme-toggle").innerHTML = isNight ? '<span aria-hidden="true">☾</span>' : '<span aria-hidden="true">☼</span>';
  document.querySelector("#theme-toggle").setAttribute("aria-label", isNight ? "Kembali ke suasana terang" : "Ubah suasana halaman");
});

document.querySelector("#closing-quote").addEventListener("click", () => {
  const message = document.querySelector("#closing-message");
  message.animate([{ opacity: 1, transform: "translateY(0)" }, { opacity: 0, transform: "translateY(7px)" }], { duration: 160, fill: "forwards" }).onfinish = () => {
    message.textContent = chooseDifferent(closingMessages, message.textContent);
    message.animate([{ opacity: 0, transform: "translateY(-7px)" }, { opacity: 1, transform: "translateY(0)" }], { duration: 300, fill: "forwards" });
  };
});

const waterfall = document.querySelector("#waterfall");
const waterfallSymbols = ["✦", "♡", "✧", "✿", "·", "❋"];
for (let index = 0; index < 26; index += 1) {
  const stream = document.createElement("span");
  stream.className = "waterfall-stream";
  stream.style.setProperty("--stream-x", `${(index / 25) * 100}%`);
  stream.style.setProperty("--stream-duration", `${8 + Math.random() * 9}s`);
  stream.style.setProperty("--stream-delay", `${Math.random() * -16}s`);
  for (let dropIndex = 0; dropIndex < 5; dropIndex += 1) {
    const drop = document.createElement("span");
    drop.className = "waterfall-drop";
    drop.textContent = waterfallSymbols[Math.floor(Math.random() * waterfallSymbols.length)];
    drop.style.setProperty("--drop-delay", `${dropIndex * (1.3 + Math.random() * 1.2)}s`);
    drop.style.setProperty("--drop-size", `${10 + Math.random() * 11}px`);
    stream.appendChild(drop);
  }
  waterfall.appendChild(stream);
}

document.querySelector("#waterfall-button").addEventListener("click", (event) => {
  const button = event.currentTarget;
  const bounds = button.getBoundingClientRect();
  const symbols = ["♡", "✦", "✿", "✧", "✨", "💛"];
  for (let index = 0; index < 24; index += 1) {
    const particle = document.createElement("span");
    particle.className = "closing-particle";
    particle.textContent = symbols[Math.floor(Math.random() * symbols.length)];
    particle.style.left = `${bounds.left + Math.random() * bounds.width}px`;
    particle.style.top = `${bounds.top + bounds.height / 2}px`;
    particle.style.setProperty("--drift-x", `${Math.random() * 180 - 90}px`);
    particle.style.setProperty("--drift-y", `${-90 - Math.random() * 180}px`);
    document.body.appendChild(particle);
    particle.addEventListener("animationend", () => particle.remove(), { once: true });
  }
  showToast("Semangat hangat sedang turun khusus untukmu. ✨");
});

if ("IntersectionObserver" in window) {
  const revealItems = document.querySelectorAll(".hero-copy, .section-kicker, .letter-card, .affirmation-section, .section-heading, .ritual-card, .privacy-note, .journal-card, .closing-content");
  const revealObserver = new IntersectionObserver((entries, observer) => {
    entries.forEach((entry) => {
      if (entry.isIntersecting) {
        entry.target.classList.add("is-visible");
        observer.unobserve(entry.target);
      }
    });
  }, { threshold: 0.14, rootMargin: "0px 0px -32px 0px" });
  revealItems.forEach((item, index) => {
    item.classList.add("will-reveal");
    item.style.setProperty("--reveal-delay", `${Math.min(index % 5, 3) * 90}ms`);
    revealObserver.observe(item);
  });
}

const scrollProgressBar = document.querySelector("#scroll-progress-bar");
const heroArt = document.querySelector(".hero-art");
const reduceMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
let scrollFrame = 0;

function updateScrollMotion() {
  scrollFrame = 0;
  const scrollableHeight = document.documentElement.scrollHeight - document.documentElement.clientHeight;
  const progress = scrollableHeight > 0 ? Math.min(window.scrollY / scrollableHeight, 1) : 0;
  scrollProgressBar.style.transform = `scaleX(${progress})`;
  heroArt.style.setProperty("--hero-parallax", reduceMotion ? "0px" : `${Math.max(-30, window.scrollY * -0.035)}px`);
}

function requestScrollMotion() {
  if (!scrollFrame) scrollFrame = window.requestAnimationFrame(updateScrollMotion);
}

window.addEventListener("scroll", requestScrollMotion, { passive: true });
window.addEventListener("resize", requestScrollMotion);
updateScrollMotion();

const calmGame = document.querySelector("#calm-game");
const gameSky = document.querySelector("#game-sky");
const gameProgress = document.querySelector(".game-progress");
const gameCount = document.querySelector("#game-count");
const gameEncouragement = document.querySelector("#game-encouragement");
const gameResult = document.querySelector("#game-result");
const gameOpenButton = document.querySelector("#game-open");
const gameSymbols = ["✦", "✧", "♡", "✿", "❋", "✦", "✧"];
const gameEncouragements = [
  "Satu cahaya tertangkap. Kamu boleh mengambil jeda kecil.",
  "Pelan-pelan saja. Perhatianmu kembali ke hal sederhana.",
  "Kamu sedang memberi ruang untuk satu momen yang lebih ringan.",
  "Tak perlu cepat. Kamu yang menentukan ritmenya.",
  "Satu cahaya lagi tumbuh dari perhatian kecilmu.",
  "Kamu melakukan ini dengan caramu sendiri. Itu cukup.",
  "Lihat, taman kecilmu tumbuh satu demi satu."
];
const gameSpots = [
  { x: 10, y: 13 }, { x: 47, y: 12 }, { x: 83, y: 15 },
  { x: 25, y: 48 }, { x: 66, y: 47 },
  { x: 10, y: 79 }, { x: 48, y: 80 }, { x: 83, y: 78 }
];
let capturedLights = 0;
let gameScrollY = 0;
let gameIsOpen = false;

function createGameLights() {
  gameSky.replaceChildren();
  capturedLights = 0;
  gameCount.textContent = "0";
  gameProgress.setAttribute("aria-valuenow", "0");
  gameProgress.hidden = false;
  gameSky.hidden = false;
  gameResult.hidden = true;
  gameEncouragement.hidden = false;
  gameEncouragement.textContent = "Pilih satu cahaya yang menarik perhatianmu.";

  const shuffledSpots = [...gameSpots].sort(() => Math.random() - 0.5).slice(0, gameSymbols.length);
  shuffledSpots.forEach((spot, index) => {
    const light = document.createElement("button");
    light.type = "button";
    light.className = "game-light";
    light.textContent = gameSymbols[index];
    light.setAttribute("aria-label", `Sentuh cahaya ${index + 1} untuk menumbuhkan taman`);
    light.style.setProperty("--light-x", `${spot.x}%`);
    light.style.setProperty("--light-y", `${spot.y}%`);
    light.style.setProperty("--light-delay", `${Math.random() * -4.5}s`);
    light.addEventListener("click", () => {
      if (light.disabled) return;
      light.disabled = true;
      light.classList.add("is-caught");
      capturedLights += 1;
      gameCount.textContent = String(capturedLights);
      gameProgress.setAttribute("aria-valuenow", String(capturedLights));
      gameEncouragement.textContent = gameEncouragements[capturedLights - 1];

      const nextLight = Array.from(gameSky.querySelectorAll(".game-light")).find((item) => item !== light && !item.disabled);
      if (nextLight) nextLight.focus({ preventScroll: true });

      if (capturedLights === gameSymbols.length) {
        gameSky.hidden = true;
        gameProgress.hidden = true;
        gameEncouragement.hidden = true;
        gameResult.hidden = false;
        gameResult.focus();
      }
      window.setTimeout(() => light.remove(), 560);
    });
    gameSky.appendChild(light);
  });
}

function openCalmGame() {
  gameScrollY = window.scrollY;
  gameIsOpen = true;
  createGameLights();
  calmGame.hidden = false;
  document.body.classList.add("game-open");
  document.querySelector("#game-exit").focus();
}

function closeCalmGame() {
  if (!gameIsOpen) return;
  gameIsOpen = false;
  calmGame.hidden = true;
  document.body.classList.remove("game-open");
  document.documentElement.style.scrollBehavior = "auto";
  window.scrollTo(0, gameScrollY);
  document.documentElement.style.scrollBehavior = "";
  gameOpenButton.focus({ preventScroll: true });
}

gameOpenButton.addEventListener("click", openCalmGame);
document.querySelector("#game-exit").addEventListener("click", closeCalmGame);
document.querySelector("#game-return").addEventListener("click", closeCalmGame);
document.querySelector("#game-replay").addEventListener("click", () => {
  createGameLights();
  const firstLight = gameSky.querySelector(".game-light");
  if (firstLight) firstLight.focus({ preventScroll: true });
});

calmGame.addEventListener("keydown", (event) => {
  if (!gameIsOpen) return;
  if (event.key === "Escape") {
    event.preventDefault();
    closeCalmGame();
    return;
  }
  if (event.key !== "Tab") return;

  const focusable = Array.from(calmGame.querySelectorAll("button:not(:disabled)"))
    .filter((element) => !element.closest("[hidden]"));
  if (!focusable.length) return;
  const first = focusable[0];
  const last = focusable[focusable.length - 1];
  if (event.shiftKey && document.activeElement === first) {
    event.preventDefault();
    last.focus();
  } else if (!event.shiftKey && document.activeElement === last) {
    event.preventDefault();
    first.focus();
  }
});

const memoryPreview = document.querySelector("#memory-preview");
const memoryStart = document.querySelector("#memory-start");
const memoryPlay = document.querySelector("#memory-play");
const memoryBoard = document.querySelector("#memory-board");
const memoryProgress = document.querySelector("#memory-progress");
const memoryMessage = document.querySelector("#memory-message");
const memoryRestart = document.querySelector("#memory-restart");
const memoryPairs = [
  { symbol: "✿", label: "bunga" },
  { symbol: "☀", label: "matahari" },
  { symbol: "♡", label: "hati" }
];
let openMemoryCards = [];
let matchedMemoryPairs = 0;
let memoryLocked = false;

function startMemoryGame() {
  openMemoryCards = [];
  matchedMemoryPairs = 0;
  memoryLocked = false;
  memoryProgress.textContent = "pasangan ditemukan: 0 dari 3";
  memoryMessage.textContent = "Buka dua kartu yang terasa menarik. Tak perlu terburu-buru.";
  memoryRestart.hidden = true;
  memoryPreview.hidden = true;
  memoryStart.hidden = true;
  memoryPlay.hidden = false;
  memoryBoard.replaceChildren();

  const deck = [...memoryPairs, ...memoryPairs].sort(() => Math.random() - 0.5);
  deck.forEach((card, index) => {
    const tile = document.createElement("button");
    tile.type = "button";
    tile.className = "memory-tile";
    tile.setAttribute("aria-label", `Kartu ${index + 1}, tertutup`);
    tile.innerHTML = '<span class="memory-tile-inner"><span class="memory-side memory-back" aria-hidden="true">✧</span><span class="memory-side memory-face" aria-hidden="true"></span></span>';
    tile.querySelector(".memory-face").textContent = card.symbol;
    tile.addEventListener("click", () => {
      if (memoryLocked || tile.classList.contains("is-matched") || openMemoryCards.includes(tile)) return;
      tile.classList.add("is-flipped");
      tile.setAttribute("aria-label", `Kartu terbuka: ${card.label}`);
      openMemoryCards.push(tile);
      if (openMemoryCards.length < 2) return;

      const [firstTile, secondTile] = openMemoryCards;
      const firstCard = deck[Number(firstTile.dataset.cardIndex)];
      const secondCard = deck[Number(secondTile.dataset.cardIndex)];
      memoryLocked = true;
      if (firstCard.symbol === secondCard.symbol) {
        firstTile.classList.add("is-matched");
        secondTile.classList.add("is-matched");
        firstTile.setAttribute("aria-label", `Pasangan ${firstCard.label} ditemukan`);
        secondTile.setAttribute("aria-label", `Pasangan ${secondCard.label} ditemukan`);
        matchedMemoryPairs += 1;
        memoryProgress.textContent = `pasangan ditemukan: ${matchedMemoryPairs} dari 3`;
        openMemoryCards = [];
        memoryLocked = false;

        if (matchedMemoryPairs === memoryPairs.length) {
          memoryMessage.textContent = "Semua pasangan bertemu. Kamu boleh membawa jeda kecil ini bersamamu.";
          memoryRestart.hidden = false;
          memoryRestart.focus({ preventScroll: true });
        } else {
          memoryMessage.textContent = "Pasangan ditemukan. Pelan-pelan, cari yang lain kalau kamu mau.";
        }
        return;
      }

      memoryMessage.textContent = "Belum sama—tidak apa-apa. Kita coba lagi dengan santai.";
      window.setTimeout(() => {
        [firstTile, secondTile].forEach((openTile) => {
          openTile.classList.remove("is-flipped");
          openTile.setAttribute("aria-label", `Kartu ${Number(openTile.dataset.cardIndex) + 1}, tertutup`);
        });
        openMemoryCards = [];
        memoryLocked = false;
        memoryMessage.textContent = "Pilih dua kartu lagi, sesuai ritmemu.";
      }, 750);
    });
    tile.dataset.cardIndex = String(index);
    memoryBoard.appendChild(tile);
  });
}

memoryStart.addEventListener("click", startMemoryGame);
memoryRestart.addEventListener("click", startMemoryGame);
