-- Anzeige einer Partie. Jeder Teil ist eine Funktion und darf ersetzt werden, Farben und Größen stehen in `look`.
local shooter = require("skald/shooter")
local arms = require("skald/arms")
local buffs = require("skald/ability/buffs")
local hues = require("skald/match/hues")
local B = {
    look = {
        ink = { 0.94, 0.95, 0.96, 1 }, dim = { 0.80, 0.83, 0.86, 0.62 }, plate = { 0.02, 0.025, 0.03, 0.42 },
        bad = { 1.0, 0.26, 0.18, 1 }, good = { 0.55, 0.95, 0.60, 1 }, armour = { 0.55, 0.78, 1.0, 1 }, edge = 54,
        style = "hud", number = "hud_number",
        -- Trefferzeichen: Sekunden, beim letzten Treffer länger, Größe. 0 = keine
        mark = { secs = 0.22, down = 0.45, size = 1, head = { 1, 0.86, 0.45, 1 } },
        -- Klänge dazu. Wo keiner steht, klingt `hit` höher oder tiefer
        sounds = { hit = "", head = "", armour = "", broke = "", down = "" },
    },
    parts = { "marks", "pings", "sight", "life", "weapon", "tricks", "bag", "ride", "watched", "score", "kills",
        "wounds", "bounds", "ring", "words", "honours", "lobby", "table" },
    -- Was nur zu dem gehört, durch dessen Augen man sieht
    own = { "life", "weapon", "tricks", "bag", "ride", "sight", "wounds", "bounds", "ring" },
    feed = {},
    -- Das Bild, in das gerade gezeichnet wird: Breite und Höhe in Punkten, Kamera, Nummer, Lage und Maßstab
    w = 1920, h = 1080, cam = cam, pane = 1, x = 0, y = 0, k = 1,
}
local L = B.look

-- Was die Anzeige über einen der Spieler hier weiß: Treffer, Richtung von Schaden, Meldung, weiche Werte
function B.mind(p)
    p.hud = p.hud or { hits = {}, from = {} }
    return p.hud
end
-- Kurze Meldung in der Mitte, für einen oder ohne `p` für alle hier
function B.say(g, t, color, p)
    for _, q in if p then { p } else g.locals do
        B.mind(q).note = { t = time.now, text = t, color = color }
    end
end
-- Ort in der Welt → Stelle in diesem Bild, darin zu sehen, vor der Kamera
function B.project(pos)
    local x, y, seen, ahead = ui:project(pos, B.pane)
    return (x - B.x) / B.k, (y - B.y) / B.k, seen, ahead
end

local function with(c, a) return { c[1], c[2], c[3], (c[4] or 1) * a } end
B.with = with
local styles = {}
local function style(n)
    if styles[n] == nil then styles[n] = ui:has_style(n) end
    return if styles[n] then n else "body"
end
-- Schrift: y ist die obere Kante. Gibt die Breite zurück
local function text(x, y, t, size, color, align, o)
    o = o or {}
    return ui:label(x, y, t, {
        style = style(o.number and L.number or L.style), size = size, align = align or 0,
        color = color and with(color, 1),
        shadow = o.shadow or 0.7,
    })
end
B.text = text
local function plate(x, y, w, h, color, r) ui:box(x, y, w, h, { fill = with(color or L.plate, 1), radius = r or 3 }) end
-- Raute, das Zeichen für Orte
local function diamond(x, y, r, color, line)
    ui:push({ x = x, y = y, turn = 45, pivot = { 0, 0 } })
    ui:box(-r, -r, r * 2, r * 2, { fill = color, radius = 2, edge = line and 2 or 0, line = line })
    ui:pop()
end
local function clock(t)
    t = math.max(0, math.ceil(t))
    return string.format("%d:%02d", t // 60, t % 60)
end

-- Fadenkreuz: vier Striche, so weit auseinander wie die Streuung
function B.sight(g, p)
    local s = p.s
    local m = B.mind(p)
    if not p.alive or p.eyes and p.eyes.busy then return end
    local w = arms.now(s.arms)
    if not w then return end
    local cx, cy = B.w / 2, B.h / 2
    local a = s.arms
    local hide = if s.first and w.kind == "ray" then smooth(clamp(a.aim * 1.6, 0, 1)) else 0
    if s.s.runs then hide = math.max(hide, 0.7) end
    local k = 1 - hide
    if k > 0.02 and a.reload <= 0 then
        -- Wie weit der Rand der Streuung auf diesem Bild von der Mitte weg ist
        local ahead = vector.normalize(B.cam.target - B.cam.pos)
        local aside = vector.normalize(vector.cross(ahead, UP)) * math.tan(math.rad(s:spread()))
        local r = clamp(math.abs(B.project(B.cam.pos + (ahead + aside) * 10) - cx), 5, 200)
        m.gap = damp(m.gap or r, r, 22, time.real_dt)
        r = m.gap
        local c, back = with(L.ink, 0.92 * k), { 0, 0, 0, 0.5 * k }
        local len = if w.kind == "blade" then 0 else 9
        if len > 0 then
            for _, d in { { 1, 0 }, { -1, 0 }, { 0, 1 }, { 0, -1 } } do
                local x, y = cx + d[1] * r, cy + d[2] * r
                ui:line(x, y, x + d[1] * len, y + d[2] * len, 4.4, back)
                ui:line(x, y, x + d[1] * len, y + d[2] * len, 2, c)
            end
        end
        ui:ring(cx, cy, 2.4, 2.4, 1, back)
        ui:ring(cx, cy, 1.5, 1.5, 1, c)
    end
    if a.reload > 0 and a.whole > 0 then
        ui:ring(cx, cy, 20, 3, 1, { 0, 0, 0, 0.35 })
        ui:ring(cx, cy, 20, 3, 1 - a.reload / a.whole, L.ink)
    end
    B.hits(m, cx, cy)
end
-- Treffer: ein kurzes Kreuz, länger je mehr es war. Kopf golden und dick, in die Rüstung bläulich, ein Ring, wenn sie
-- zerbricht, rot beim letzten
function B.hits(m, cx, cy)
    local o = L.mark
    for i = #m.hits, 1, -1 do
        local h = m.hits[i]
        local secs = if h.down then o.down else o.secs
        local t = if secs > 0 then (time.now - h.t) / secs else 1
        if t >= 1 or t < 0 then
            table.remove(m.hits, i)
            continue
        end
        local color = if h.down then L.bad elseif h.head then o.head elseif h.plate then L.armour else L.ink
        local c, back = with(color, 1 - t * t), { 0, 0, 0, 0.4 * (1 - t * t) }
        local wide = if h.head or h.down then 3.4 else 2.4
        local r0, r1 = (8 + t * 6) * o.size, (8 + t * 6 + (9 + t * 3) * (h.k or 1)) * o.size
        for _, d in { { 0.7, 0.7 }, { -0.7, 0.7 }, { 0.7, -0.7 }, { -0.7, -0.7 } } do
            local x0, y0, x1, y1 = cx + d[1] * r0, cy + d[2] * r0, cx + d[1] * r1, cy + d[2] * r1
            ui:line(x0, y0, x1, y1, wide + 1.8, back)
            ui:line(x0, y0, x1, y1, wide, c)
        end
        if h.broke then ui:ring(cx, cy, (22 + t * 14) * o.size, 2.4, 1, with(L.armour, 1 - t)) end
    end
end

-- Leben und Rüstung unten links
function B.life(g, p)
    local s = p.s
    local m = B.mind(p)
    local x, y = L.edge, B.h - L.edge
    local hp = math.max(0, math.ceil(s.f.hp))
    local low = s.f.hp / s.f.max_hp
    local c = if low < 0.3 then L.bad else L.ink
    ui:gradient(0, y - 90, 460, 144, { 0, 0, 0, 0.42 }, { 0, 0, 0, 0 }, false)
    text(x, y - 46, `{hp}`, 46, c, 0, { number = true })
    local bx, bw = x + 112, 214
    plate(bx, y - 17, bw, 9, { 0, 0, 0, 0.5 }, 2)
    m.slow = damp(m.slow or s.f.hp, s.f.hp, 5, time.real_dt)
    if m.slow < s.f.hp then m.slow = s.f.hp end
    ui:box(bx, y - 17, bw * clamp(m.slow / s.f.max_hp, 0, 1), 9, { fill = { 1, 0.75, 0.5, 0.75 }, radius = 2 })
    ui:box(bx, y - 17, bw * clamp(low, 0, 1), 9, { fill = c, radius = 2 })
    if s.armour > 0 then
        plate(bx, y - 30, bw, 6, { 0, 0, 0, 0.5 }, 2)
        ui:box(bx, y - 30, bw * clamp(s.s.armour / s.armour, 0, 1), 6, { fill = L.armour, radius = 2 })
    end
    local ix = bx
    for _, b in s.u.s.buffs do
        local title = buffs.sheet(b).title
        if title == "" then title = b.name end
        text(ix, y - 60, title, 15, L.armour)
        ix += ui:size(title, { style = style(L.style), size = 15 }) + 14
    end
end

-- Magazin und Waffen unten rechts
function B.weapon(g, p)
    local a = p.s.arms
    local w = arms.now(a)
    if not w then return end
    local x, y = B.w - L.edge, B.h - L.edge
    ui:gradient(B.w - 460, y - 90, 460, 144, { 0, 0, 0, 0 }, { 0, 0, 0, 0.42 }, false)
    if w.magazine > 0 then
        local n, all = a.mags[a.at], a.stock[a.at]
        local rest = if all < 0 then "∞" else `{all}`
        local rw = ui:size(rest, { style = style(L.number), size = 24 })
        text(x, y - 27, rest, 24, L.dim, 1, { number = true })
        local low = n <= w.magazine * 0.25
        text(x - rw - 16, y - 46, `{n}`, 46, if low then L.bad else L.ink, 1, { number = true })
    end
    text(x, y - 74, w.title, 19, L.ink, 1)
    -- Alle Waffen als Striche, die in der Hand leuchtet
    local n = #a.list
    for i = 1, n do
        local on = i == a.at
        ui:box(x - (n - i + 1) * 30, y + 8, 24, 4, { fill = if on then L.ink else with(L.dim, 0.5), radius = 1 })
    end
end

-- Fähigkeiten in der Mitte unten
function B.tricks(g, p)
    local list = p.s.kit.abilities or {}
    if #list == 0 then return end
    local size, gap = 52, 14
    local x = B.w / 2 - (#list * (size + gap) - gap) / 2
    local y = B.h - L.edge - size
    for i, n in list do
        local k = shooter.ability.load(n)
        local left = p.s.u:left(n)
        local cool = p.s.u.s.cool[n]
        local ready = cool and cool.n > 0
        plate(x, y, size, size, L.plate, 4)
        local c = if ready then L.ink else with(L.dim, 0.7)
        if k.icon ~= "" then ui:icon(k.icon, x + 11, y + 8, size - 22, c, 0.5) end
        if not ready and k.cooldown > 0 then
            local q = clamp(left / k.cooldown, 0, 1)
            ui:box(x, y + size * (1 - q), size, size * q, { fill = { 0, 0, 0, 0.45 }, radius = 3 })
            text(x + size / 2, y + 16, `{math.ceil(left)}`, 20, L.ink, 0.5, { number = true })
        end
        ui:box(x, y + size - 3, size, 3, { fill = if ready then L.good else with(L.dim, 0.3), radius = 1 })
        local key = ui:key(`ability_{i}`)
        text(x + size / 2, y + size + 6, key, 14, L.dim, 0.5)
        x += size + gap
    end
end

-- Woher Schaden kam: Bögen um die Mitte. Wenig Leben: roter Rand
function B.wounds(g, p)
    local m = B.mind(p)
    local cx, cy = B.w / 2, B.h / 2
    local see = yaw_to(B.cam.pos, B.cam.target)
    for i = #m.from, 1, -1 do
        local h = m.from[i]
        local t = (time.now - h.t) / 1.1
        if t >= 1 or t < 0 then
            table.remove(m.from, i)
            continue
        end
        local a = math.rad(wrap(yaw_to(p.e.pos, h.pos) - see))
        local c = with(L.bad, (1 - t) * h.k)
        local last
        for j = -5, 5 do
            local b = a + j * 0.055
            local x, y = cx - math.sin(b) * 215, cy - math.cos(b) * 215
            if last then ui:line(last[1], last[2], x, y, 7 - math.abs(j), c) end
            last = { x, y }
        end
    end
    local low = if p.alive then clamp(1 - p.s.f.hp / p.s.f.max_hp / 0.35, 0, 1) else 0
    m.red = damp(m.red or 0, low * (0.8 + 0.2 * math.sin(time.now * 5)), 6, time.real_dt)
    if m.red > 0.01 then
        local c, none = { 0.45, 0.01, 0.0, 0.55 * m.red }, { 0.45, 0.01, 0, 0 }
        ui:gradient(0, 0, B.w, 200, c, none, true)
        ui:gradient(0, B.h - 200, B.w, 200, none, c, true)
        ui:gradient(0, 0, 240, B.h, c, none, false)
        ui:gradient(B.w - 240, 0, 240, B.h, none, c, false)
    end
end

local tools = { plate = plate, style = style, diamond = diamond, clock = clock }
require("skald/match/board/places")(B, tools)
require("skald/match/board/talk")(B, tools)
require("skald/match/board/ride")(B, tools)
require("skald/match/board/bounds")(B)
require("skald/match/board/ring")(B, tools)
require("skald/match/board/bag")(B, tools)
require("skald/match/board/hall")(B, tools)
require("skald/match/board/watch")(B)
require("skald/match/board/heard")

local function one(g, p)
    if not p.e.alive then return end
    if p.s.seat then p.s.seat.draw(B.w, B.h) end
    local away = p.eyes and p.eyes.busy
    for _, n in B.parts do
        if g.s.phase == "lobby" and n ~= "lobby" and n ~= "table" then continue end
        if B.hides(p, n) then continue end
        if away and table.find(B.own, n) then continue end
        if not p.alive and (n == "ride" or n == "life" or n == "weapon" or n == "tricks") then continue end
        B[n](g, p)
    end
end
-- Jedem, der hier sitzt, seine Anzeige. Auf einem geteilten Bildschirm kleiner, damit in jedes Bild alles passt
function B.draw(g)
    hues.look(L)
    if g.viewer then
        B.cam, B.pane, B.x, B.y, B.k, B.w, B.h = cam, 1, 0, 0, 1, ui.width, 1080
        return B.audience(g, g.viewer)
    end
    for _, p in g.locals do
        local seat = p.s.seat
        B.cam, B.pane = if seat then seat.cam else cam, if seat then seat.pane else 1
        if cam.views < 2 then
            B.x, B.y, B.k, B.w, B.h = 0, 0, 1, ui.width, 1080
            one(g, p)
            continue
        end
        local x, y, w, h = ui:view(B.pane)
        local k = clamp(math.sqrt(w * h / (ui.width * 1080)) * 1.25, 0.5, 1)
        B.x, B.y, B.k, B.w, B.h = x, y, k, w / k, h / k
        ui:clip(x, y, w, h)
        ui:push({ x = x, y = y, scale = k, pivot = { 0, 0 } })
        one(g, p)
        ui:pop()
        ui:pop()
    end
end
require("skald/match/news")(B)
return B
