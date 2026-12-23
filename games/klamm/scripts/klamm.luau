-- Die Klamm: der Weg vom Taleingang am Fluss entlang, am Standbild vorbei, durch den Wasserfall in den Berg. Teile in
-- klamm/. Was wo geschieht, steht in werte/klamm.toml. film() zeigt statt des Spiels den Flug mit dem Wanderer
-- (wanderung.luau).
local P = require("klamm/stand")
local kern, W, K, A, held = require("kern"), require("wirkung"), require("kamera"), require("anzeige"), require("held")
local strecke, himmel, flug, wanderung =
    require("strecke"), require("himmel"), require("drachenflug"), require("wanderung")
local O, vek = P.O, P.vek
local klaenge, ereignisse = require("klamm/klang"), require("klamm/ereignisse")
local inschriften, vorhang = require("klamm/inschriften"), require("klamm/vorhang")
local fuehren, menue = require("klamm/blick"), require("klamm/menue")
local klettern = require("klamm/klettern")
local gang = require("gang")
local h, s, film
A.TASTE.gehen = { "W A S D", "Stick links" }

local function anfang()
    h = held.neu(world:find("held"))
    s = strecke.neu("werte/weg", h.e, { von = O.von, rand = 0.3 })
    P.h, P.s = h, s
    gang.start(s, "klamm")
    klettern.start()
    held.WERTE.tempo.laufen = O.tempo -- hier drängt nichts
    flug.wirkung = 1 -- in der Höhle ist sie aus
    K.grenze, K.abstand = 1e6, 4.7
    kern.radius = 1e6
    himmel.start { gipfel = {}, voegel = O.himmel.voegel, schwarm = { vek(O.himmel.schwarm), O.himmel.weite, 9 } }
    for _, g in O.himmel.gipfel do
        himmel.fern { vek(g), g[4], art = g.art or (if g[5] == 1 then "lindwurm" else "drache") }
    end
    h.e:teleport(s:ort(O.anfang), yaw_to(s:ort(O.anfang), s:ort(O.anfang + 4)))
end

-- Gleich an eine Stelle, zum Prüfen: hin(60) stellt den Helden 60 m hinter den Anfang
function hin(m, still)
    P.weiter = true
    for i, e in O.ereignis do
        P.getan[i] = e.bei <= m
    end
    A.sperre = nil
    klettern.weg()
    if not still then h:neu(s:ort(m), 0) end
    h.e:teleport(s:ort(m), yaw_to(s:ort(m), s:ort(m + 2)))
    s:suche(true)
    K.hinter(h.e, h.e.yaw)
    world.fade = 1
    P.setze("spiel")
end

function tu(e) ereignisse.tu(e) end
function spiel() return P end

-- Der Flug mit dem Wanderer statt des Spiels
_G.film = function()
    film = true
    A.sperre = true
    for _, n in { "held", "held_waffe" } do
        local e = world:find(n)
        if e then e.visible = false end
    end
    if h then h.e.solid = false end
    himmel.ende()
    go(wanderung.start)
end

function start()
    world.fade = 0
    if store.standbild then
        film = true
        wanderung.start(true)
        return
    end
    anfang()
    if film then return end
    if store.klamm and store.klamm.ort == "strecke" then
        hin(store.klamm.s)
        return
    end
    P.setze("titel")
    play_music("musik_titel", 0.6, 2)
    fade_to(1, 1.8)
end

function tick(dt)
    if film then
        wanderung.tick(dt)
        return
    end
    if not h then return end
    local r = time.real_dt
    P.t += r
    if input:pressed("pause") and P.phase == "spiel" then menue.pausieren(not P.pause) end
    if P.pause then
        time.scale = 0
        return
    end
    himmel.laub = 1 - P.innen
    himmel.tick(dt)
    klaenge()
    W.update(dt)
    A.update(dt, h, false)
    if P.phase == "titel" then
        menue.titelblick()
        return
    end
    h.gesperrt = P.phase ~= "spiel" or inschriften.offen()
    if not klettern.lenken(dt) then h:lenken(dt, nil) end
    kern.update(dt)
    if not klettern.halte() then s:halte() end
    vorhang(dt)
    gang.update(dt)
    if P.phase == "spiel" then
        if gang.hinueber(h) then P.setze("schluss") end
        ereignisse.tick()
        inschriften.tick()
        klettern.hinweise()
    end
    -- Wer steht, sieht sich nach dem Drachen um
    if not K.gelenkt() then
        fuehren(r)
        klettern.kamera(dt)
        K.folge(h, nil, dt)
        klettern.ueber_wasser()
    end
end

function draw()
    if film then
        wanderung.draw()
        return
    end
    if not h then return end
    if P.phase == "titel" then
        menue.titel()
        return
    end
    A.draw(h, nil, false)
    A.draw_name()
    inschriften.draw()
    klettern.draw()
    if P.pause then menue.pause() end
end
