-- Prüfspieler für bots/: spielt den Kampf mit menschlicher Schwäche.
--   return require("spieler").neu{ geschick = 0…1, saat = Zahl, versuche = höchstens so viele Leben, trinkt = true,
--     verteidigt = true, schaut = sieht Zwischenszenen an, fertig = function(m) … end }
local kern = require("kern")
local M = {}
local norm = vector.normalize
-- Zeitpunkt im Clip, zu dem es wehtut
local TRIFFT = {
    sense1 = { 1.07 },
    sense2 = { 0.60 },
    sense3 = { 1.18 },
    spalter = { 1.35 },
    stoss = { 0.97 },
    stoss2 = { 0.64 },
    stiel = { 0.57 },
    kehre = { 0.62 },
    sprung = { 1.86 },
    ansturm = { 1.05 },
    wirbel_an = { 0.95 },
    wirbel = { 0.20, 0.52 },
    wirbel_aus = { 0.38 },
    z_hieb1 = { 0.65 },
    z_hieb2 = { 0.38 },
    z_kralle = { 0.51 },
    z_griff = { 1.14 },
    z_dash = { 0.99 },
}

local REICH = { stoss = 7, stoss2 = 7, ansturm = 7, sprung = 6, z_griff = 5, z_dash = 5 }

function M.neu(o)
    local g = o.geschick or 0.7
    local S = { t = 0, tode = 0, plan = nil, taste = {}, schlag_t = 0, siege = 0, kampf_t = 0 }
    local gemischt, tot = false, false
    local function hin(r)
        local f = norm(flat(cam.target - cam.pos) + v3(0, 0, 1e-4))
        return r.x * -f.z + r.z * f.x, r.x * f.x + r.z * f.z
    end
    -- Taste antippen: nur gültig, wenn sie im Bild davor losgelassen war
    local function tipp(k, a)
        if S.taste[k] then return end
        a[k] = true
    end
    return function(dt)
        local ablauf = require("ablauf")
        S.t += dt
        if not gemischt then
            gemischt = true
            for _ = 1, (o.saat or 0) * 7 do
                rand()
            end
        end
        local a = { x = 0, y = 0 }
        local h, b = ablauf.h, ablauf.b
        if not h then return a end
        local story = require("skald/story")
        local function gib()
            local alt = S.taste
            S.taste = {}
            for k, v in a do
                if v == true and k ~= "skip" and k ~= "block" and k ~= "sprint" then S.taste[k] = true end
            end
            return a
        end
        if ablauf.phase == "titel" then
            tipp("use", a)
            return gib()
        end
        if story.active then
            a.skip = not o.schaut
            return gib()
        end
        S.blieb = b.f.leben / b.f.max + (if b.stufe <= 2 then 1 else 0)
        if h.f:tot() then
            if not tot then
                tot = true
                S.tode += 1
                if o.tod then o.tod(S, ablauf) end
                if S.tode >= (o.versuche or 99) then
                    if o.fertig then o.fertig(S, false, ablauf) end
                end
            end
            tipp("use", a)
            return gib()
        end
        tot = false
        if ablauf.phase == "frei" then
            if o.fertig then o.fertig(S, true, ablauf) end
            return a
        end
        if ablauf.phase == "eingang" then
            a.x, a.y = hin(v3(0, 0, -1))
            a.sprint = true
            return gib()
        end
        if ablauf.phase ~= "kampf" then return gib() end
        S.kampf_t += dt
        local e, z = h.e, b.e
        local d = dist(e.pos, z.pos)
        local r = norm(flat(z.pos - e.pos) + v3(0, 0, 1e-4))
        local q = v3(-r.z, 0, r.x)
        if o.dumm then
            a.x, a.y = hin(if d > 2.6 then r else v3())
            if d < 3 and math.floor(S.t * 6) % 2 == 0 then tipp("attack", a) end
            return gib()
        end
        -- Bodengefahren zuerst: sie überlagern alles
        for _, k in kern.gefahren do
            if S.uebersehen == k then continue end
            if k.gesehen == nil then
                k.gesehen = rand() < 0.55 + 0.42 * g
                if not k.gesehen then continue end
            end
            if k.gesehen == false then continue end
            if k.trifft(e.pos, if k.weg then 0 else 0.10) then
                if k.weg then
                    local w = norm(flat(k.weg(e.pos)) + q * 0.3)
                    a.x, a.y = hin(w)
                    a.sprint = true
                    if k.bis - kern.uhr < 0.2 then tipp("dodge", a) end
                else
                    a.x, a.y = hin(if e.pos.x * q.x + e.pos.z * q.z > 0 then -q else q)
                    tipp("dodge", a)
                end
                return gib()
            end
        end
        if b.kreise and b.zustand == "nova" then
            local n, nd = nil, 99
            for _, k in b.kreise do
                local x = dist(k.p, e.pos)
                if x < nd then
                    n, nd = k, x
                end
            end
            if n and nd > 1.0 then
                a.x, a.y = hin(norm(flat(n.p - e.pos)))
                a.sprint = true
            end
            return gib()
        end
        -- Angriff kommt: für jeden einmal entscheiden, wie gut man reagiert
        local c, t = z.clip, z.clip_time
        local w = TRIFFT[c or ""]
        if w and b.zustand == "angriff" then
            local kennung = c .. (b.runde or 0)
            if S.wer ~= kennung or t < (S.wt or 0) then
                S.wer = kennung
                local u = rand()
                S.plan = {
                    vor = 0.14 + rand(-1, 1) * (1 - g) * 0.17,
                    art = if u < (1 - g) * 0.42
                        then "nichts"
                        elseif u > 1 - 0.28 * g and c ~= "z_griff" then "block"
                        else "roll",
                    getan = false,
                }
            end
            S.wt = t
            local p = S.plan
            local tempo = math.max(z.clip_speed, 0.05)
            for _, x in w do
                local rest = (x - t) / tempo
                if rest > -0.05 and rest < 1.6 and d < (REICH[c] or 5.6) + 1 then
                    if p.art == "block" and rest < p.vor and rest > -0.05 then
                        a.block = true
                        return gib()
                    end
                    if p.art == "roll" and not p.getan and rest < p.vor then
                        p.getan = true
                        local s = if c == "stoss"
                                or c == "stoss2"
                                or c == "z_griff"
                                or c == "ansturm"
                                or c == "spalter"
                            then q
                            else norm(
                                r + q * (if c == "sense2" or c == "z_hieb2" or c == "kehre" then 0.5 else -0.5)
                            )
                        a.x, a.y = hin(if c == "stiel" then -r else s)
                        tipp("dodge", a)
                        return gib()
                    end
                    -- Abwarten, nicht gierig werden
                    if rest < 0.55 then
                        a.x, a.y = hin(q * 0.4)
                        return gib()
                    end
                end
            end
        else
            S.wer = nil
        end
        -- Trinken, wenn Luft ist
        if o.trinkt ~= false and h.f.leben < 44 and h.flaschen > 0 and h.zustand ~= "heilen" then
            if d > 5 or b.zustand == "bruch" or b.zustand == "taumelt" or (b.flag.frei or b.flag.kette) then
                if rand() < 0.2 then tipp("heal", a) end
                a.x, a.y = hin(-r)
                return gib()
            end
            a.x, a.y = hin(-r)
            a.sprint = h.ausdauer > 30
            return gib()
        end
        local offen = b.zustand == "bruch"
            or b.zustand == "taumelt"
            or b.zustand == "frei"
            or b.flag.kette
            or b.flag.frei
            or (b.verzug_t or 0) > 0.3
            or (w and w[#w] < t)
        if h.fokus >= 60 and d < 6.5 and offen and b.zustand ~= "frei" and rand() < 0.1 then
            a.block = true
            tipp("heavy", a)
            return gib()
        end
        if d > 2.7 then
            a.x, a.y = hin(r)
            a.sprint = d > 7 and h.ausdauer > 40
            return gib()
        end
        if offen and h.ausdauer > (if b.f.offen then 1 else 24) then
            S.schlag_t += dt
            if b.f.offen or S.schlag_t > 0.1 then
                S.schlag_t = 0
                tipp("attack", a)
            end
            return gib()
        end
        a.x, a.y = hin(if h.ausdauer < 24 then -r else q * 0.5)
        return gib()
    end
end

-- Zum Austarieren, von Hand: skald eval "return require('spieler').bericht()" gibt Treffer/Schläge je Angriff
function M.bericht()
    local z = {}
    for n, k in kern.zahlen do
        local tr = (k.durch or 0) + (k.gegriffen or 0)
        if k.schlag and k.schlag > 0 then table.insert(z, { n, k.schlag, tr, k.block or 0, k.parade or 0 }) end
    end
    table.sort(z, function(a, b) return a[3] > b[3] end)
    local s = {}
    for _, x in z do
        table.insert(s, string.format("%s %d/%d", x[1], x[3], x[2]))
    end
    return table.concat(s, ", ")
end

return M
