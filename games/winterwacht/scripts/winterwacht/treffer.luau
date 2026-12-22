-- Winterwacht, Treffer: Taumeln, Splitter und Funken, Ausweichen im letzten Moment.
local G = require("winterwacht/stand")
local hud, waechter = require("hud"), require("waechter")
local held = G.held

on("stagger", function(ev)
    if ev.f == G.F then
        G.F:action("taumeln", "treffer", { fade = 0.06 })
        held.yaw = yaw_to(held.pos, ev.by.e.pos)
    else
        waechter.taumeln()
    end
end)

on("damage", function(ev)
    audio:play(
        if ev.f == G.B then "treffer_eis" else "treffer_held",
        { pos = ev.pos, vol = 1, pitch = rand(0.92, 1.08) }
    )
    if ev.f == G.B then
        fx:burst({
            kind = "brocken",
            pos = ev.pos,
            count = 26,
            vel = ev.dir * 3 + UP * 1.6,
            spread = 2.4,
            size = 0.022,
            life = 1.0,
            gravity = 9.8,
            color = { 0.5, 0.78, 1.0, 1 },
        })
        fx:burst({
            kind = "funke",
            pos = ev.pos,
            count = 34,
            vel = ev.dir * 4 + UP,
            spread = 3.4,
            size = 0.008,
            life = 0.4,
            gravity = 7,
            color = { 2.0, 4.0, 8.0, 1 },
        })
        if rand() < 0.35 then audio:play("boss_schmerz", { pos = ev.pos, vol = 0.7 }) end
    else
        fx:burst({
            kind = "staub",
            pos = ev.pos,
            count = 16,
            vel = ev.dir * 2,
            spread = 1.2,
            size = 0.05,
            grow = 3,
            life = 0.6,
            color = { 0.45, 0.04, 0.03, 0.55 },
        })
        audio:play("held_schmerz", { pos = held.pos, vol = 0.8 })
        hud.hurt()
    end
end)

on("dodged", function(ev)
    if ev.f ~= G.F or (G.perfect_cd and G.perfect_cd > time.now) then return end
    -- Im letzten Moment ausgewichen: kurze Zeitlupe, der nächste Treffer sitzt härter
    G.perfect_cd = time.now + 1
    G.focus = 4
    audio:play("perfekt", { vol = 0.8 })
    hud.flash("Perfekt ausgewichen")
    G.stamina = math.min(100, G.stamina + 25)
    go(function()
        time.scale = 0.28
        wait_real(0.42)
        tween_real(0.25, function(q) time.scale = lerp(0.28, 1, q) end)
    end)
end)
