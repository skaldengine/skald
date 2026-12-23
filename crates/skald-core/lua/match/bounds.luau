-- Rand der Karte: Wer ihn überschreitet, hat ein paar Sekunden, um umzukehren, danach nimmt er Schaden.
-- `[bounds]` in der Partie-Datei, Beschreibung in docs/en/matches.md#the-edge-of-the-map
local shooter = require("skald/shooter")
local E = {}
local BEAT = 0.5 -- Sekunden zwischen zwei Verletzungen
E.weapon = "left the area" -- steht in der Liste der Besiegten statt einer Waffe

-- Fehler in der Partie-Datei. `list`: alles, was darin eine Stelle hat
function E.check(c, at, bad, list)
    local a = c.bounds.area
    if #a == 0 then return end
    if #a ~= 4 or a[1] >= a[3] or a[2] >= a[4] then
        bad(`{at}: [bounds] area has to be [x, z, x, z], the smaller corner first`)
        c.bounds.area = {}
        return
    end
    for k in list do
        for i, x in c[k] do
            if E.past(c, x.pos) then
                bad(`{at}: [[{k}]] {i} lies {string.format("%.1f", E.past(c, x.pos))} m outside [bounds] area`)
            end
        end
    end
end

-- Die nächste Stelle, die um `m` Meter innerhalb liegt
function E.inside(c, pos, m)
    local a = c.bounds.area
    if #a == 0 then return pos end
    m = math.min(m or 0, (a[3] - a[1]) / 2, (a[4] - a[2]) / 2)
    return v3(clamp(pos.x, a[1] + m, a[3] - m), pos.y, clamp(pos.z, a[2] + m, a[4] - m))
end
-- Meter jenseits des Rands, nil = drinnen
function E.past(c, pos)
    local d = dist(E.inside(c, pos), pos)
    return if d > 0 then d else nil
end

-- Jeden Schritt. Schaden gibt es nur, wo entschieden wird. Ein Mitspieler zählt hier für seine Anzeige mit
function E.step(g, dt)
    local b = g.cfg.bounds
    if #b.area == 0 or dt <= 0 then return end
    local counts = g.s.phase == "live" or g.s.phase == "warmup"
    for _, p in if shooter.decides then g.players else g.locals do
        local was = p.out
        if not p.alive or not counts then
            p.out = nil
        elseif E.past(g.cfg, p.e.pos) then
            p.out = math.max(0, (p.out or b.seconds) - dt)
            if p.out > 0 then
                p.burn = 0
            elseif shooter.decides then
                p.burn = (p.burn or 0) - dt
                if p.burn <= 0.001 then
                    p.burn += BEAT
                    p.s:hurt(b.damage * BEAT, { weapon = E.weapon, armour = 1, pos = p.s:eye(), dir = UP })
                end
            end
        elseif p.out then
            -- Kurz hinein und wieder hinaus schenkt keine neue Zeit
            p.out += dt * 2
            if p.out >= b.seconds then p.out = nil end
        end
        if (was == nil) ~= (p.out == nil) then emit("match:bounds", { p = p, out = p.out ~= nil }) end
    end
end

-- Ein Testspieler sucht sich nichts jenseits des Rands, und wer hinausgeriet, kommt zurück
function E.keep(g, p, goal)
    if #g.cfg.bounds.area == 0 then return goal end
    if E.past(g.cfg, p.e.pos) then
        local pos = E.inside(g.cfg, p.e.pos, 3)
        pos = nav.ready and nav:spot(pos) or pos
        return { pos = pos, radius = 1.5, urgent = true, run = true, why = "back into the area" }
    end
    if goal and E.past(g.cfg, goal.pos) then
        goal = table.clone(goal)
        local pos = E.inside(g.cfg, goal.pos, 2)
        goal.pos = nav.ready and nav:spot(pos) or pos
    end
    return goal
end

return E
