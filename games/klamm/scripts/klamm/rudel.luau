-- Die Klamm, das Rudel: Wölfe lagern vor den Steinen neben dem Weg. Sie heulen von fern, stehen auf, wenn jemand
-- vorbeikommt, und knurren. Wer ihnen zu nahe tritt oder zuschlägt, hat sie am Hals. Zahlen in werte/rudel.toml.
--   rudel.start(); rudel.tick(dt); rudel.ziel() = Kämpfer für held:lenken(); rudel.kampf = wird gekämpft?
local P = require("klamm/stand")
local kern, W, K, A = require("kern"), require("wirkung"), require("kamera"), require("anzeige")
local beast, pack, wolf = require("skald/beast"), require("skald/pack"), require("klamm/wolf")
local strecke = require("strecke")
local R = data("werte/rudel")
local LAGER = v3(R.lager[1], 0, R.lager[2])
local M = { kampf = false, z = "ruhe", bisse = 0, gefallen = 0, gewonnen = false }
local rudel, erfasst, knurr, fort = nil, nil, 0, 0
P.rudel = M

local function stimme(name, e, vol, weit)
    W.klang("vierbeiner_" .. name, e:bone("head"), { vol = vol, range = weit, pitch = 1.04 - 0.08 * (e.scale - 1) })
end

-- Wohin ein Wolf im Kampf darf: nicht in den Bach und nicht in die Wand, auf der Flucht den Weg entlang
local function platz(to, w)
    if rudel.mood == "roam" then return to end
    local s = w.weg
    s:suche()
    if rudel.mood ~= "flee" then return s:innen(to, -R.rand) end
    w.hin = w.hin or (if s.s > P.s.s then 1 else -1)
    return s:ort(clamp(s.s + w.hin * 5, 20, 120), 0)
end

local function lagern()
    for i, w in rudel.all do
        if not w.f:dead() then
            w.still = math.huge
            w.e:look(nil)
            w.e:play(R.ruhe[i], { fade = 0.8, hold = true })
        end
    end
end

-- Alle wieder an ihren Platz, gesund und müde
function M.aufstellen()
    M.kampf, M.z, erfasst = false, "ruhe", nil
    rudel:hunt(nil)
    for _, w in rudel.all do
        local e, k = w.e, w.f.k
        e:teleport(w.ort, w.yaw)
        e.visible, e.solid, e.hurtable = true, true, true
        k.leben, k.gezeigt, w.hin, w.sing = k.max, k.max, nil, nil
        w.f:frei()
        w.weg:suche(true)
    end
    lagern()
end

function M.start()
    local tiere = {}
    for i, n in R.namen do
        tiere[i] = wolf.neu(world:find(n), { leben = R.leben[i], haltung = R.haltung[i] })
    end
    pack.clear()
    local o = table.clone(R.rudel)
    o.home, o.keep = LAGER, platz
    rudel = pack.new(tiere, o)
    M.all = rudel.all
    for _, w in rudel.all do
        w.ort, w.yaw, w.weg = w.e.pos, w.e.yaw, strecke.neu("werte/weg", w.e, {})
    end
    lagern()
end

local function aufwachen()
    M.z, knurr = "wach", 0.6
    for i, w in rudel.all do
        go(function()
            wait((i - 1) * 0.35)
            if w.f:dead() or M.z == "ruhe" then return end
            if M.z == "wach" then w.e:stop(0.55) end
            w.e:look(P.h.e)
        end)
    end
end

local function angreifen()
    M.z, M.kampf, fort = "kampf", true, 0
    P.h.im_kampf = true
    for _, w in rudel.all do
        w.still = nil
        w.e:stop(0.3)
    end
    rudel:hunt(P.h.e)
    stimme("knurren", rudel.all[1].e, 1)
    play_music("musik_orun_trommeln", 0.55, 0.8)
end

local function aufhoeren()
    M.kampf, erfasst = false, nil
    P.h.im_kampf = false
    K.weite = 0
    play_music("musik_klamm", 0.5, 4)
end

-- Der Held fällt. Sie heulen, er steht weiter vorn am Weg wieder auf
local function tod()
    P.setze("tod")
    aufhoeren()
    rudel:hunt(nil)
    rudel:sing()
    W.zeitlupe(0.35, 0.5, 0.6)
    wait_real(1.2)
    A.meldung(tr("meldung.gefallen"), nil, 3.4, { 0.66, 0.16, 0.12 })
    wait_real(3)
    fade_to(0, 0.5)
    local h, s = P.h, P.s
    M.aufstellen()
    h:neu(s:ort(R.zurueck), 0)
    h.e:teleport(s:ort(R.zurueck), yaw_to(s:ort(R.zurueck), s:ort(R.zurueck + 3)))
    s:suche(true)
    K.hinter(h.e, h.e.yaw)
    P.setze("spiel")
    fade_to(1, 0.6)
end

local function sieg()
    M.gewonnen, M.z = true, "aus"
    aufhoeren()
    W.klang("sieg", nil, { vol = 0.6 })
    A.meldung(tr("meldung.rudel"), nil, 3.6)
end

local function kaempfen(dt, d)
    local da = 0
    for _, w in rudel.all do
        if w.f:dead() then continue end
        -- Wer flieht und außer Sicht ist, kommt nicht wieder
        if rudel.mood == "flee" and dist(w.e.pos, P.h.e.pos) > 16 then
            w.e.visible, w.e.solid, w.e.hurtable = false, false, false
            w.f.k.leben = 0
        else
            da += 1
        end
    end
    if rudel.mood == "flee" then
        P.h.im_kampf = false
        erfasst = nil
        if da == 0 then sieg() end
        return
    end
    K.weite = 0.8
    fort = if d > R.lassen then fort + dt else 0
    if fort > 1.5 then
        aufhoeren()
        rudel:hunt(nil)
        M.z = "wach"
    end
end

function M.tick(dt)
    if not rudel or M.z == "aus" then return end
    local h = P.h
    local d = dist(h.e.pos, LAGER)
    if M.z == "ruhe" then
        if not M.gerufen and P.s.s > R.heulen and P.phase == "spiel" then
            M.gerufen = true
            rudel.all[1].sing = 0.01
        end
        if d < R.wach then aufwachen() end
    elseif M.z == "wach" then
        knurr -= dt
        for _, w in rudel.all do
            if w.still and not w.f:dead() then beast.face(w, h.e.pos, dt) end
        end
        if knurr < 0 and d < R.wach then
            local w = rudel.all[1 + math.floor(rand(0, #rudel.all - 0.01))]
            knurr = rand(2.2, 4.5)
            if not w.f:dead() then
                w.e:play("growl", { fade = 0.25 })
                stimme("knurren", w.e, 0.8)
            end
        end
        if d < R.angriff and P.phase == "spiel" then angreifen() end
        if d > R.schlaf then
            M.z = "ruhe"
            if dist(rudel.all[1].e.pos, LAGER) < 3 then lagern() end
        end
    elseif M.z == "kampf" then
        kaempfen(dt, d)
    end
    if d < 70 then rudel:update(dt) end
end

-- Wen meint der Held? Den Nächsten in der Richtung, in die er will. Ein wenig bleibt er beim Letzten
function M.ziel()
    if not M.kampf then return nil end
    local h, best = P.h, 5.5
    local hin = if h.wohin then yaw_to(v3(), h.wohin) else h.e.yaw
    local neu = nil
    for _, w in rudel.all do
        if w.f:dead() then continue end
        local d = dist(w.e.pos, h.e.pos)
        if d > 5 then continue end
        local n = d + math.abs(wrap(yaw_to(h.e.pos, w.e.pos) - hin)) / 70 - (if erfasst == w.f.k then 0.7 else 0)
        if n < best then
            best, neu = n, w.f.k
        end
    end
    erfasst = neu
    return neu
end

-- Wer die Kamera in Ruhe lässt, dem zeigt sie langsam das Rudel
function M.blick(r)
    local mitte, n = v3(), 0
    for _, w in rudel.all do
        if not w.f:dead() then
            mitte += w.e.pos
            n += 1
        end
    end
    if n == 0 or math.abs(input.look_x) + math.abs(input.look_y) > 0.05 then return end
    local ab = wrap(yaw_to(P.h.e.pos, mitte / n) - K.yaw)
    if math.abs(ab) > 24 then K.yaw += (ab - 24 * math.sign(ab)) * (1 - math.exp(-1.5 * r)) end
    K.pitch = damp(K.pitch, 13, 0.8, r)
end

-- Schmaler Balken über jedem verletzten Wolf
function M.draw()
    if not M.kampf then return end
    for _, w in rudel.all do
        local k = w.f.k
        if k:tot() or (k.leben >= k.max and k ~= erfasst) then continue end
        local x, y, da = ui:project(w.e:bone("withers") + UP * 0.55)
        if not da then continue end
        ui:rect(x - 41, y - 1, 82, 6, { 0, 0, 0, 0.55 }, 3)
        ui:rect(x - 40, y, 80 * k.gezeigt / k.max, 4, { 0.85, 0.72, 0.55, 0.7 }, 2)
        ui:rect(x - 40, y, 80 * k.leben / k.max, 4, { 0.62, 0.12, 0.09, 0.95 }, 2)
    end
end

on("treffer", function(ev)
    if ev.f == P.h.f then
        if ev.von and ev.von.team == "rudel" then M.bisse += 1 end
    elseif ev.f.team == "rudel" then
        stimme("jaulen", ev.f.e, 0.9)
        if M.z == "ruhe" or M.z == "wach" then angreifen() end
    end
end)
on("gefallen", function(ev)
    if not rudel then return end
    if ev.f == P.h.f then
        go(tod)
    elseif ev.f.team == "rudel" then
        M.gefallen += 1
    end
end)
on("pack_howl", function(ev) stimme("heulen", ev.who, 1, 170) end)
on("pack_growl", function(ev) stimme("knurren", ev.who, 0.7) end)

return M
