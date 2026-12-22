-- Winterwacht, der Kampf: Beginn, der Kreis des Banns, zweite Hälfte mit Sturm und blauem Feuer.
local G = require("winterwacht/stand")
local combat, story = require("skald/combat"), require("skald/story")
local hud, waechter = require("hud"), require("waechter")
local held, boss = G.held, G.boss
local S = require("winterwacht/stimmung")
local K = {}

-- schnell = nach einem Neustart in der Arena, ohne Einleitung
function K.beginnt(schnell)
    G.mode = "kampf"
    store.checkpoint = "arena"
    held.solid, held.frozen = true, false
    G.F = combat.fighter(held, { hp = 100, poise = 16, poise_regen = 12, team = "held" })
    G.B = combat.fighter(boss, { hp = 900, poise = 95, poise_regen = 5, team = "frost" })
    G.lock = boss
    boss.solid = true
    waechter.start(boss, G.B, held, G.F)
    hud.boss("Frostwächter", "Hüter der Winterwacht")
    audio:play("boss_name", { vol = 0.8 })
    story.quest("boss", "Besiege den Frostwächter")
    play_music("musik_kampf1", 0.75, if schnell then 0.5 else 2)
end

-- Phase 2: Sturm zieht auf, die Feuer werden blau
local function phase2()
    G.phase = 2
    play_music("musik_kampf2", 0.8, 1.5)
    audio:loop("sturm", "sturm", 0.5, 3)
    S.feuer_farbe(v3(0.10, 0.45, 1.0), 15)
    S.env_to({ snowfall = 1.6, wind = 2.6, fog = 0.021, sky = 0.55, sun_strength = 1.7, aurora = 3.2 }, 3.5)
    S.runen(5, 2)
    S.glow_to(boss, 1.6, 2)
end

function K.update(dt)
    waechter.update(dt)
    -- Unsichtbare Grenze: der Bann hält beide im Kreis
    for _, e in { held, boss } do
        local r = vector.magnitude(flat(e.pos))
        if r > 12.4 then e:teleport(v3(e.pos.x * 12.4 / r, e.pos.y, e.pos.z * 12.4 / r), e.yaw) end
    end
    if not G.phase and G.B.hp < G.B.max_hp * 0.5 and waechter.can_rage() then
        waechter.wut()
        phase2()
    end
end

return K
