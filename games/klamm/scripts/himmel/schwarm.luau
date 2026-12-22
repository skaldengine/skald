-- Himmel, Schwarm: jeder Vogel hat einen Platz in einer Wolke, die sich beim Fliegen dreht und verformt. Drachen in der
-- Nähe treiben ihn auseinander.
local flug = require("drachenflug")
local M = require("himmel/stand")
local voegel = require("himmel/voegel")
local mag, norm = vector.magnitude, vector.normalize
local sin, cos, floor = math.sin, math.cos, math.floor
local tau = math.pi * 2
local zeige = voegel.zeige
local schreck = M.schreck
local S = {}

-- o = { mitte, radius, zahl, art, farbe, groesse, tempo, weite, tief }
function M.schwarm(o)
    local s = {
        mitte = o.mitte,
        radius = o.radius or 60,
        tempo = o.tempo or 13,
        weite = o.weite or 9,
        tief = o.tief or 0,
        w = rand(0, tau),
        t = rand(0, 90),
        b = {},
        dreh = if rand() < 0.5 then -1 else 1,
        angst = 0,
        laut = 0,
    }
    local c = o.von or (s.mitte + v3(cos(s.w), 0, sin(s.w)) * s.radius)
    s.c = c
    s.cv = v3(0, 0, 0)
    for i = 1, floor((o.zahl or 80) * M.dichte + 0.5) do
        local r = norm(v3(rand(-1, 1), rand(-1, 1), rand(-1, 1)) + v3(1e-3, 0, 0)) * rand() ^ 0.45
        r = v3(r.x * 1.5, r.y * 0.55, r.z)
        local b = voegel.neu(
            o.art or "vogel",
            c + r * s.weite,
            v3(rand(-3, 3), 0, rand(-3, 3)),
            o.farbe or { 0.022, 0.021, 0.024 },
            (o.groesse or 0.8) * rand(0.88, 1.12)
        )
        b.o = r
        b.k = rand(0, 20)
        s.b[i] = b
    end
    table.insert(M.schwaerme, s)
    return s
end

-- Alles, wovor Vögel fliehen: { ort, reichweite }. M.scheuche erschreckt einmalig
local function gefahren()
    table.clear(schreck)
    for _, d in flug.liste do
        if d.p then
            local n = #d.p
            local r = 26 + d.v * 0.35
            schreck[#schreck + 1] = { d.p[1], r }
            schreck[#schreck + 1] = { d.p[floor(n * 0.45)], r * 0.8 }
        end
    end
    if M.knall then schreck[#schreck + 1] = M.knall end
end

local function schwarm_tick(s, dt)
    s.t += dt
    local t = s.t
    -- Die Mitte kreist, zieht mal weiter, mal enger, und kippt in der Höhe
    s.w += s.dreh * s.tempo / s.radius * dt * (1 + 0.25 * sin(t * 0.31))
    local R = s.radius * (0.8 + 0.3 * sin(t * 0.17))
    local z = s.mitte + v3(cos(s.w) * R, sin(t * 0.23) * 7 + sin(t * 0.61) * 3, sin(s.w) * R)
    local v0 = (z - s.c) * 0.8
    s.c += v0 * dt
    s.cv = v0
    local a1, a2 = t * 0.55, sin(t * 0.8) * 0.8
    local c1, s1, c2, s2 = cos(a1), sin(a1), cos(a2), sin(a2)
    local puls = 0.75 + 0.35 * sin(t * 0.47) + 0.2 * sin(t * 1.3)
    local W = s.weite * puls
    local c, cv, angst, tief = s.c, s.cv, 0, s.tief
    local nah = {}
    for _, g in schreck do
        if mag(g[1] - c) < g[2] + s.weite * 2.5 then nah[#nah + 1] = g end
    end
    -- Je Bild lenkt nur die Hälfte neu, alle fliegen weiter
    s.halb = not s.halb
    for i, b in s.b do
        if (i % 2 == 0) == s.halb and b.a then
            b.v += b.a * dt
            b.p += b.v * dt
            zeige(b, dt, b.a, b.e0)
            continue
        end
        local o, p, v = b.o, b.p, b.v
        local w = sin(t * 1.7 + o.x * 3.1 + b.k * 0.05) * 0.35
        local x, y = o.x * c2 - (o.y + w) * s2, o.x * s2 + (o.y + w) * c2
        local q = c + v3(x * c1 - o.z * s1, y, x * s1 + o.z * c1) * W
        local a = (q - p) * 1.5
            + (cv - v) * 1.4
            + v3(sin(t * 2.1 + b.k), sin(t * 2.7 + b.k * 1.7) * 0.6, cos(t * 1.9 + b.k * 1.3)) * 3.5
        local e = 0
        for _, g in nah do
            local r = p - g[1]
            local l = mag(r)
            if l < g[2] then
                local k = 1 - l / g[2]
                a += r / (l + 0.1) * (k * 85) + UP * (k * 14)
                e = math.max(e, k)
            end
        end
        if p.y < tief then
            a += UP * ((tief - p.y) * 6)
        end
        local l = mag(a)
        if l > 42 then
            a *= 42 / l
        end
        v += a * dt
        l = mag(v)
        local h = if e > 0 then 25 else 17
        if l > h then
            v *= h / l
        elseif l < 7 then
            v *= 7 / (l + 1e-3)
        end
        b.v = v
        b.p = p + v * dt
        b.a = a
        b.e0 = e
        angst = math.max(angst, e)
        zeige(b, dt, a, e)
    end
    s.laut -= dt
    if angst > 0.25 and s.laut <= 0 then
        s.laut = 6
        audio:play("vogelschwarm", { pos = c, vol = clamp(#s.b / 70, 0.3, 1), pitch = rand(0.94, 1.06), range = 140 })
    end
end

function S.tick(dt)
    gefahren()
    if M.knall then
        M.knall_t -= dt
        if M.knall_t <= 0 then M.knall = nil end
    end
    for _, s in M.schwaerme do
        schwarm_tick(s, dt)
    end
end

function S.ende()
    for _, s in M.schwaerme do
        voegel.alle_weg(s.b)
    end
    M.schwaerme = {}
end

return S
