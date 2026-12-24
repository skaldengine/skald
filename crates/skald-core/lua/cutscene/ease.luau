-- Werte zwischen Schlüsseln: wie schnell es auf dem Weg zum nächsten geht, und wie man zwei Werte mischt.
local E = {}

-- Kurve mit zwei Griffen wie im Editor und in CSS: [x1, y1, x2, y2]. x ist die Zeit, y der Weg
local function bend(b, x)
    local at = function(p, q, s)
        local r = 1 - s
        return 3 * r * r * s * p + 3 * r * s * s * q + s * s * s
    end
    local lo, hi = 0, 1
    for _ = 1, 20 do
        local m = (lo + hi) / 2
        if at(b[1], b[3], m) < x then lo = m else hi = m end
    end
    return at(b[2], b[4], (lo + hi) / 2)
end
local PACE = {
    smooth = function(k) return k * k * (3 - 2 * k) end,
    linear = function(k) return k end,
    ["in"] = function(k) return k * k end,
    out = function(k) return k * (2 - k) end,
    -- Bis zum nächsten Schlüssel bleibt alles, wie es ist
    hold = function(k) return if k < 1 then 0 else 1 end,
}
-- ease: smooth (Vorgabe), linear, in, out, hold oder vier Zahlen
function E.at(ease, k)
    k = clamp(k, 0, 1)
    if type(ease) == "table" then return if k <= 0 or k >= 1 then k else bend(ease, k) end
    local f = PACE[ease or "smooth"]
    if not f then
        error("unknown ease '" .. tostring(ease) .. "', use smooth, linear, in, out, hold or 4 numbers", 0)
    end
    return f(k)
end
function E.mix(a, b, k)
    if type(a) == "number" and type(b) == "number" then return a + (b - a) * k end
    if type(a) ~= "table" or type(b) ~= "table" then return if k < 1 then a else b end
    local o = table.clone(a)
    for i, v in b do
        o[i] = if a[i] == nil then v else E.mix(a[i], v, k)
    end
    return o
end
-- Die beiden Schlüssel um t, die `name` nennen
local function around(keys, name, t)
    local a, b
    for _, k in keys do
        if k[name] ~= nil then
            if k.t <= t then
                a = k
            else
                b = k
                break
            end
        end
    end
    return a, b
end
-- Wert eines Namens zur Zeit t. Vor dem ersten Schlüssel geht es von `before` aus zu ihm, ohne `before` gibt es nichts
function E.value(keys, name, t, before)
    local a, b = around(keys, name, t)
    if a then
        if not b then return a[name] end
        return E.mix(a[name], b[name], E.at(b.ease, (t - a.t) / (b.t - a.t)))
    end
    if not b or before == nil then return nil end
    return E.mix(before, b[name], E.at(b.ease, t / math.max(b.t, 1e-3)))
end
-- Dasselbe für einen Winkel in Grad: auf dem kürzeren Weg herum
function E.angle(keys, name, t)
    local a, b = around(keys, name, t)
    if not a then return nil end
    if not b then return a[name] end
    return a[name] + wrap(b[name] - a[name]) * E.at(b.ease, (t - a.t) / (b.t - a.t))
end
-- Alle Namen, die in Schlüsseln vorkommen, bis auf die in `skip`
function E.names(keys, skip)
    local out = {}
    for _, k in keys do
        for n in k do
            if not skip[n] then out[n] = true end
        end
    end
    return out
end

return E
