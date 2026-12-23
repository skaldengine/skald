-- Die Höhle: durch den Gang zum Tor, in den Tempel, zu Orun. Teile in hoehle/. Der Kampf selbst steht in ablauf.luau.
-- Wer aus der Klamm herüberläuft, merkt nichts davon (world.arrival, gang/uebergabe.luau). Wer hier beginnt,
-- blendet auf.
local P = require("hoehle/stand")
local ablauf, ort, strecke = require("ablauf"), require("hoehle_licht"), require("strecke")
local kern, K, held, story = require("kern"), require("kamera"), require("held"), require("skald/story")
local O = P.O
local klaenge, ereignisse = require("hoehle/klang"), require("hoehle/ereignisse")
local am_kampf, schluss = require("hoehle/kampf"), require("hoehle/schluss")
local fuehren, save = require("hoehle/blick"), require("skald/save")
local gang, geschichte = require("gang"), require("geschichte")
local h, s

function start()
    local herueber = world.arrival ~= nil
    if not herueber then world.fade = 0 end
    local tor = store.klamm and store.klamm.tor or (store.kampf and store.kampf.gesehen)
    held.WERTE.tempo.laufen = O.tempo
    s = strecke.neu("werte/stollen", world:find("held"), { von = gang.T.mass.hoehle + gang.T.zurueck, rand = 0.3 })
    P.gesehen = tor
    P.s = s
    P.opt.ankunft = herueber
    if tor and not herueber then
        P.opt.eingang, P.opt.eingang_yaw = v3(0, 0, 19), 0
    else
        P.opt.eingang, P.opt.eingang_yaw = s:ort(O.anfang), yaw_to(s:ort(O.anfang), s:ort(O.anfang + 4))
    end
    P.opt.held, P.opt.orun, P.opt.titel, P.opt.sieg = "held", "orun", false, function() go(schluss.start) end
    ort.start()
    if not tor then ort.dunkel() end
    ort.puls(0.2, 0.4)
    am_kampf()
    ablauf.start(P.opt)
    h = ablauf.h
    P.h = h
    if herueber then gang.ankommen(h) end
    s:suche(true)
    geschichte.start("hoehle", h)
    save.auto()
    gang.start(s, "hoehle")
    gang.frei.exposure = O.hell
    -- Wo der Held gehen darf
    local kreis = kern.halten
    kern.halten = function(e, r)
        if e == h.e and ablauf.phase ~= "kampf" and P.im_stollen(e.pos) then
            s:halte()
        else
            kreis(e, r or (if ablauf.phase == "kampf" then nil else 20))
        end
    end
    if not herueber then
        go(function()
            wait(0.1)
            fade_to(1, 1.6)
        end)
    end
end

-- Zum Prüfen: hin(40) = Meter im Stollen, abschnitt(1 … 4) = Teil des Kampfes
function hin(m)
    P.gesehen = s:ort(m).z < O.tor
    if P.gesehen then go(ort.entzuenden, 0) end
    for i, e in O.ereignis do
        P.getan[i] = e.bei <= m
    end
    h.e:teleport(s:ort(m), yaw_to(s:ort(m), s:ort(m + 2)))
    s:suche(true)
    K.hinter(h.e, h.e.yaw)
    world.fade = 1
end

function abschnitt(n)
    P.opt.eingang, P.opt.eingang_yaw = v3(0, 0, 19), 0
    P.gesehen = true
    ablauf.springe(n)
    s:suche(true)
end

function licht(n, ...) go(ort[n], ...) end
function hoehle() return P end
function ende() go(schluss.start) end

function tick(dt)
    if not h then return end
    P.t += dt
    local drin = P.im_stollen(h.e.pos)
    K.grenze = if ablauf.phase == "kampf" then 19.2 else 1e6
    if P.ort ~= "ende" then
        K.abstand = lerp(4.9, 2.9, clamp((h.e.pos.z - 27) / 8, 0, 1))
        K.seite = lerp(0.42, 0.26, clamp((h.e.pos.z - 27) / 8, 0, 1))
    end
    h.gesperrt = geschichte.ruht()
    ablauf.tick(dt)
    if ablauf.pause then geschichte.still() else geschichte.tick(time.real_dt) end
    ort.update(dt)
    klaenge()
    local dunst = if ablauf.phase == "eingang" then O.dunst[1] else O.dunst[2]
    gang.frei.fog = damp(gang.frei.fog, dunst, 0.8, dt)
    gang.update(dt)
    if gang.k == 0 then world.env.fog = gang.frei.fog end
    if ablauf.phase == "eingang" and drin and not story.active and not ablauf.pause then
        ereignisse()
        fuehren(time.real_dt)
    end
end

function draw()
    if not h then return end
    ablauf.draw()
    geschichte.draw()
    if P.ort == "ende" then schluss.draw() end
end
