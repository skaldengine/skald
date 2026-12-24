-- Anzeigen im Spiel: verfolgte Aufgabe, Meldungen, Kompass und Zeiger auf Ziele. H.show = { … } schaltet einzeln ab.
local U = require("skald/ui")
local M = require("skald/motion")
local Q = require("skald/quests")
local panes = require("skald/panes")
local H = { show = { objective = true, toasts = true, compass = true, markers = true, hint = true }, alpha = 1 }
local marks = Q.marks
local GOLD = U.color.accent
local hint = nil

-- Eigener Zeiger: H.mark("camp", { pos = v3(…) oder Ding, icon = "star", color = …, name = "Lager" }), nil entfernt ihn
function H.mark(name, m) marks[name] = m end
-- Kurzer Hinweis unten: H.hint("use", "Talk to Mara"). Gilt nur, solange er in jedem Bild gerufen wird
function H.hint(action, text) hint = { action = action, text = text, at = M.now } end

local function faded(c, a) return { c[1], c[2], c[3], (c[4] or 1) * a } end
local function targets()
    local out = {}
    for _, t in Q.targets() do
        local color = if t.optional then { 0.75, 0.78, 0.8, 1 } else GOLD
        table.insert(out, { pos = t.pos, icon = "mark", color = color, quest = true })
    end
    if Q.way then table.insert(out, { pos = Q.way, icon = "pin", color = { 0.62, 0.82, 1, 1 } }) end
    for name, m in marks do
        -- Sein Ding ist fort, also auch der Zeiger darauf
        if type(m.pos) == "userdata" and not m.pos.alive then
            marks[name] = nil
            continue
        end
        local pos = if type(m.pos) == "userdata" then m.pos.pos else m.pos
        local color = m.color or { 0.9, 0.9, 0.9, 1 }
        table.insert(out, { pos = pos, icon = m.icon or "dot", color = color, name = m.name, far = m.far })
    end
    return out
end

-- Kompass: Himmelsrichtungen und Ziele auf einem Streifen, zum Rand hin blasser
local DIRS = {
    { 0, function() return tr("compass.N", nil, "N") end },
    { 90, function() return tr("compass.E", nil, "E") end },
    { 180, function() return tr("compass.S", nil, "S") end },
    { -90, function() return tr("compass.W", nil, "W") end },
}
local function compass(v, list, a)
    local span, y = 150, v.y + 46
    local wide = math.min(520, v.w - 80)
    local x, from = v.x + v.w / 2, v.cam.pos
    local yaw = -yaw_to(from, v.cam.target)
    -- Oben etwas dunkler, sonst verschwindet der Streifen vor Schnee und hellem Himmel
    ui:gradient(v.x, v.y, v.w, 150, { 0, 0, 0, 0.42 * a }, { 0, 0, 0, 0 })
    ui:gradient(x - wide / 2, y + 17, wide / 2, 1, { 1, 1, 1, 0 }, { 1, 1, 1, 0.35 * a }, false)
    ui:gradient(x, y + 17, wide / 2, 1, { 1, 1, 1, 0.35 * a }, { 1, 1, 1, 0 }, false)
    local at = function(deg)
        local d = wrap(deg - yaw)
        return x + d / span * wide, clamp((span / 2 - math.abs(d)) / 22, 0, 1), d
    end
    for i = 0, 23 do
        local px, k = at(i * 15)
        if k > 0 and i % 6 ~= 0 then
            local h = if i % 3 == 0 then 7 else 4
            ui:rect(px - 0.6, y + 17 - h, 1.2, h, { 1, 1, 1, 0.4 * k * a })
        end
    end
    for _, d in DIRS do
        local px, k = at(d[1])
        if k > 0 then
            local o = { style = "caption", size = 14, align = 0.5, spacing = 0, alpha = k * a }
            o.color = { 1, 0.97, 0.9, 1 }
            ui:label(px, y - 4, d[2](), o)
        end
    end
    for _, t in list do
        local deg = -yaw_to(from, t.pos)
        local px, k, d = at(deg)
        if k <= 0 then px, k = x + (if d < 0 then -1 else 1) * wide / 2, 0.6 end
        ui:icon(t.icon, px - 9, y + 20, 18, faded(t.color, k * a), 0.6)
    end
end
-- Zeiger im Bild. Was hinter der Kamera oder außerhalb liegt, klebt am Rand
local function markers(v, list, a)
    local cx, cy = v.x + v.w / 2, v.y + v.h / 2
    local rx, ry = v.w / 2 - 90, 400 * v.h / 1080
    for i, t in list do
        -- In einem flachen Bild zählt der Weg darin, und solange das Ziel zu sehen ist, sagt niemand, wie weit es ist
        local eye = v.cam.pos
        if canvas.active then eye = v3(eye.x, eye.y, t.pos.z) end
        local far = vector.magnitude(t.pos - eye)
        if far < 3.2 or t.far and far > t.far then continue end
        local up = t.pos + UP * 2.15
        local x, y, _, ahead = ui:project(up, v.n)
        if not ahead then
            x, y = cx - (x - cx) * 50, v.y + v.h
        end
        local k = math.max(math.abs(x - cx) / rx, math.abs(y - cy) / ry)
        local edge = k > 1
        if edge then
            x, y = cx + (x - cx) / k, cy + (y - cy) / k
        end
        local s = 20 + M.spring(`marker{v.n}.{i}`, if edge then 6 else 0, 10)
        local near = clamp((far - 3.2) / 2, 0, 1)
        -- Mitten im Bild stört ein Zeiger, dort wird er blasser
        local mid = clamp(vector.magnitude(v3(x - cx, y - cy, 0)) / 170, 0.35, 1)
        local c = faded(t.color, a * near * mid)
        ui:icon(t.icon, x - s / 2, y - s / 2, s, c, 0.7)
        ui:label(x, y + s / 2 + 7, `{math.floor(far + 0.5)} m`, { style = "small", size = 12, align = 0.5, color = c })
        if t.name then ui:label(x, y - s / 2 - 22, t.name, { style = "small", size = 13, align = 0.5, color = c }) end
    end
end
local function objective(a)
    local id = Q.followed
    if not id or Q.state(id) ~= "active" then return end
    local rows = {
        w = 560,
        gap = 7,
        align = "start",
        U.row({
            gap = 10,
            align = "center",
            U.icon({ icon = "quest", size = 17, color = GOLD }),
            U.text(Q.title(id), "speaker", { wrap = false }),
        }),
    }
    for _, s in Q.steps(id) do
        local text = s.text
        if s.of then text ..= `  <gold>{s.count} / {s.of}</>` end
        if s.optional then text ..= "  <dim>" .. tr("ui.optional", nil, "optional") .. "</>" end
        table.insert(rows, U.row({
            id = s.id,
            gap = 10,
            pad = { 0, 0, 0, 3 },
            enter = { x = -18, time = 0.45 },
            U.icon({ icon = "dot", size = 11, color = { 1, 1, 1, 0.5 } }),
            U.text(text, "small", { w = 520 }),
        }))
        if s.hint and H.show.hint then
            local o = { w = 460, size = 14, enter = { time = 0.8 } }
            table.insert(rows, U.text("<dim>" .. s.hint .. "</>", "small", o))
        end
    end
    local n = U.column(rows)
    n.alpha = a
    U.draw(n, { anchor = "top left", margin = 56, layer = "objective" })
end
-- Meldungen, eine nach der anderen
local HEAD = {
    new = function() return tr("ui.quest_new", nil, "New quest") end,
    done = function() return tr("ui.quest_done", nil, "Quest complete") end,
    failed = function() return tr("ui.quest_failed", nil, "Quest failed") end,
    item = function() return tr("ui.item_new", nil, "Received") end,
    codex = function() return tr("ui.codex_new", nil, "Codex") end,
    recipe = function() return tr("ui.recipe_new", nil, "New recipe") end,
    place = function() return tr("ui.place_new", nil, "Discovered") end,
}
function H.toast(kind, text) table.insert(Q.toasts, { kind = kind, text = text, t = 0 }) end
local function toasts(a)
    while Q.toasts[1] and Q.toasts[1].kind == "step" do
        table.remove(Q.toasts, 1)
    end
    local t = Q.toasts[1]
    if not t or a < 0.5 then return end
    t.t += M.dt
    local quest = t.kind == "new" or t.kind == "done" or t.kind == "failed"
    local long = if quest or t.kind == "place" then 4.2 else 2.6
    if t.t > long then
        table.remove(Q.toasts, 1)
        return
    end
    local k = smooth(math.min(t.t / 0.5, (long - t.t) / 0.6))
    local head = HEAD[t.kind]
    local small = long < 3
    local color = if t.kind == "failed" then U.color.bad else GOLD
    local o = { style = "caption", align = 0.5, alpha = k, color = color }
    local size = if small then 22 else 34
    local big = { style = "heading", size = size, align = 0.5, alpha = k, shadow = 0.9 }
    panes.each(function(v)
        local x, y = v.x + v.w / 2, v.y + (if small then 200 else 214) * v.h / 1080
        ui:label(x, y, head(), o)
        local w = ui:label(x, y + 34, t.text, big)
        local r = (w / 2 + 60) * k
        local line = y + 34 + size + 20
        ui:gradient(x - r, line, r, 1.5, faded(GOLD, 0), faded(GOLD, 0.8 * k), false)
        ui:gradient(x, line, r, 1.5, faded(GOLD, 0.8 * k), faded(GOLD, 0), false)
    end)
end
on("item", function(e)
    -- Beim Händler und an der Truhe sieht man es selbst
    if e.change > 0 and not U.busy() then
        local B = require("skald/bag")
        -- Geld kommt ständig, das zeigt das Spiel selbst
        if e.id == B.rules.money then return end
        H.toast("item", B.name(e.id) .. (if e.change > 1 then ` ×{e.change}` else ""))
    end
end)
on("codex", function(e) H.toast("codex", e.title) end)
on("place", function(e) H.toast("place", e.name) end)
on("recipe", function(e) if e.whose == "" then H.toast("recipe", require("skald/bag").name(e.item)) end end)

on_draw(function()
    local story = require("skald/story")
    local D = require("skald/dialogue")
    local busy = D.active or story.active or story.bars > 0.05 or U.busy() or H.hidden
    local a = M.spring("hud", if busy then 0 else 1, 9, 0) * H.alpha * world.fade
    toasts(if not H.show.toasts or story.active or U.busy() then 0 else 1)
    if a > 0.01 then
        local list = if H.show.compass or H.show.markers then targets() else {}
        panes.each(function(v)
            if H.show.markers then markers(v, list, a) end
            if H.show.compass and not canvas.active then compass(v, list, a) end
        end)
        if H.show.objective then objective(a) end
    end
    local h = M.spring("hud.hint", if hint and M.now - hint.at < 0.1 and not busy then 1 else 0, 16, 0)
    if hint and h > 0.01 then
        local text = "<key:" .. hint.action .. ">  " .. hint.text
        ui:label(ui.width / 2, 880 + (1 - h) * 10, text, { style = "button", align = 0.5, alpha = h, shadow = 1 })
    end
end, 20)

return H
