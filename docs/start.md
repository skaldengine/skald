# Skald in zwei Minuten

Skald ist eine Engine für Story-Spiele. Es gibt keinen Editor: Ein Spiel besteht aus Textdateien in `games/<name>`, und das Programm `skald` macht alles andere.

```
games/winterwacht/
  game.toml            Titel, Startszene, Ziel-Bildrate
  materials.toml       Oberflächen
  scenes/*.toml        Was wo steht, Licht, Wetter, Kamera
  scripts/*.luau       Spielregeln. scripts/<szene>.luau gehört zur gleichnamigen Szene
  characters/*.toml    Figuren: Modell, Maße, Waffe, treffbare Stellen
  anims/*.toml         Bewegungen als Posen mit Zeitpunkten
  cutscenes/*.toml     Zwischenszenen: Kamera, Text, Klang
  bots/*.luau          Testspieler
  pictures.toml        Feste Ansichten für den Bildvergleich
art/*.py               Erzeugt Modelle, Texturen und Klänge nach cache/art
shaders/*.slang        Grafik
```

## Arbeiten

1. `skald dev` öffnet das Spiel im Fenster, `skald dev --headless` läuft ohne Fenster.
2. `skald look --at boss --side front` macht ein Bild. Die Ansicht bleibt gemerkt.
3. Datei ändern und speichern. Das Spiel lädt nur das Geänderte neu und steht wieder im selben Moment.
4. `skald change` wartet auf das Ergebnis: Vergleichsbild (vorher, nachher, Unterschied), Fehler mit Datei und Zeile, Kosten in Millisekunden. Rückgabewert 1 bei Fehlern.

Bei einem Fehler läuft der letzte funktionierende Stand weiter. Nichts neu starten, nur die Datei berichtigen.

Weitere Wege, schnell zu urteilen:

- `skald variants env.fog 0.002,0.006,0.02` zeigt mehrere Werte nebeneinander.
- `skald set material.gold.a.rough 0.4` ändert live, ohne Datei.
- `skald strip 0.1,0.2,0.3,0.4 --code "world:find('held'):play('hieb1')" --at held` zeigt eine Bewegung als Bilderbogen.
- `skald press attack --frames 6 --after 40` spielt einen Tastendruck, `skald rewind --seconds 5` spult zurück.
- `skald query boss` und `skald eval "return store"` lesen den Zustand.
- `skald perf` sagt, welcher Abschnitt wie viel kostet.

`skald docs befehle` listet alles auf. Als MCP-Server: `skald mcp`.

## Prüfen und ausliefern

- `skald check` prüft alle Dateien ohne Grafikkarte: Schreibfehler, fehlende Modelle, Materialien, Klänge und Haken von Zwischenszenen, jede Szene 3 Sekunden lang.
- `skald test` lässt die Testspieler das Spiel durchspielen. Gescheiterte Läufe liegen als Aufzeichnung in `cache/tests` und lassen sich mit `skald replay load <datei>` ansehen.
- `skald replay save <datei>` schreibt Eingaben, `eval`-Befehle, Spielstand und Startwert des Zufalls seit dem Start auf.
- `skald compare` vergleicht feste Ansichten mit gespeicherten Bildern, `--accept` übernimmt die neuen.
- `skald build` legt das fertige Spiel nach `dist/`, ohne Dev-Teile, `bots/` und Vergleichsbilder. Texte in Unterordnern kommen mit.

## Was die Engine von selbst erledigt

- Nur Sichtbares wird gezeichnet: Bildausschnitt, Verdeckung und Rückseiten fallen in kleinen Gruppen von rund 100 Dreiecken weg.
- Detailstufen entstehen beim Aufbereiten und wechseln unsichtbar. Modelle dürfen Millionen Dreiecke haben.
- Alle Shader sind vor dem ersten Bild fertig. Im Spiel wird nichts mehr übersetzt.
- Die Auflösung passt sich an, wenn die Grafikkarte das Ziel nicht hält.
- Licht, Schatten und Spiegelungen kommen aus Raytracing. Es gibt keine Lichtkarten und nichts vorzuberechnen.
- Schnee legt sich auf Oberseiten, Fußspuren bleiben.
- Jeder Lauf ist wiederholbar: gleiche Eingaben, gleiches Ergebnis.
