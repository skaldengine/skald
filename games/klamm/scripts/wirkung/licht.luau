-- Wirkung, Licht: acht kurze Lampen im Wechsel und das Führungslicht an der Kamera.
local W = require("wirkung/stand")
local norm, mag = vector.normalize, vector.magnitude
local L = {}

local lampen, naechste = {}, 1

function W.licht(p, farbe, kraft, dauer, reich)
    local i = naechste
    naechste = naechste % 8 + 1
    if lampen[i] and lampen[i].e.alive then lampen[i].e:remove() end
    lampen[i] = {
        e = world:spawn {
            name = "lampe" .. i,
            pos = p,
            light = { pos = { 0, 0, 0 }, color = farbe, power = kraft, range = reich or 16, radius = 0.25 },
        },
        k = kraft,
        t = 0,
        d = dauer,
    }
    return lampen[i]
end

-- Führungslicht: hebt Held und Orun aus dem Dunkel, ohne die Höhle aufzuhellen. Hängt an der Kamera, damit die Kante
-- immer steht
W.FUEHRUNG = {
    orun = { farbe = { 0.88, 0.95, 1.0 }, kraft = 62, reich = 11, weich = 1.6 },
    kante = { farbe = { 0.62, 0.90, 1.0 }, kraft = 34, reich = 9, weich = 2.2 },
    held = { farbe = { 1.0, 0.86, 0.66 }, kraft = 8, reich = 5, weich = 0.8 },
}

local fl = {}

local function lampe(k, p, an)
    local w = W.FUEHRUNG[k]
    if not fl[k] or not fl[k].alive then
        fl[k] = world:spawn {
            name = "fuehrung_" .. k,
            pos = p,
            light = { pos = { 0, 0, 0 }, color = w.farbe, power = 0, range = w.reich, radius = w.weich },
        }
    end
    fl[k].pos = p
    fl[k].power = w.kraft * an
end

function W.fuehrung(h, o, an)
    local c = norm(flat(cam.pos - o.pos) + v3(0, 0, 1e-3))
    local q = v3(-c.z, 0, c.x)
    local g = o.scale
    lampe("orun", o.pos + c * (1.7 * g) + q * (1.3 * g) + UP * (2.5 * g), if o.visible then an else 0)
    lampe("kante", o.pos - c * (1.4 * g) - q * (0.7 * g) + UP * (2.9 * g), if o.visible then an else 0)
    local d = norm(flat(cam.pos - h.pos) + v3(0, 0, 1e-3))
    -- Im Gang geht er im Licht der Kerzen, das eigene beginnt erst am Tor
    local tor = 1 - smooth(clamp((mag(flat(h.pos)) - 26) / 12, 0, 1))
    lampe("held", h.pos - d * 0.9 + v3(-d.z, 0, d.x) * 1.3 + UP * 2.7, an * tor)
end

-- Die kurzen Lampen verlöschen
function L.update(dt)
    for i, l in lampen do
        if not l.e.alive then
            lampen[i] = nil
            continue
        end
        l.t += dt
        local q = l.t / l.d
        if q >= 1 then
            l.e:remove()
            lampen[i] = nil
        else
            l.e.power = l.k * (1 - q) ^ 1.8
        end
    end
end

return L
