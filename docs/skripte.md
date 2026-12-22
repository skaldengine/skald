# Skripte (Luau)

`scripts/<szene>.luau` wird mit der Szene geladen. Drei Funktionen ruft die Engine auf, alle freiwillig:

```lua
function start() end      -- einmal, darf wait() benutzen
function tick(dt) end     -- jedes Bild vor Bewegung und Physik, dt in Sekunden
function draw() end       -- jedes Bild danach: Oberfläche zeichnen
```

Einheiten: Meter, Sekunden, Grad. y zeigt nach oben, vorne ist -z, rechts +x. Vektoren sind Luau-`vector` mit `.x .y .z`.

## Abläufe

```lua
go(function()                         -- läuft nebenher
    wait(1.5)                         -- Spielzeit (Zeitlupe zählt)
    wait_real(1)                      -- echte Zeit
    wait_for(function() return boss.pos.y < 0 end, 5)   -- Bedingung, höchstens 5 s
    tween(0.8, function(k) world.fade = k end)          -- k läuft weich von 0 bis 1, tween_real in echter Zeit
end)
stop(ablauf)                          -- mit dem Rückgabewert von go
```

Ereignisse: `on("hit" | "anim" | "done" | "step", f)` liefert eine Funktion zum Abmelden. Eigene Ereignisse mit `emit("name", daten)`.

| Ereignis | Felder |
|---|---|
| `anim` | `who, name, value`: Marke aus der Animationsdatei |
| `done` | `who, clip`: Animation zu Ende |
| `hit` | `who, target, key, pos, dir`: Klinge trifft Figur |
| `step` | `who, pos, force`: Fuß setzt auf |

Rechenhilfen: `v3(x,y,z)`, `UP`, `flat(v)`, `dist(a,b)` (waagerecht), `lerp`, `clamp`, `smooth(t)`, `damp(a,b,rate,dt)`, `wrap(grad)`, `yaw_to(a,b)`, `dir_of(yaw)`, `turn(ding,yaw,grad_je_s,dt)`, `rand(a,b)`. Zufall kommt aus der Welt, deshalb bleiben Aufzeichnungen gültig.

`require("name")` lädt `scripts/name.luau`, `data("dialoge/x")` liest eine toml als Tabelle.

## world

`world:find(name)`, `world:all(tag)`, `world:spawn{ model=, pos=, … }` (Felder wie `[[entity]]`), `world:ground(x,z)`, `world:ray(von, richtung, weite)` → `{ pos, normal, dist, entity }` oder nil, `world:load(szene)`, `world:quit()`, `world:random(a,b)`, `world.fade` (0 schwarz), `world.env.<wert>`, `world.fire_power`, `world.scene`.

`change_scene(name, sekunden)` blendet ab und lädt. `fade_to(ziel, sekunden)` in Abläufen.

## Dinge und Figuren

Lesen und schreiben: `pos, yaw, scale, visible, glow, snow, dissolve, tint, name, power` (Licht), `fire` (Stärke der Flammen), `fire_tint`. Nur lesen: `id, alive, tags, forward, right`.
Allgemein: `:remove()`, `:rotate(y,x,z)`, `:teleport(pos,yaw)`, `:push(impuls,drehung)`, `:collider(an)` (aus- und wieder einschalten), `:attach(anderes, "weapon"|knochen, versatz, drehung)`, `:detach()`. Ein fester `collider` zieht mit, wenn ein Skript das Ding bewegt, dreht oder vergrößert.

Figuren zusätzlich: `vel` (gewünschte Geschwindigkeit), `jump`, `grounded`, `solid`, `hurtable`, `frozen`, `root_scale`, `clip`, `clip_time`, `clip_speed`.

```lua
held:play("hieb1", { fade = 0.12, speed = 1, hold = false })
held:stop(0.2)                 -- zurück zur Grundhaltung, Laufen geht von selbst
held:base("kampf")             -- andere Grundhaltung
held:look(boss)                -- Kopf und Augen folgen, nil beendet
held:flinch(v3(0,0,2))         -- Stoß durch den Körper, ohne Animation
held:bone("hand_r")            -- Ort eines Knochens
local a, b = held:blade()      -- Klinge: Anfang und Spitze
local key = held:attack{ radius = 0.2, bone = "foot_r" }   -- ab jetzt trifft die Klinge
held:attack_end()
held:events("hieb1")           -- { {t=, name=}, … }
drache:body(punkte)            -- Wesen mit body: Körper auf diese Linie legen
drache:turn("jaw", 0, 20, 0)   -- einzelnen Knochen drehen: links/rechts, nicken, rollen
```

## cam, input, time

`cam.pos, cam.target, cam.fov, cam.roll, cam.focus, cam.aperture`, `cam.see_through` (Unbewegtes in der Bildmitte bis zu diesem Abstand auflösen; die Verfolgerkamera setzt es selbst), `cam:cut()` (harter Schnitt, setzt Verlauf zurück), `cam:shake(stärke)`.

`input:pressed(aktion)` (gerade gedrückt), `input:down(aktion)`, `input:consume(aktion)`, `input.x, input.y` (Laufen), `input.look_x, input.look_y`, `input.pad`. Aktionen: attack, heavy, dodge, jump, lock, use, heal, sprint, pause, skip, block, left, right, up, down, walk.

`time.now, time.dt, time.real_dt, time.scale` (Zeitlupe), `time:hitstop(sekunden)`.

## Klang

`audio:play(name, { pos=, vol=, pitch=, range= })`: gibt es `name_1`, `name_2` …, wird gewechselt.
`audio:loop(schlüssel, name, lautstärke, blende, { pos=, range= })`: Dauerklang, Lautstärke 0 blendet aus.
`play_music(name, lautstärke, blende)` blendet weich über. `audio:stop_all(blende)`.

## Oberfläche

1080 Zeilen hoch, `ui.width` breit, unabhängig von der Auflösung. Farben sind `{r,g,b,a}`.

`ui:text(x, y, text, { size, align = 0|0.5|1, color, spacing, shadow })` (y ist die Grundlinie), `ui:wrap(text, größe, breite)`, `ui:measure(text, größe)`, `ui:rect(x,y,b,h,farbe,ecke,weich)`, `ui:gradient(x,y,b,h,farbe1,farbe2,nach_unten)`, `ui:ring(x,y,radius,dicke,füllung,farbe)`, `ui:project(pos)` → x, y, sichtbar.

## Teilchen und Spuren

```lua
fx:burst{ kind = "funke", pos = p, count = 40, vel = UP * 3, spread = 4, size = 0.01, life = 0.6, gravity = 9 }
local id = fx:emitter({ kind = "glut", rate = 20, … }, folgt)   -- fx:rate(id, n), fx:stop(id)
fx:stamp{ pos = p, dir = d, len = 0.5, width = 0.1, depth = 0.1, pack = 1 }   -- Abdruck im Schnee
```
Arten: staub, glut, brocken, funke.

## Spielstand

`store.name = wert` bleibt über Szenen und Neustarts erhalten. Erlaubt ist alles, was JSON kann.

## Mitgelieferte Bausteine

- `require("skald/camera")`: Verfolgerkamera mit Zielerfassung und Kollision (`follow`), Kamerafahrten (`shot`), weicher Rückweg ins Spiel (`take_over`).
- `require("skald/combat")`: `fighter(ding, { hp, poise, team })`, `f:attack{ clip, damage, poise, stop, shake, turn, swing, sound }` (Klang beim Schwung, beim Treffer), `f:action(zustand, clip, { invuln = {von,bis} })`, `f:update(dt, ziel)`. Meldet `damage` (`amount` samt `power` des Angreifers), `dodged`, `stagger`, `death`.
- `require("skald/story")`: `say(wer, text)`, `play("zwischenszene")`, `hook(name, f)`, `quest(id, text)`, `finish(id)`, `update(real_dt)`, `draw()`.
- `require("skald/crowd")`: Leute auf Wegen. `walk(ding, { punkte, speed, ring, dir, start, side, halt = { [3] = { secs, clip, blick } }, ende })`, `drop(ding)`, `update(dt)`. `crowd.linse`: Abstand zur Kamera.
- `require("skald/creature")`: Drachen und Schlangen auf einer Flugbahn. `fly(ding, { keys = { {sekunde, ort}, … }, length, wave, turns, beat, bank, legs, jaw })`, `update(dt)`, `drop(ding)`.

## Testspieler

`bots/<name>.luau` gibt eine Funktion zurück, die jedes Bild die Eingabe liefert:

```lua
-- szene: winterwacht
-- zeit: 180
return function(dt)
    if store.gewonnen then pass("Boss besiegt") end      -- oder fail("Grund")
    return { x = 0, y = 1, attack = true }
end
```
