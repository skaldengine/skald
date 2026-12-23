-- Wohin jeder in den letzten Sekunden geschaut hat: Die Aufzeichnung kennt nur Haltungen, für den Blick durch fremde
-- Augen fehlt ihr die Richtung. Zwanzigmal in der Sekunde, in festen Ringen, damit dabei kein Abfall entsteht.
local arms = require("skald/arms")
local A = {}
local RATE, KEEP = 20, 12
local N = RATE * KEEP
local rings = setmetatable({}, { __mode = "k" })
local last = -1

local function ring(p)
    local r = rings[p]
    if not r then
        r = { t = table.create(N, -9), eye = table.create(N, v3()), dir = table.create(N, v3()) }
        r.zoom = table.create(N, 1)
        rings[p] = r
    end
    return r
end
function A.note(players)
    local k = math.floor(time.now * RATE)
    if k == last then return end
    last = k
    local i = k % N + 1
    for _, p in players do
        if not p.alive or not p.e.alive or p.unseen == time.now then continue end
        local r, s = ring(p), p.s
        local w = arms.now(s.arms)
        r.t[i], r.eye[i], r.dir[i] = time.now, s:eye(), s:aim()
        r.zoom[i] = 1 + (if w then (w.aim.zoom - 1) * s.arms.aim else 0)
    end
end
-- Der Eintrag bei `t`, oder der nächste in dieser Richtung
local function find(r, t, step)
    local k = math.floor(t * RATE)
    for n = 0, 4 do
        local i = (k + n * step) % N + 1
        local at = r.t[i]
        if math.abs(at - t) < 0.3 and (at - t) * step >= 0 then return i end
    end
    return nil
end
-- Auge, Richtung und Vergrößerung vor `ago` Sekunden, nil: Da war er nicht da
function A.read(p, ago)
    local r, t = rings[p], time.now - ago
    if not r then return nil end
    local a, b = find(r, t, -1), find(r, t, 1)
    a, b = a or b, b or a
    if not a then return nil end
    local k = if a == b then 0 else clamp((t - r.t[a]) / math.max(r.t[b] - r.t[a], 1e-3), 0, 1)
    -- Wiedergekommen: nicht durch die Halle ziehen
    if vector.magnitude(r.eye[b] - r.eye[a]) > 2 then k = 0 end
    return lerp(r.eye[a], r.eye[b], k), vector.normalize(lerp(r.dir[a], r.dir[b], k)), lerp(r.zoom[a], r.zoom[b], k)
end

return A
