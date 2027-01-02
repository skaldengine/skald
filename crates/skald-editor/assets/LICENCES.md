# Fonts of the editor

| File | Source | Licence |
|---|---|---|
| `HostGrotesk.ttf` | github.com/google/fonts, `ofl/hostgrotesk`, The Host Grotesk Project Authors | SIL OFL 1.1, `HostGrotesk-OFL.txt` |
| `Inter.ttf` | github.com/google/fonts, `ofl/inter`, The Inter Project Authors | SIL OFL 1.1, `Inter-OFL.txt` |
| `JetBrainsMono.ttf` | github.com/google/fonts, `ofl/jetbrainsmono`, The JetBrains Mono Project Authors | SIL OFL 1.1, `JetBrainsMono-OFL.txt` |

`fonts.py` cut Inter and JetBrains Mono down to the letters the editor needs. Host Grotesk is the font of the website and has Latin letters only, Inter helps out with the rest. The licences allow redistribution together with a program. Icons: Phosphor, MIT, through the crate `egui-phosphor`.
