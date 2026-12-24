-- Tacho, Drehzahl, Gang, Reifen. Alles in einer Ecke, ohne Bilder und ohne eigene Schrift.
local H = {}
local WHITE, DIM, RED = { 1, 1, 1, 0.95 }, { 1, 1, 1, 0.42 }, { 1, 0.24, 0.16, 1 }
local BACK = { 0.02, 0.025, 0.03, 0.5 }
-- Striche des Drehzahlmessers, einmal ausgemessen. Ab LATE sind sie rot
local TICKS, LATE, R = 44, 0.88, 118
local dial = {}
for i = 0, TICKS do
    local a = math.rad(222 - 264 * i / TICKS)
    local inner = R - (if i % 11 == 0 then 18 else 11)
    local out = v3(math.cos(a), -math.sin(a), 0)
    table.insert(dial, out * inner)
    table.insert(dial, out * R)
end
-- Die Striche von `first` bis `last`, bis zur Drehzahl hell
local function ticks(x, y, first, last, rev, color, pale)
    local lit = clamp(math.floor(rev * TICKS) + 1, first - 1, last)
    ui:lines(dial, 4, color, { x = x, y = y, pairs = true, first = first, last = lit })
    ui:lines(dial, 2.5, pale, { x = x, y = y, pairs = true, first = lit + 1, last = last })
end

-- Text in der Schrift `race` aus ui.toml, ohne sie in der des Spiels. y ist die Grundlinie
function H.say(x, y, s, o)
    local look = { font = "race", size = o.size, color = o.color, align = o.align, bold = (o.weight or 0) * 0.3 }
    return (ui:label(x, y - o.size, s, look))
end

local function gear(n)
    return if n < 0 then "R" elseif n == 0 then "N" else tostring(n)
end
-- Kalt blau, gut weiß, heiß rot
local function heat(h)
    local cold, hot = clamp((62 - h) / 35, 0, 1), clamp((h - 105) / 40, 0, 1)
    return { 1 - cold * 0.65, 1 - cold * 0.3 - hot * 0.75, 1 - hot * 0.85, 0.9 }
end
-- Im Teil eines geteilten Bildschirms zeichnen: `draw(wide, high)` misst wie auf einem ganzen, nur kleiner
function H.pane(n, draw)
    local x, y, w, h = ui:view(n)
    if w >= ui.width - 1 and h >= 1079 then return draw(ui.width, 1080) end
    local k = clamp(math.min(w / 1400, h / 1080), 0.62, 1)
    ui:push({ x = x, y = y, scale = k })
    draw(w / k, h / k)
    ui:pop()
end
-- Drehzahl, Tempo, Gang und Lampen um diese Mitte. `back`: Deckkraft der Scheibe dahinter
function H.dial(car, x, y, back)
    local rev = clamp(car.rpm / car.limit, 0, 1)
    -- Drehzahl als Bogen aus Strichen, die letzten rot
    ui:ring(x, y, R + 16, R + 16, 1, { 0.02, 0.025, 0.03, back or 0.38 })
    local red = math.floor(LATE * TICKS) + 1
    ticks(x, y, 1, red, rev, WHITE, { 1, 1, 1, 0.2 })
    ticks(x, y, red + 1, TICKS + 1, rev, RED, { 1, 0.24, 0.16, 0.35 })
    local kmh = string.format("%d", math.abs(car.kmh) + 0.5)
    H.say(x, y + 22, kmh, { size = 74, align = 0.5, color = WHITE, weight = 0.06 })
    H.say(x, y + 50, "km/h", { size = 17, align = 0.5, color = DIM })
    local shift = rev > 0.93 and time.now % 0.12 < 0.07
    H.say(x, y - 56, gear(car.gear), { size = 34, align = 0.5, color = if shift then RED else WHITE, weight = 0.08 })
    -- Lampen: ABS und Schlupf
    for i, l in { { "ABS", car.abs_works }, { "TC", car.traction_works } } do
        local k = clamp(l[2] * 3, 0, 1)
        local tint = { 1, 0.72, 0.2, 0.18 + 0.82 * k }
        H.say(x - 34 + (i - 1) * 68, y + 82, l[1], { size = 16, align = 0.5, color = tint })
    end
end
-- Vier Reifen, daneben Gas und Bremse, darunter der Tank. x, y ist die Ecke links oben
function H.state(car, tx, ty)
    -- Farbe = Wärme, Rand = rutscht
    for i, w in car.wheels do
        local px, py = tx + ((i - 1) % 2) * 34, ty + math.floor((i - 1) / 2) * 52
        ui:rect(px, py, 20, 40, BACK, 5)
        local full = 36 * (1 - clamp(w.wear, 0, 1))
        ui:rect(px + 2, py + 38 - full, 16, full, heat(w.heat), 4)
        if w.flat > 0.3 then ui:rect(px + 2, py + 2, 16, 36, RED, 4) end
        if w.float > 0.25 then ui:frame(px - 2, py - 2, 24, 44, 2, { 0.35, 0.7, 1, 1 }, 6) end
        if w.slip > 1.05 and w.touching then ui:frame(px - 2, py - 2, 24, 44, 2, RED, 6) end
    end
    -- Gas und Bremse
    local bx = tx + 84
    for i, p in { { car.brake, { 1, 0.3, 0.22, 0.95 } }, { car.throttle, { 0.45, 0.95, 0.5, 0.95 } } } do
        ui:rect(bx + (i - 1) * 14, ty, 8, 92, BACK, 3)
        ui:rect(bx + (i - 1) * 14, ty + 92 * (1 - p[1]), 8, 92 * p[1], p[2], 3)
    end
    -- Tank, wenn das Auto einen hat: waagrecht unter Reifen und Pedalen
    if car.tank > 0 then
        local full = clamp(car.fuel / car.tank, 0, 1)
        ui:rect(tx, ty + 104, 106, 7, BACK, 3)
        ui:rect(tx, ty + 104, 106 * full, 7, if full < 0.12 then RED else WHITE, 3)
    end
end
function H.draw(car, o, wide, high)
    o = o or {}
    local x, y = o.x or (wide or ui.width) - 250, o.y or (high or 1080) - 180
    H.dial(car, x, y)
    H.state(car, x - 205, y + 8)
end
return H
