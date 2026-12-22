-- Lindwurm, Flügelschlag: wie oft und wie tief er schlägt, wann er gleitet, und wie der Leib dabei steigt und sackt.
local flug = require("drachenflug")
local rau = require("drachenflug/rauschen")
local mag = vector.magnitude
local sin, cos, floor, pi, tau = math.sin, math.cos, math.floor, math.pi, math.pi * 2
local T = {}

-- Lage im Schlag: 0 oben, AB unten, 1 wieder oben. Der Abschlag dauert länger, weil er gegen das Gewicht arbeitet
local AB = 0.56
T.AB = AB

function T.lage(t)
    t = t % 1
    return if t < AB then cos(pi * t / AB) else -cos(pi * (t - AB) / (1 - AB))
end

-- Sanfter Hügel zwischen a und b, sonst 0
function T.huegel(t, a, b)
    t = t % 1
    if t < a then
        t += 1
    end
    local x = (t - a) / (b - a)
    return if x > 0 and x < 1 then sin(pi * x) ^ 2 else 0
end

-- Vor jedem Schritt: Schlagstärke, Takt und Aufrichten
function T.vor(d, dt)
    -- Langsamer Flug und Steigen brauchen Schläge, im schnellen Flug trägt der Fahrtwind
    local halt = d.modus == "halt"
    local not_ = if halt then 0 else clamp((19 - d.v) / 9, 0, 1)
    -- Wer steigt, schlägt: gleitend gewinnen zehn Tonnen keine Höhe
    local steigt = if halt or not d.kurs then 0 else clamp(d.kurs.y * 7, 0, 0.95)
    local will = d.schlagen or math.max(d.kraft * 1.25, not_, d.bremst * 0.9, d.auf * 0.9, steigt)
    if not d.schlagen and not halt and will < 0.62 then
        -- Zwei, drei Schläge, dann gleiten
        d.gleit -= dt
        if d.gleit <= 0 then
            d.gleitet = not d.gleitet
            d.gleit = if d.gleitet then rand(1.3, 2.8) else rand(2.2, 3.4)
            if not d.gleitet then d.takt = math.floor(d.takt) + AB end
        end
        will = if d.gleitet then 0 else math.max(will, 0.45)
    elseif d.gleitet then
        d.gleitet = false
        d.gleit = rand(2, 3.4)
        d.takt = floor(d.takt) + AB
    end
    if halt and not d.schlagen then will = 0 end
    if d.stuerzen > 0.3 then will = 0 end
    d.will = damp(d.will, will, if will > d.will then 5 else 2.4, dt)
    local vorher = d.takt
    d.takt += lerp(0.66, 0.92, d.will) * dt
    d.phase = (d.takt - AB / 2) * tau + pi / 2 - 0.9
    -- Beginn des Abschlags: Ton, Druckwelle auf dem Boden
    if d.will > 0.2 and floor(vorher - 0.06) ~= floor(d.takt - 0.06) and not d.still then
        local p = d.p and d.p[9]
        if p then
            local l = mag(p - cam.pos)
            if l < 220 then
                audio:play(
                    "drache_fluegel",
                    { pos = p, vol = 0.35 + 0.65 * d.will, pitch = rand(0.92, 1.05), range = 190 }
                )
            end
            if l < 40 then flug.beben(0.30 * d.will * (1 - l / 40)) end
            d.druck = d.will
        end
    end
    if halt then
        d.auf = damp(d.auf, 0, 2.6, dt)
    elseif not d.fest_auf then
        d.auf = damp(d.auf, clamp((14 - d.v) / 7, 0, 1) * 0.8 + d.bremst * 0.35, 1.6, dt)
    end
end

-- Der Leib steigt mit dem Abschlag und sackt im Aufschlag, der Kopf bleibt ruhiger, der Schwanz kommt später
function T.welle(d, x)
    local t = d.takt - math.max(x - 0.3, 0) * 0.42
    local a = 0.62 * d.will * (0.22 + 0.78 * smooth(x * 3.4)) * (1 + 0.5 * smooth((x - 0.45) * 2))
    local wh = -sin((t - 0.03) * tau) * a
    -- Aufgerichtet: vorn hoch, hinten tief, um die Schultern gedreht
    if d.auf > 0.01 then
        wh += d.auf * (if x < 0.30 then (0.30 - x) * 9.5 else -(x - 0.30) * 10 * (1 - 0.35 * x))
    end
    return wh + 0.10 * rau(d, d.uhr * 0.8 - x * 2, 5) * x,
        (0.16 * sin(d.uhr * 0.9 - x * 3.2 + d.saat) + 0.12 * rau(d, d.uhr * 0.7 - x * 2.4, 8)) * x * x * (2.2 + d.will)
end

return T
