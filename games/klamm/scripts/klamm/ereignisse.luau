-- Die Klamm, was unterwegs geschieht. Wo und womit, steht in werte/klamm.toml unter [[ereignis]].
local P = require("klamm/stand")
local A = require("anzeige")
local himmel = require("himmel")
local O, vek = P.O, P.vek
local E, TUN = {}, {}

function TUN.scheuche(o) himmel.scheuche(vek(o.ort), vek(o.richtung), o.zahl or 14) end
function TUN.hinweis(o) A.hinweis(o.taste, tr(o.text), o.dauer) end

TUN.vorbei = require("klamm/vorbei")

function TUN.sturz(o)
    local w = {}
    for i, p in o.durch do
        w[i] = vek(p)
    end
    local hin = {}
    for i, p in o.hinaus do
        hin[i] = vek(p)
    end
    himmel.regie { was = "sturz", art = o.art, von = vek(o.von), durch = w, tief = vek(o.tief), hinaus = hin, v = o.v }
end

function TUN.kampf(o) himmel.regie { was = "kampf", ort = vek(o.ort), radius = o.radius, dauer = o.dauer } end

function TUN.landung(o)
    himmel.regie { was = "landung", ort = vek(o.ort), richtung = vek(o.richtung), blick = P.h.e, dauer = o.dauer }
end

function TUN.musik(o) play_music(o.name, o.vol, o.weich) end

-- Wetterlagen nacheinander
function TUN.wetter(o)
    for _, w in o.folge do
        world.weather:set(w[1], w[2])
        wait(w[2] + w[3])
    end
end

TUN.beben = require("gang/beben")

-- Jeden Tick: was am Weg liegt, geschieht einmal
function E.tick()
    for i, e in O.ereignis do
        if not P.getan[i] and P.s.s >= e.bei then
            P.getan[i] = true
            if e.nur_neu ~= true or not P.weiter then go(TUN[e.was], e) end
        end
    end
end

-- Ein Ereignis von Hand, zum Prüfen
function E.tu(e) go(TUN[e.was], e) end

return E
