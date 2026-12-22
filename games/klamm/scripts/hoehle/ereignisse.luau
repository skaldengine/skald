-- Die Höhle, was unterwegs geschieht: Hinweise, Beben, der Tempel erwacht. Wo, steht in werte/hoehle.toml.
local P = require("hoehle/stand")
local ort = require("hoehle_licht")
local K, A, story = require("kamera"), require("anzeige"), require("skald/story")
local O = P.O

local TUN = {}

function TUN.hinweis(o) A.hinweis(o.taste, o.text, o.dauer) end

function TUN.beben(o)
    local h = P.h
    audio:play(o.klang, { pos = v3(0, 8, 10), vol = 0.9, pitch = 0.6, range = 220 })
    wait(0.35)
    ort.puls(1, 0.5)
    cam:shake(o.staerke)
    audio:play("stein_faellt", { pos = h.e.pos + dir_of(h.e.yaw) * 5 + UP * 2, vol = 0.6, range = 30 })
    -- Staub und kleine Steine lösen sich von der Decke
    for _ = 1, 16 do
        local q = h.e.pos + dir_of(h.e.yaw + rand(-50, 50)) * rand(1.5, 9) + UP * 3.6
        fx:burst {
            kind = "staub",
            pos = q,
            count = 4,
            area = v3(0.8, 0.2, 0.8),
            vel = UP * -1.2,
            spread = 0.4,
            size = 0.25,
            grow = 3,
            life = 2.4,
            drag = 0.6,
            gravity = 0.4,
            color = { 0.4, 0.42, 0.42, 0.16 },
        }
        fx:burst {
            kind = "brocken",
            pos = q,
            count = 4,
            area = v3(0.6, 0.1, 0.6),
            spread = 0.5,
            size = 0.02,
            life = 1.6,
            gravity = 9.8,
            color = { 0.2, 0.21, 0.21, 1 },
        }
        wait(rand(0.03, 0.12))
    end
    wait(2.5)
    ort.puls(0.2, 0.4)
end

-- Der Tempel erwacht: Schale um Schale fängt Feuer, während die Kamera durch die Halle zieht
local function erwachen()
    local h, s = P.h, P.s
    P.gesehen = true
    store.klamm = { ort = "hoehle", tor = true }
    A.sperre = true
    h:szene(true)
    play_music(nil, 0, 2)
    go(function()
        wait(1.6)
        ort.entzuenden(1.05)
        play_music("musik_hoehle", 0.6, 2)
    end)
    story.play("hoehle_blick")
    h:szene(false)
    h.e:teleport(s:ort(s.L[#s.L] - 16.2, 0), 0)
    s:suche(true)
    K.hinter(h.e, 0)
    A.sperre = nil
    A.name("Tempel der Quelle", "Tief unter der Klamm", 4.6)
end

local function ereignisse()
    for i, e in O.ereignis do
        if not P.getan[i] and P.s.s >= e.bei then
            P.getan[i] = true
            go(TUN[e.was], e)
        end
    end
    if not P.gesehen and P.h.e.pos.z < O.tor then go(erwachen) end
end

return ereignisse
