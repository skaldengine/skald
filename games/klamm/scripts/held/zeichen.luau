-- Held, Zeichen aus den Clips: was bei welchem Zeichen geschieht. TUN[zeichen] = f(h)
local WERTE = require("held/basis").WERTE
local wirkung = require("wirkung")
local TUN = {}

function TUN.an(h)
    local e = h.e
    local a = h.act
    if a and a.schaden then
        h.f:scharf(a)
        wirkung.spur(
            e,
            if a.konter
                then { 5, 3.6, 1.6, 0.9 }
                elseif h.zustand == "schwer" then { 2.4, 2.2, 1.9, 0.8 }
                else { 1.1, 1.15, 1.25, 0.5 },
            if h.zustand == "schwer" then 0.24 else 0.15,
            0.4
        )
        wirkung.klang(if a.stark then "hieb_schwer" else "hieb", e.pos, { vol = 0.8 })
        if a.stark or rand() < 0.35 then wirkung.klang("held_laut", e.pos, { vol = 0.6 }) end
    end
end

function TUN.aus(h)
    local e = h.e
    wirkung.spur_aus(e)
end

function TUN.weg(h) h.weg = true end

function TUN.frei(h)
    h.frei = true
    h.kette_t = 0
end

function TUN.drehen_aus(h) h.drehrate = 0 end

function TUN.wisch(h)
    local e = h.e
    wirkung.klang("ausweichen", e.pos, { vol = 0.7 })
    wirkung.staub(e.pos, 6, 0.16, 1.2)
end

function TUN.rolle(h)
    local e = h.e
    wirkung.staub(e.pos, 4, 0.13, 1)
end

function TUN.bereit(h) h.bereit = true end

-- Aufladen: erste und zweite Stufe
local function geladen(h, stufe)
    local e = h.e
    h.stufe = stufe
    local a, b = e:blade()
    wirkung.licht(b, { 1, 0.85, 0.6 }, 30 * h.stufe, 0.3, 7)
    wirkung.klang("ruestung", e.pos, { pitch = 0.8 + 0.3 * h.stufe })
    fx:burst {
        kind = "sparks",
        pos = b,
        count = 10 * h.stufe,
        spread = 1.6,
        vel = UP,
        size = 0.008,
        life = 0.4,
        gravity = 3,
        color = { 6, 4.6, 2.6, 1 },
    }
end

function TUN.stufe1(h) geladen(h, 1) end
function TUN.stufe2(h) geladen(h, 2) end

function TUN.aufschlag(h)
    if not h.act then return end
    local e = h.e
    local _, b = e:blade()
    local p = v3(b.x, world:ground(b.x, b.z), b.z)
    wirkung.funken(p + UP * 0.05, UP, 24)
    wirkung.staub(p, 7, 0.18)
    wirkung.steine(p, 7, 3.5)
    wirkung.beben(0.3)
    wirkung.klang("klinge_fels", p, { vol = 0.7 })
    if h.clip == "schwer_voll" then
        wirkung.zeichen("riss", p, rand(0, 360), 0.8, 3, { glut = 0 })
        wirkung.beben(0.35)
    end
end

function TUN.schluck(h)
    local e = h.e
    h.flaschen -= 1
    wirkung.klang("heilen", e.pos)
    emit("geheilt", { h = h })
    local rest, d = WERTE.heilung.menge, WERTE.heilung.dauer
    go(function()
        local t = 0
        while t < d and not h.f:tot() do
            local s = math.min(time.dt, d - t)
            t += s
            h.f:heilen(rest * s / d)
            wait(0)
        end
    end)
    fx:burst {
        kind = "cinders",
        pos = e.pos + UP * 0.9,
        count = 26,
        area = v3(0.35, 0.6, 0.35),
        vel = UP * 1.1,
        spread = 0.5,
        size = 0.012,
        life = 1.3,
        color = { 6, 4.4, 2, 1 },
    }
    wirkung.licht(e.pos + UP * 1.2, { 1, 0.8, 0.5 }, 26, 0.9, 6)
end

function TUN.aufprall(h)
    local e = h.e
    wirkung.staub(e.pos, 14, 0.24, 2)
    wirkung.klang("ruestung", e.pos, { vol = 1 })
    wirkung.beben(0.4)
end

function TUN.knie(h)
    local e = h.e
    wirkung.klang("ruestung", e.pos)
    wirkung.staub(e.pos, 6, 0.14)
end

local H = {}
function H:zeichen(n)
    if TUN[n] then TUN[n](self) end
end

return H
