-- Schaubilder: Linien über die Zeit, Balken, Einnahmen gegen Ausgaben. Zeichnet mit ui, in draw() zu rufen.
--   local charts = require("skald/charts")
--   charts.line(40, 60, 420, 200, { "price.bread", "price.grain" }, { title = "Prices" })
local C = {
    colors = {
        { 0.95, 0.74, 0.36, 1 },
        { 0.42, 0.72, 0.95, 1 },
        { 0.55, 0.85, 0.50, 1 },
        { 0.94, 0.46, 0.40, 1 },
        { 0.78, 0.62, 0.95, 1 },
        { 0.60, 0.85, 0.85, 1 },
    },
    ink = { 0.93, 0.90, 0.84, 1 },
    paper = { 0.055, 0.053, 0.05, 0.9 },
}
local function dim(c, a) return { c[1], c[2], c[3], (c[4] or 1) * a } end
-- Zahl mit so vielen Stellen. Was gerundet null ist, hat kein Minus davor
local function digits(v, places)
    if v ~= v then return "?" end
    local s = string.format(`%.{math.max(places, 0) + 0}f`, v)
    return if string.find(s, "^%-[0.]+$") then string.sub(s, 2) else s
end
-- 1234567 → 1.2M
function C.short(v)
    local a = math.abs(v)
    if a >= 1e6 then return digits(v / 1e6, 1) .. "M" end
    if a >= 1e4 then return digits(v / 1e3, 0) .. "k" end
    if a >= 1e3 then return digits(v / 1e3, 1) .. "k" end
    if a >= 20 or a == math.floor(a) then return digits(v, 0) end
    return digits(v, 2)
end
-- Beschriftung des Rasters: so viele Stellen, dass sich zwei Linien unterscheiden
local function tick(v, g)
    local a = math.max(math.abs(v), g)
    local k, unit = 1, ""
    if a >= 1e6 then
        k, unit = 1e6, "M"
    elseif a >= 1e4 then
        k, unit = 1e3, "k"
    end
    local places = math.clamp(math.ceil(-math.log10(g / k) - 1e-6), 0, 4)
    return digits(v / k, places) .. unit
end
-- Was alle Namen vorne gemeinsam haben, sagt nichts: price.bread, price.grain → bread, grain
local function plain_names(rows)
    local lead = nil
    for _, r in rows do
        local own = r.name and string.match(r.name, "^(.+%.)[^.]+$")
        if not own or lead and lead ~= own then return end
        lead = own
    end
    if #rows < 2 or not lead then return end
    for _, r in rows do
        r.name = string.sub(r.name, #lead + 1)
    end
end
-- Runde Zahl für das Raster
local function step(span)
    local p = 10 ^ math.floor(math.log10(math.max(span, 1e-6) / 3))
    for _, k in { 1, 2, 5, 10 } do
        if span / (p * k) <= 4 then return p * k end
    end
    return p * 10
end
-- Höhe einer Zeile: Was zu eng würde, fällt lieber weg
local function lines_of(h, n) return math.clamp(h / math.max(n, 1), 18, 28) end
local function frame(x, y, w, h, o)
    if o.plain then return x, y, w, h end
    ui:rect(x, y, w, h, o.fill or C.paper, 6)
    local top = 14
    if o.title then
        ui:text(x + 16, y + 27, o.title, { size = 19, color = C.ink, spacing = 0 })
        top = 40
    end
    return x + 16, y + top, w - 32, h - top - 14
end
-- Eine einzige Zahl, die keine ist, machte aus der ganzen Skala keine: Sie gilt als null, wie in der Simulation
local function sound(list)
    local own = list
    for k, v in list do
        if v ~= v or math.abs(v) == math.huge then
            if own == list then own = table.clone(list) end
            own[k] = 0
        end
    end
    return own
end
-- Reihen: Namen aus der Simulation, Listen von Zahlen, oder { name =, values =, color =, hours = }
-- `most`: mehr der letzten Werte zeigt niemand
local function row(r, i, most)
    local out = if type(r) == "table" and r.values then table.clone(r) else { values = r }
    if type(out.values) == "string" then
        out.name = out.name or out.values
        out.values, out.hours, out.skip = sim:series(out.values, most)
    else
        out.values = sound(out.values)
    end
    out.color = out.color or C.colors[(i - 1) % #C.colors + 1]
    out.hours, out.skip = out.hours or 1, out.skip or 0
    return out
end
-- { title, days = nur die letzten so vielen Tage, min, max, from = Skala beginnt bei, plain }
function C.line(x, y, w, h, list, o)
    o = o or {}
    x, y, w, h = frame(x, y, w, h, o)
    local rows, lo, hi = {}, o.min or math.huge, o.max or -math.huge
    for i, r in list do
        local s = row(r, i, if o.days then math.ceil(o.days * 24) + 1 else nil)
        local n = #s.values
        s.first = if o.days then math.max(n - math.floor(o.days * 24 / s.hours), 1) else 1
        for k = s.first, n do
            if not o.min then lo = math.min(lo, s.values[k]) end
            if not o.max then hi = math.max(hi, s.values[k]) end
        end
        table.insert(rows, s)
    end
    plain_names(rows)
    if lo > hi then lo, hi = 0, 1 end
    if not o.min and lo > 0 and lo < hi * 0.5 then lo = 0 end
    if hi - lo < 1e-6 then lo, hi = lo - 0.5, hi + 0.5 end
    local names = #rows > 1 or rows[1] and rows[1].name and not o.title
    local tall = if names then h - 24 else h
    local wide = w - 46
    local g = step(hi - lo)
    -- In ganzen Schritten gezählt, sonst fehlt die oberste Linie, und aus der Null wird -0
    for i = math.ceil(lo / g - 1e-6), math.floor(hi / g + 1e-6) do
        local v = i * g + 0
        local py = y + tall - (v - lo) / (hi - lo) * tall
        ui:rect(x + 46, py, wide, 1, dim(C.ink, 0.12))
        ui:text(x + 38, py + 5, tick(v, g), { size = 14, align = 1, color = dim(C.ink, 0.6), spacing = 0 })
    end
    local px, long = x, 0
    for _, s in rows do
        s.text = `{s.name or ""}  {C.short(s.values[#s.values] or 0)}`
        long += ui:measure(s.text, 15, 0) + 36
    end
    -- Zu viele Reihen für eine Zeile: nur die Namen
    if long > w + 18 then
        for _, s in rows do
            s.text = s.name or ""
        end
    end
    for _, s in rows do
        local n = #s.values
        local count = n - s.first
        -- Nicht mehr Punkte, als man sieht
        local hop = math.max(math.ceil(count / (wide / 3)), 1)
        local ax, ay, k = nil, nil, s.first
        while k <= n do
            local bx = x + 46 + (k - s.first) / math.max(count, 1) * wide
            local by = y + tall - clamp((s.values[k] - lo) / (hi - lo), 0, 1) * tall
            if ax then ui:line(ax, ay, bx, by, 2, s.color) end
            ax, ay = bx, by
            if k == n then break end
            -- Immer dieselben Stellen, sonst zittert die Linie, wenn vorn eine wegfällt. Die letzte gehört dazu
            k = math.min(((k + s.skip) // hop + 1) * hop - s.skip, n)
        end
        -- Ein einziger Wert ist noch keine Linie
        if count == 0 then ui:rect(ax - 2, ay - 2, 5, 5, s.color, 2) end
        local size = ui:measure(s.text, 15, 0)
        if names and px + 18 + size <= x + w + 8 then
            ui:rect(px, y + h - 10, 12, 4, s.color, 2)
            ui:text(px + 18, y + h - 2, s.text, { size = 15, color = dim(C.ink, 0.85), spacing = 0 })
            px += size + 36
        end
    end
end
-- list: { { name, value, color } … }. Größtes zuerst, wenn `sort`
function C.bars(x, y, w, h, list, o)
    o = o or {}
    x, y, w, h = frame(x, y, w, h, o)
    local all, most, wide = table.clone(list), o.max or 0, 0
    if o.sort then table.sort(all, function(a, b) return a[2] > b[2] end) end
    for _, b in all do
        if not o.max then most = math.max(most, b[2]) end
        wide = math.max(wide, ui:measure(b[1], 16, 0))
    end
    wide = math.min(wide, w * 0.5)
    local high = lines_of(h, #all)
    for i, b in all do
        local by = y + (i - 1) * high
        if by + high > y + h + 1 then break end
        local len = (w - wide - 74) * clamp(b[2] / math.max(most, 1e-6), 0, 1)
        ui:text(x, by + high * 0.5 + 6, b[1], { size = 16, color = dim(C.ink, 0.85), spacing = 0 })
        ui:rect(x + wide + 12, by + high * 0.22, math.max(len, 1), high * 0.56, b[3] or C.colors[1], 3)
        local o2 = { size = 15, color = dim(C.ink, 0.7), spacing = 0 }
        ui:text(x + wide + 20 + len, by + high * 0.5 + 5, C.short(b[2]), o2)
    end
end
-- Zu- und Abflüsse um eine Mitte: { { name, value } … }, negativ nach links
function C.flow(x, y, w, h, list, o)
    o = o or {}
    x, y, w, h = frame(x, y, w, h, o)
    local all, most = {}, 1e-6
    for _, f in list do
        if math.abs(f[2]) > 1e-6 then
            table.insert(all, f)
            most = math.max(most, math.abs(f[2]))
        end
    end
    table.sort(all, function(a, b) return a[2] > b[2] end)
    local mid, high = x + w / 2, lines_of(h, #all)
    for i, f in all do
        local by = y + (i - 1) * high
        if by + high > y + h + 1 then break end
        local len = (w / 2 - 60) * math.abs(f[2]) / most
        local up = f[2] > 0
        local left = if up then mid else mid - len
        ui:rect(left, by + high * 0.22, math.max(len, 1), high * 0.56, C.colors[if up then 3 else 4], 3)
        local a = { size = 15, align = if up then 1 else 0, color = dim(C.ink, 0.85), spacing = 0 }
        ui:text(mid + (if up then -10 else 10), by + high * 0.5 + 5, f[1], a)
        local b = { size = 15, align = if up then 0 else 1, color = dim(C.ink, 0.65), spacing = 0 }
        ui:text(mid + (if up then len + 8 else -len - 8), by + high * 0.5 + 5, C.short(f[2]), b)
    end
    ui:rect(mid - 0.5, y, 1, math.min(#all * high, h), dim(C.ink, 0.4))
end
return C
