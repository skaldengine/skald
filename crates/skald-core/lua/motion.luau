-- Bewegte Werte für Oberflächen, nach Schlüsseln gemerkt: spring("knopf", 1) nähert sich 1, sooft man danach fragt.
-- Läuft in echter Zeit, auch wenn das Spiel steht. Wonach keiner mehr fragt, wird vergessen.
local M = { now = 0, dt = 0 }
local springs, since = {}, {}

-- Weich zum Ziel, ohne Überschwingen. rate: wie schnell, from: Anfangswert (ohne ihn beginnt es am Ziel)
function M.spring(key, target, rate, from)
    local s = springs[key]
    if not s then
        s = { v = from or target, d = 0 }
        springs[key] = s
    end
    if s.at ~= M.now then
        -- Kritisch gedämpfte Feder, genau gelöst: unabhängig von der Bildrate
        local w, dt = (rate or 14), math.min(M.dt, 0.1)
        local x = s.v - target
        local k = s.d + w * x
        local e = math.exp(-w * dt)
        s.v = target + (x + k * dt) * e
        s.d = (s.d - w * k * dt) * e
        if math.abs(s.v - target) < 1e-4 and math.abs(s.d) < 1e-3 then
            s.v, s.d = target, 0
        end
        s.at = M.now
    end
    return s.v
end

-- Sekunden, seit nach diesem Schlüssel zum ersten Mal gefragt wurde
function M.age(key)
    local s = since[key]
    if not s then
        s = { t = M.now }
        since[key] = s
    end
    s.at = M.now
    return M.now - s.t
end

function M.forget(key)
    springs[key], since[key] = nil, nil
end

-- 0 bis 1 in `secs` Sekunden, `delay` später, am Ende sanft
function M.ease(key, secs, delay)
    local k = clamp((M.age(key) - (delay or 0)) / math.max(secs or 0.3, 1e-3), 0, 1)
    return 1 - (1 - k) ^ 3
end

function M.mix(a, b, k)
    if type(a) == "number" then return a + (b - a) * k end
    local o = {}
    for i = 1, #a do
        o[i] = a[i] + (b[i] - a[i]) * k
    end
    return o
end

local sweep = 0
on_tick(function(_, real)
    M.dt = real
    M.now += real
    sweep += real
    if sweep > 2 then
        sweep = 0
        for _, list in { springs, since } do
            for key, s in list do
                if M.now - (s.at or 0) > 1.5 then list[key] = nil end
            end
        end
    end
end, -100)

return M
