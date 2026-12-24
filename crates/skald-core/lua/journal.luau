-- Tagebuch über dem Spiel: Aufgaben, Tasche, Wissen, Fähigkeiten, Karte, Gesagtes. J.open("quests"), J.close()
-- Zeigt nur Seiten, zu denen das Spiel etwas hat. Mit links und rechts oben wechselt man die Seite.
local U = require("skald/ui")
local Q = require("skald/quests")
local J = { page = "quests", maps = {}, pages = {} }
local GOLD, DIM = { 0.95, 0.78, 0.46, 1 }, { 0.72, 0.71, 0.68, 0.85 }
local chosen = {}
local LOCKED = {
    points = function() return tr("ui.locked_points", nil, "Not enough points") end,
    needs = function() return tr("ui.locked_needs", nil, "Needs another skill first") end,
    full = function() return tr("ui.locked_full", nil, "Mastered") end,
}

local function line(text, style, more) return U.text(text, style, more) end
-- Liste links, Einzelheiten rechts
local function book(rows, detail)
    rows.w, rows.h, rows.gap = 430, 640, 4
    detail.w, detail.h, detail.gap = "grow", 640, 14
    detail.pad = { 8, 34 }
    local rule = U.rule({ tall = true, w = 1, h = 640, thick = 1, color = { 1, 1, 1, 0.12 } })
    return U.row({ w = "grow", gap = 26, U.scroll(rows), rule, U.scroll(detail) })
end
local function entry(page, id, title, o)
    o = o or {}
    return U.button(nil, o.on or function() end, {
        id = page .. "_" .. id,
        w = "grow",
        pad = { 10, 16 },
        gap = 12,
        first = chosen[page] == id,
        focused = function() chosen[page] = id end,
        edge = 0,
        U.icon({ icon = o.icon or "mark", size = 15, color = o.color or GOLD }),
        U.text(title, "small", { w = "grow", color = if o.dim then DIM else nil }),
        if o.note then U.text(o.note, "small", { wrap = false, color = DIM }) else nil,
    })
end
local function pick(page, list)
    for _, e in list do
        if e.id == chosen[page] then return e end
    end
    if list[1] then chosen[page] = list[1].id end
    return list[1]
end
local function nothing(text)
    local center = { w = "grow", h = 640, justify = "center", align = "center" }
    center[1] = line(text, "body", { color = DIM })
    return U.column(center)
end

function J.pages.quests()
    local list = Q.journal()
    local now = pick("quests", list)
    if not now then return nothing(tr("ui.no_quests", nil, "No quests yet")) end
    local rows = {}
    for _, q in list do
        local icon = if q.state == "done" then "check" elseif q.state == "failed" then "cross" else "quest"
        table.insert(rows, entry("quests", q.id, q.title, {
            icon = icon,
            dim = q.state ~= "active",
            color = if q.state == "active" then GOLD else DIM,
            note = if Q.followed == q.id then "●" else nil,
            on = function() if q.state == "active" then Q.follow(q.id) end end,
        }))
    end
    local d = { line(now.title, "heading") }
    for _, s in now.steps do
        local text = s.text .. (if s.of then `  <gold>{s.count} / {s.of}</>` else "")
        local dot = U.icon({ icon = "dot", size = 13, color = GOLD })
        table.insert(d, U.row({ gap = 12, w = "grow", dot, U.text(text, "body", { w = "grow", size = 20 }) }))
    end
    table.insert(d, U.rule({ w = 380, thick = 1 }))
    for _, n in now.notes do
        table.insert(d, line(n, "body", { size = 18, w = "grow", color = { 0.86, 0.85, 0.82, 0.9 } }))
    end
    return book(rows, d)
end
function J.pages.bag()
    local B = require("skald/bag")
    local list = B.list()
    local now = pick("bag", list)
    if not now then return nothing(tr("ui.empty_bag", nil, "You carry nothing")) end
    local rows, kind = {}, nil
    for _, e in list do
        if e.kind ~= kind then
            kind = e.kind
            table.insert(rows, line(tr("ui.kind_" .. kind, nil, kind), "caption", { pad = 6 }))
        end
        table.insert(rows, entry("bag", e.id, e.name, {
            icon = e.icon,
            note = if e.worn then tr("ui.worn", nil, "worn") elseif e.count > 1 then "×" .. e.count else nil,
            on = function() B.use(e.id) end,
        }))
    end
    local d = { line(now.name, "heading"), line(B.text(now.id), "body", { size = 19, w = "grow" }) }
    if now.picture then table.insert(d, 1, U.image({ image = now.picture, h = 260 })) end
    for n, v in B.item(now.id).stats do
        table.insert(d, line(tr("ui.stat_" .. n, nil, n) .. `  <gold>{if v > 0 then "+" else ""}{v}</>`, "small"))
    end
    return book(rows, d)
end
function J.pages.codex()
    local X = require("skald/codex")
    local list = X.list()
    local now = pick("codex", list)
    if not now then return nothing(tr("ui.no_codex", nil, "Nothing discovered yet")) end
    X.read(now.id)
    local rows, group = {}, nil
    for _, e in list do
        if e.group ~= group then
            group = e.group
            if group ~= "" then table.insert(rows, line(group, "caption")) end
        end
        table.insert(rows, entry("codex", e.id, e.title, { icon = "book", note = if e.new then "●" else nil }))
    end
    local d = { line(now.title, "heading"), line(now.text, "body", { size = 19, w = "grow" }) }
    if now.picture then table.insert(d, 1, U.image({ image = now.picture, h = 280 })) end
    return book(rows, d)
end
function J.pages.skills()
    local K = require("skald/skills")
    local grid = { cols = 3, gap = 14, w = "grow" }
    for _, s in K.list() do
        table.insert(grid, U.button(nil, function() K.learn(s.id) end, {
            id = "skill_" .. s.id,
            kind = "column",
            w = "grow",
            pad = 18,
            U.column({
                w = "grow",
                gap = 8,
                line(s.name .. `  <gold>{s.level} / {s.levels}</>`, "small"),
                line(s.text, "small", { size = 14, color = DIM, w = "grow" }),
                line(
                    if s.can then tr("ui.cost", nil, "Cost") .. " " .. s.cost else LOCKED[s.why](),
                    "caption"
                ),
            }),
        }))
    end
    return U.column({
        w = "grow",
        h = 640,
        gap = 20,
        line(tr("ui.points", nil, "Points") .. `  <gold>{K.points()}</>`, "small"),
        U.scroll({ h = 590, w = "grow", U.grid(grid) }),
    })
end
-- J.map({ picture = "map_camp", from = { x, z }, to = { x, z }, who = held }): Bild aus ui/, die Ecken links oben
-- und rechts unten
function J.map(m) J.maps[world.scene] = m end
function J.pages.map()
    local m = J.maps[world.scene]
    if not m then return nothing(tr("ui.no_map", nil, "There is no map of this place")) end
    local w, h = ui:picture(m.picture)
    local k = math.min(1040 / w, 640 / h)
    w, h = w * k, h * k
    return U.column({ w = "grow", h = 640, align = "center", justify = "center", U.custom({
        w = w,
        h = h,
        draw = function(x, y)
            ui:image(m.picture, x, y, w, h, { radius = 3 })
            local at = function(p)
                local right, down = m.to[1] - m.from[1], m.to[2] - m.from[2]
                return x + (p.x - m.from[1]) / right * w, y + (p.z - m.from[2]) / down * h
            end
            for _, t in Q.targets() do
                local px, py = at(t.pos)
                ui:icon("mark", px - 12, py - 12, 24, GOLD, 0.9)
            end
            if m.who and m.who.alive then
                local px, py = at(m.who.pos)
                ui:push({ pivot = { px, py }, turn = -m.who.yaw })
                ui:icon("arrow", px - 12, py - 12, 24, { 1, 1, 1, 1 }, 0.9)
                ui:pop()
            end
        end,
    }) })
end
function J.pages.history()
    local D = require("skald/dialogue")
    if #D.history == 0 then return nothing(tr("ui.no_history", nil, "Nothing has been said yet")) end
    local rows = { w = "grow", h = 640, gap = 10, follow = "end" }
    for i = math.max(#D.history - 60, 1), #D.history do
        local l = D.history[i]
        table.insert(rows, U.row({ w = "grow", gap = 20,
            U.text(l.name, "speaker", { w = 190, align = "end", wrap = false }),
            U.text(l.text, "body", { size = 19, w = "grow", color = if l.choice then GOLD else nil }),
        }))
    end
    return U.scroll(rows)
end

local ORDER = {
    { "quests", function() return tr("ui.page_quests", nil, "Quests") end },
    { "bag", function() return tr("ui.page_bag", nil, "Belongings") end },
    { "skills", function() return tr("ui.page_skills", nil, "Skills") end },
    { "codex", function() return tr("ui.page_codex", nil, "Codex") end },
    { "map", function() return tr("ui.page_map", nil, "Map") end },
    { "history", function() return tr("ui.page_history", nil, "Conversations") end },
}
local function tabs()
    local out = {}
    for _, t in ORDER do
        local has = t[1] == "quests" or t[1] == "history" or t[1] == "map" and J.maps[world.scene] ~= nil
        local kind = if t[1] == "bag" then "item" elseif t[1] == "skills" then "skill" else "codex"
        has = has or t[1] ~= "map" and #_story(kind) > 0
        if has then table.insert(out, t) end
    end
    return out
end
local function turn(by)
    local all = tabs()
    for i, t in all do
        if t[1] == J.page then
            J.page = all[(i - 1 + by) % #all + 1][1]
            return
        end
    end
end
local function build()
    -- Links und rechts wechseln die Seite, wo daneben kein Knopf liegt
    local head = { gap = 34, align = "center", w = "grow", justify = "center" }
    for _, t in tabs() do
        local on = t[1] == J.page
        table.insert(head, U.button(nil, function() J.page = t[1] end, {
            id = "tab_" .. t[1],
            edge = 0,
            pad = { 8, 14 },
            turned = turn,
            U.text(t[2](), "button", { wrap = false, color = if on then GOLD else DIM }),
        }))
    end
    return U.panel({
        w = 1240,
        pad = { 34, 46 },
        gap = 24,
        fill = { 0.022, 0.024, 0.03, 0.93 },
        U.row(head),
        U.rule({ w = "grow", thick = 1, color = { 0.95, 0.78, 0.46, 0.5 } }),
        J.pages[J.page](),
        U.row({
            w = "grow",
            justify = "end",
            gap = 30,
            U.hint("use", tr("ui.choose", nil, "Choose")),
            U.hint("dodge", tr("ui.back", nil, "Back")),
        }),
    })
end
function J.open(page)
    J.page = page or J.page
    U.show("journal", build, { modal = true, pause = true, dim = 0.45, order = 20, rise = 18 })
end
function J.close() U.hide("journal") end
function J.shown() return U.shown("journal") end

return J
