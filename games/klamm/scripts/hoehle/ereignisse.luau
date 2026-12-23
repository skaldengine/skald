-- Die Höhle, was unterwegs geschieht: Hinweise, Beben, der Tempel erwacht. Wo, steht in werte/hoehle.toml.
local P = require("hoehle/stand")
local ort = require("hoehle_licht")
local K, A, story = require("kamera"), require("anzeige"), require("skald/story")
local kamera = require("skald/camera")
local O = P.O

local TUN = {}

function TUN.hinweis(o) A.hinweis(o.taste, tr(o.text), o.dauer) end

TUN.beben = require("gang/beben")

-- Der Held geht noch ein Stück weiter und bleibt im Tor stehen
local function tritt_ein(h)
    local t = 0
    while t < 2.0 and h.e.pos.z > O.schwelle do
        t += wait(0)
        h.e.vel = P.s:richtung(P.s.s) * 1.9 * (1 - smooth(clamp((t - 1.2) / 0.8, 0, 1)))
    end
    h.e.vel = v3()
end

-- Der Tempel erwacht: Schale um Schale fängt Feuer. Die Kamera löst sich vom Helden, zieht durch die Halle und kehrt
-- zurück, alles in einem Zug. Wer angreift oder benutzt, kürzt ab. Beim zweiten Mal nur ein Aufblick
local function erwachen()
    local h = P.h
    P.gesehen = true
    store.klamm = { ort = "hoehle", tor = true }
    A.sperre = true
    h:szene(true)
    play_music(nil, 0, 2)
    go(tritt_ein, h)
    go(function()
        wait(1.4)
        ort.entzuenden(if store.blick then 0.5 else 1.05)
        play_music("musik_hoehle", 0.6, 2)
    end)
    go(function()
        wait_real(0.6)
        while story.active do
            if input:pressed("attack") or input:pressed("use") then kamera.skip = true end
            wait_real(0)
        end
    end)
    story.play(if store.blick then "hoehle_blick_kurz" else "hoehle_blick")
    store.blick = true
    h:szene(false)
    K.dahinter(h.e, h.e.yaw, 2.2)
    A.sperre = nil
    A.name(tr("titel.tempel"), tr("titel.tief"), 4.6)
    emit("tempel_erwacht", {})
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
