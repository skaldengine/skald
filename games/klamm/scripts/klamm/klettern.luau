-- Die Klamm, abseits des Wegs: im Kessel schwimmen, an freigegebenem Fels klettern. Wo, steht in werte/klettern.toml.
-- Nur in diesen Feldern ist skald/traverse eingeschaltet, sonst gehört der Held allein held/ und dem Streifen.
local P = require("klamm/stand")
local A, K = require("anzeige"), require("kamera")
local traverse = require("skald/traverse")
local W = data("werte/klettern")
local vek = P.vek
local M = {}
local k, ort, frei, greift = nil, nil, false, nil
local tief, ruhig, weiter = 0, 0, 0
local STILL = { x = 0, y = 0, jump = false, drop = false, fast = false, rise = false, sink = false }

function M.start()
    k = traverse.new(P.h.e, {})
    P.h.e:traverse(false)
    ort, frei, tief = nil, false, 0
    for _, f in W.fels or {} do
        local von = vek(f.von)
        local t = world:ray(von, vek(f.nach) - von, dist(von, vek(f.nach)))
        if t and t.entity then t.entity.climb = true end
    end
end

-- Überall loslassen, vor einem Sprung an eine andere Stelle
function M.weg()
    if ort then P.h.e:traverse(false) end
    ort, frei = nil, false
    if k then k.mode = "foot" end
end

local function in_feld(p, f) return p.x > f[1] and p.x < f[2] and p.z > f[3] and p.z < f[4] end
local function haengt() return ort ~= nil and k.mode ~= "foot" end

local function suche(e)
    if haengt() then return end
    local neu
    for _, o in W.ort do
        if in_feld(e.pos, o.feld) then neu = o end
    end
    if neu == ort then return end
    if ort then e:traverse(false) end
    ort, frei, greift = neu, neu ~= nil and not neu.sprung, nil
end

-- Am Ufer: Springen zur offenen Seite löst ihn vom Weg
local function hinein(h)
    if frei or not input:pressed("jump") or P.rudel.kampf then return end
    local s = P.s
    local r = s:richtung(s.s)
    local quer = v3(-r.z, 0, r.x) * (if ort.offen == "links" then -1 else 1)
    if vector.dot(h.wohin or h.e.forward, quer) > 0.25 then frei = true end
end

-- true: Er klettert oder schwimmt, dann bewegt ihn der Held nicht selbst
function M.lenken(dt)
    local h = P.h
    local e = h.e
    suche(e)
    if not ort then return false end
    hinein(h)
    if not frei then return false end
    -- Auf dem Weg greift er nur auf Tastendruck, damit niemand im Vorbeigehen hängen bleibt
    local auto = haengt() or not ort.greift or e.pos.x < ort.greift
    if auto ~= greift then
        greift = auto
        e:traverse { auto = auto }
    end
    local war = k.mode ~= "foot"
    local darf = war or h.zustand == "frei"
    if not war then k.stamina = clamp(h.ausdauer / h.max_ausdauer, 0.05, 1) end
    local fest = k:control(dt, if h.gesperrt or not darf then STILL else nil)
    if darf then input:consume("jump") end
    if not fest then return false end
    if not war then h:loese(0.15) end
    h.merk, h.rennt, h.wohin, h.tempo_jetzt = nil, false, nil, 0
    h.ausdauer = k.stamina * h.max_ausdauer
    return true
end

-- Statt des Streifens: das Feld. false: Der Streifen gilt
function M.halte()
    if not ort or not frei then return false end
    local s, e, f = P.s, P.h.e, ort.feld
    s:suche()
    local l, r = s:platz(s.s)
    l, r = math.max(l - s.rand, 0.02), math.max(r - s.rand, 0.02)
    local draussen = if ort.offen == "links" then s.seite < -l else s.seite > r
    if haengt() or draussen then
        local p = e.pos
        local x, z = clamp(p.x, f[1] + 0.02, f[2] - 0.02), clamp(p.z, f[3] + 0.02, f[4] - 0.02)
        if x ~= p.x or z ~= p.z then e.pos = v3(x, p.y, z) end
        return true
    end
    -- Wieder auf dem Weg: Wer hineinspringen musste, ist zurück
    if ort.sprung and e.grounded and k.since > 0.6 and k.mode == "foot" then
        frei = false
        e:traverse(false)
        greift = nil
    end
    return false
end

-- Vor K.folge: Abstand und Höhe je Zustand, an der Wand dreht sie sich ohne Zutun dorthin, wo es weitergeht
function M.kamera(dt)
    local m = if ort and frei then k.mode else "foot"
    local v = W.kamera[m] or W.kamera.foot
    -- vorhang.luau setzt den Abstand in jedem Bild, hier kommt nur der Unterschied dazu
    weiter = damp(weiter, v[1] - W.kamera.foot[1], 2.6, dt)
    K.abstand += weiter
    K.hoehe = damp(K.hoehe, v[2], 2.6, dt)
    tief = damp(tief, if m == "dive" then 1 else 0, 6, dt)
    ruhig = if math.abs(input.look_x) + math.abs(input.look_y) > 0.05 then 0 else ruhig + dt
    if ruhig > 1.4 and (m == "hang" or m == "climb" or m == "ladder" or m == "rappel") then
        local ab = wrap(P.h.e.yaw + clamp(input.x, -1, 1) * -22 - K.yaw)
        K.yaw += ab * (1 - math.exp(-1.7 * dt))
        K.pitch = damp(K.pitch, if input.y > 0.3 then -4 elseif input.y < -0.3 then 26 else 8, 1.3, dt)
    end
end

-- Nach K.folge: über dem Wasser bleiben, außer beim Tauchen
function M.ueber_wasser()
    local v = world:water(cam.pos.x, cam.pos.z)
    if v and cam.pos.y < v.y + 0.3 then
        cam.pos = v3(cam.pos.x, lerp(v.y + 0.3, cam.pos.y, tief), cam.pos.z)
    end
end

function M.hinweise()
    if not ort or haengt() or P.h.gesperrt then return end
    for _, q in ort.hinweis or {} do
        if dist(P.h.e.pos, vek(q.ort)) < q.nah and time.now - (q.war or -99) > 25 then
            q.war = time.now
            A.hinweis(q.taste, tr(q.text), 3.5)
        end
    end
end

-- Atem beim Tauchen. Die Ausdauer zeigt schon die Leiste des Helden
function M.draw()
    if not k or not ort or not frei then return end
    local a = k.stamina
    k.stamina = 1
    k:draw()
    k.stamina = a
end

on("fall", function(ev)
    local h = P.h
    if h and ev.who == h.e and ev.damage > 0 then
        h.f.leben = math.max(1, h.f.leben - ev.damage * h.f.max / 100)
    end
end)

return M
