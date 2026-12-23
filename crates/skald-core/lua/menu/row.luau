-- Eine Zeile der Einstellungen: Schalter, Regler oder Auswahl.
local B = require("skald/menu/base")
local D = require("skald/menu/dialog")
local R = {}
local CONFIRM = 15

local function apply(o, v)
    if v == o.value then return end
    local before = if o.confirm then settings:save_point() else nil
    settings:set(o.key, v)
    o.value = settings:get(o.key)
    if o.kind ~= "slider" then B.sound("change") end
    if not before then return end
    -- Bleibt der Bildschirm schwarz, gilt nach ein paar Sekunden wieder das Alte
    local function revert() settings:restore(before) end
    D.ask({
        title = B.say("confirm"),
        text = function(p) return string.format(B.say("confirm_text"), math.ceil(CONFIRM - p.t)) end,
        choices = { { B.say("keep") }, { B.say("revert"), revert } },
        back = revert,
        time = CONFIRM,
        at = 2,
    })
end

local function index(o)
    for i, v in o.values do
        if v.value == o.value then return i end
    end
    return 0
end

-- Nächster Wert, den es hier gibt. „Eigene“ entsteht von selbst und ist nicht wählbar
local function beside(o, d)
    local i = index(o) + d
    while o.values[i] and (o.values[i].missing or o.values[i].value == "custom") do
        i += d
    end
    return o.values[i]
end

function R.step(o, d, fast)
    if o.blocked == "needs" then return end
    if o.kind == "toggle" then
        apply(o, d > 0)
    elseif o.kind == "slider" then
        local s = o.step * (if fast and (o.max - o.min) / o.step > 40 then 5 else 1)
        local v = math.floor((o.value - o.min) / o.step + 0.5) * o.step + o.min + d * s
        apply(o, clamp(v, o.min, o.max))
    else
        local v = beside(o, d)
        if v then apply(o, v.value) end
    end
end

function R.ok(o)
    if o.blocked == "needs" then return end
    if o.kind == "toggle" then
        apply(o, not o.value)
    elseif o.kind == "choice" then
        local list = {}
        for _, v in o.values do
            if v.value ~= "custom" then table.insert(list, v) end
        end
        D.pick({ title = o.label, values = list, value = o.value, pick = function(v) apply(o, v) end })
    end
end

function R.reset(o)
    settings:reset(o.key)
    B.sound("change")
end

-- Wert als Text
function R.value(o, v)
    if v == nil then
        v = o.value
    end
    if o.kind == "toggle" then return B.say(if v then "on" else "off") end
    if o.kind == "slider" then
        if v == 0 and o.zero then return o.zero end
        return (if o.sign and v > 0 then "+" else "") .. B.number(v, o.step, o.unit)
    end
    for _, p in o.values do
        if p.value == v then return p.label end
    end
    return tostring(v)
end

local function switch(o, x, y, w, z, a)
    local h, l = 22 * z, 44 * z
    o.k = damp(o.k or (if o.value then 1 else 0), if o.value then 1 else 0, 18, time.real_dt)
    local sx = x + w - l
    ui:rect(sx, y - h / 2, l, h, B.col("text", 0.14 * a), h / 2)
    ui:rect(sx, y - h / 2, l, h, B.col("accent", 0.9 * a * o.k), h / 2)
    local r = h * 0.36
    ui:rect(sx + h / 2 - r + (l - h) * o.k, y - r, r * 2, r * 2, B.col("text", a), r)
    B.text(sx - 18, y, R.value(o), 16.5 * z, { align = 1, a = a, color = if o.value then "text" else "dim" })
end

local function slider(o, x, y, w, z, a)
    local num = 124 * z
    local l = w - num - 16
    local k = clamp((o.value - o.min) / (o.max - o.min), 0, 1)
    o.k = damp(o.k or k, k, 24, time.real_dt)
    ui:rect(x, y - 2, l, 4, B.col("text", 0.16 * a), 2)
    -- Regler mit Null in der Mitte füllen von dort
    local zero = if o.min < 0 then -o.min / (o.max - o.min) else 0
    local p, q = math.min(zero, o.k), math.max(zero, o.k)
    ui:rect(x + l * p, y - 2, l * (q - p), 4, B.col("accent", a), 2)
    local d = (o.default - o.min) / (o.max - o.min)
    ui:rect(x + l * d - 1, y + 6, 2, 5, B.col("text", 0.45 * a), 1)
    ui:rect(x + l * o.k - 7, y - 7, 14, 14, B.col("text", a), 7)
    B.text(x + w, y, R.value(o), 16.5 * z, { align = 1, a = a, max = num })
    B.spot(x - 12, y - 20 * z, l + 24, 40 * z, {
        over = o.hover,
        drag = function(px)
            local v = o.min + clamp((px - x) / l, 0, 1) * (o.max - o.min)
            apply(o, clamp(math.floor((v - o.min) / o.step + 0.5) * o.step + o.min, o.min, o.max))
        end,
    })
end

local function choice(o, x, y, w, z, a, on)
    local r = 11 * z
    local mid = x + w / 2
    for _, d in { -1, 1 } do
        local free = beside(o, d) ~= nil
        local cx = mid + d * (w / 2 - r)
        local c = B.col(if on and free then "accent" else "text", a * (if free then 0.9 else 0.15))
        ui:line(cx - d * r * 0.3, y - r * 0.55, cx + d * r * 0.3, y, 2.4 * z, c)
        ui:line(cx + d * r * 0.3, y, cx - d * r * 0.3, y + r * 0.55, 2.4 * z, c)
    end
    B.text(mid, y - 1, R.value(o), 16.5 * z, { align = 0.5, a = a, max = w - r * 5 })
    B.spot(x, y - 20 * z, w, 40 * z, { over = o.hover, click = function() R.ok(o) end })
    for _, d in { -1, 1 } do
        local sx = if d < 0 then x - 8 else x + w - r * 3
        B.spot(sx, y - 20 * z, r * 3 + 8, 40 * z, { over = o.hover, click = function() R.step(o, d) end })
    end
    -- Punkte: wo in der Reihe man steht
    local n, list = 0, {}
    for _, v in o.values do
        if v.value ~= "custom" and not v.missing then
            n += 1
            table.insert(list, v.value == o.value)
        end
    end
    if n < 2 or n > 9 then return end
    local s = 16 * z
    for i, here in list do
        local c = if here then B.col("accent", a) else B.col("text", 0.16 * a)
        ui:rect(mid + (i - (n + 1) / 2) * s - s * 0.36, y + 15 * z, s * 0.72, 2, c, 1)
    end
end

-- Zeichnen. y ist die Mitte der Zeile
function R.draw(o, x, y, w, h, z, a, on)
    if o.blocked then a *= 0.42 end
    o.on = damp(o.on or 0, if on then 1 else 0, 18, time.real_dt)
    if o.on > 0.01 then
        local c, faint = B.col("accent", 0.20 * a * o.on), B.col("accent", 0.03 * a * o.on)
        ui:gradient(x - 22, y - h / 2 + 2, w + 34, h - 4, c, faint, false)
        ui:rect(x - 22, y - h / 2 + 2, 3, h - 4, B.col("accent", a * o.on), 1)
    end
    B.spot(x - 22, y - h / 2, w + 34, h, {
        over = o.hover,
        click = if o.kind == "toggle" then function() R.ok(o) end else nil,
    })
    local side = w * 0.46
    local label = { a = a, color = if on then "text" else "dim", max = w - side - 40 }
    local lw = B.text(x, y, o.label, 18 * z, label)
    if o.chosen then
        ui:rect(x + math.min(lw, w - side - 40) + 12, y - 3, 6, 6, B.col("accent", 0.9 * a), 3)
    end
    local kind = if o.kind == "toggle" then switch elseif o.kind == "slider" then slider else choice
    kind(o, x + w - side, y, side, z, a, on)
end

return R
