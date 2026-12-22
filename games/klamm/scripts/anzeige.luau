-- Anzeige im Kampf. Schmal, still, nur da, wenn sie gebraucht wird. Die Teile liegen im Ordner anzeige/.
--   anzeige.update(dt, held); anzeige.draw(held, boss); anzeige.hinweis("attack", "Angriff"); anzeige.meldung(…)
--   anzeige.name(oben, unten); anzeige.draw_titel(…); anzeige.draw_pause(…)
local A = require("anzeige/stand")
require("anzeige/tasten")
require("anzeige/menue")
local werte, meldung = require("anzeige/werte"), require("anzeige/meldung")

-- Schaden am Boss sammelt sich, solange die Treffer schnell genug folgen
function A.schaden(n)
    if A.zahl_t > 1.9 then A.zahl = 0 end
    A.zahl += n
    A.zahl_t = 0
    A.stoss = 1
end

function A.update(dt, h, im_kampf)
    local r = time.real_dt
    A.t += r
    A.zahl_t += dt
    A.stoss = math.max(0, (A.stoss or 0) - r * 5)
    if A.melde then
        A.melde.t += r
        if A.melde.t > A.melde.d then A.melde = nil end
    end
    if A.tipp then
        A.tipp.t += r
        if A.tipp.t > A.tipp.d then A.tipp = nil end
    end
    -- Werte des Helden zeigen sich im Kampf oder wenn etwas fehlt
    local voll = h.f.leben >= h.f.max and h.ausdauer >= h.max_ausdauer - 1
    A.held_an = damp(A.held_an, if A.sperre then 0 elseif im_kampf or not voll then 1 else 0, 5, r)
    A.boss_an = damp(A.boss_an, if A.boss_zeigen and not A.sperre then 1 else 0, 3.5, r)
    -- Ziffern und Balken laufen weich
    A.aus_ist = damp(A.aus_ist or 1, h.ausdauer / h.max_ausdauer, 18, r)
    A.fok_ist = damp(A.fok_ist or 0, h.fokus / h.max_fokus, 9, r)
end

function A.draw(h, b, anvisiert)
    werte.held(h, A.held_an)
    if b then
        werte.gegner(b, A.boss_an)
        if anvisiert and not A.sperre then
            werte.marke(b, 1)
            if b.f.offen and dist(h.e.pos, b.e.pos) < 5.5 and h.zustand ~= "vollstrecken" then
                local x, y, da = ui:project(b.e:bone("chest") + UP * 0.9)
                if da then A.taste(x - 26, y, "attack", 0.6 + 0.4 * math.sin(A.t * 7) ^ 2) end
            end
        end
    end
    meldung.draw()
end

return A
