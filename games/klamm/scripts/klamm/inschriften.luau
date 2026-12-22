-- Die Klamm, Inschriften am Weg: herantreten, lesen, weglegen.
local P = require("klamm/stand")
local A = require("anzeige")
local O = P.O
local I = {}
local lesen, naechste = nil, nil

function I.tick()
    local h = P.h
    naechste = nil
    if P.phase ~= "spiel" then return end
    for i, q in O.inschrift do
        local p = v3(q.ort[1], h.e.pos.y, q.ort[2])
        if dist(p, h.e.pos) < 2.3 then naechste = q end
    end
    P.naechste, P.liest, P.steine = naechste, lesen ~= nil, O.inschrift
    if naechste and input:pressed("use") and not lesen then
        input:consume("use")
        lesen = { q = naechste, t = 0 }
        audio:play("quest", { vol = 0.5 })
        h.e:look(v3(naechste.ort[1], h.e.pos.y + 1, naechste.ort[2]))
    elseif
        lesen
        and (lesen.t > 0.6 and (input:pressed("use") or input:pressed("dodge") or input:pressed("attack")) or dist(
            v3(lesen.q.ort[1], 0, lesen.q.ort[2]),
            h.e.pos
        ) > 3.6)
        and not lesen.zu
    then
        lesen.zu = lesen.t
        h.e:look(nil)
    end
    if lesen then
        lesen.t += time.real_dt
        if lesen.zu and lesen.t - lesen.zu > 0.5 then lesen = nil end
    end
end

function I.draw()
    if lesen then
        local a = clamp(lesen.t / 0.6, 0, 1) * (if lesen.zu then clamp(1 - (lesen.t - lesen.zu) / 0.5, 0, 1) else 1)
        local y = 700
        ui:gradient(0, y - 190, ui.width, 190, { 0, 0, 0, 0 }, { 0, 0, 0, 0.72 * a }, true)
        ui:rect(0, y, ui.width, 1080 - y, { 0, 0, 0, 0.72 * a })
        ui:rect(ui.width / 2 - 34, y - 34, 68, 1.5, { 0.86, 0.72, 0.46, 0.7 * a })
        for i, z in lesen.q.text do
            local b = a * clamp((lesen.t - 0.25 - i * 0.55) / 0.8, 0, 1)
            ui:text(
                ui.width / 2,
                y + 28 + (i - 1) * 54,
                z,
                { size = 34, color = { 0.93, 0.91, 0.85, b }, align = 0.5, spacing = 2.2, shadow = 0.8 }
            )
        end
    elseif naechste and not A.sperre then
        local x, y, da =
            ui:project(v3(naechste.ort[1], world:ground(naechste.ort[1], naechste.ort[2]) + 1.5, naechste.ort[2]))
        if da then
            local b = A.taste(x - 40, y, "use", 0.95)
            ui:text(x - 40 + b + 12, y, "Lesen", { size = 21, color = { 0.93, 0.92, 0.88, 0.95 }, shadow = 0.8 })
        end
    end
end

-- Wird gerade gelesen? Dann steht der Held still
function I.offen() return lesen ~= nil and not lesen.zu end

return I
