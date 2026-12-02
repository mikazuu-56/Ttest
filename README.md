# tekken6-rs

Kerangka simulasi pertarungan 3D bergaya Tekken 6 dalam bahasa Rust (deterministik 60 FPS), mencakup:
- Frame data (`startup`, `active`, `recovery`), `HitLevel` (`High`, `Mid`, `Low`, `Throw`), `Bound`, `Throw Break`
- Input buffer & pattern matcher (`f,n,d,df+2`, `f,f+2`, `b+2,1`, `f,n,d,df+4`)
- 3D Sidestep (`x`, `z`), `Rage` (HP <= 20%, multiplier 1.05x), `Juggle`, `Combo Scaling`
- `MatchSystem` (Best of 3, timer 60s, `Wall Splat`), `Stages` (`Floor Break` di Fallen Colony)
- `Counter Hit`, `Pushbox`, `Low Parry`, `ComboTracker`, `Replay` (export/import teks), `HUD`, & `AI Difficulty`

## Menjalankan di PC / Terminal
```bash
cargo test
cargo run
```

## Membangun APK via GitHub Actions
Unggah folder ini ke repositori GitHub lalu jalankan workflow **Build Android APK** di tab *Actions* untuk mengunduh hasil `.apk` dari *Artifacts*.
