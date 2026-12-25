-- Tagebuch über dem Spiel: Aufgaben, Tasche, Herstellen, Fähigkeiten, Karte, Wissen, Erfolge, Gesagtes.
-- J.open("quests"), J.close(). Zeigt nur Seiten, zu denen das Spiel etwas hat, Q und E oder LB und RB blättern.
local U = require("skald/ui")
local P = require("skald/ui/pieces")
local Q = require("skald/quests")
local J = { page = "quests", maps = {}, pages = {} }
local C = U.color
local GOLD, DIM = C.accent, C.dim
local chosen = {}

local function line(text, style, more) return U.text(text, style, more) end
-- Liste links, Einzelheiten rechts
local function book(rows, detail)
    rows.w, rows.h, rows.gap = 430, 600, 4
    detail.w, detail.h, detail.gap = "grow", 600, 14
    detail.pad = { 8, 34 }
    local rule = U.rule({ tall = true, w = 1, h = 600, thick = 1, color = C.faint })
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
    local center = { w = "grow", h = 600, justify = "center", align = "center" }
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
function J.pages.bag() return require("skald/bag/page").body("journal") end
function J.pages.craft() return require("skald/craft/page").body("journal") end
function J.pages.skills() return require("skald/skills/page").body("journal") end
function J.pages.map() return require("skald/map/page").body("journal") end
function J.pages.feats() return require("skald/feats/page").body("journal") end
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
-- Ohne maps/<szene>.toml: J.map({ picture = "map_camp", from = { x, z }, to = { x, z }, who = held }), Bild aus
-- ui/, die Ecken links oben und rechts unten
function J.map(m)
    local map = require("skald/map")
    local old = J.maps[world.scene]
    map.figure, J.maps[world.scene] = m.who, m
    if not old or old.picture ~= m.picture then map.define({ picture = m.picture, from = m.from, to = m.to }) end
end
function J.pages.history()
    local D = require("skald/dialogue")
    if #D.history == 0 then return nothing(tr("ui.no_history", nil, "Nothing has been said yet")) end
    local rows = { w = "grow", h = 600, gap = 10, follow = "end" }
    for i = math.max(#D.history - 60, 1), #D.history do
        local l = D.history[i]
        table.insert(rows, U.row({ w = "grow", gap = 20,
            U.text(l.name, "speaker", { w = 190, align = "end", wrap = false }),
            U.text(l.text, "body", { size = 19, w = "grow", color = if l.choice then GOLD else nil }),
        }))
    end
    return U.scroll(rows)
end

local function any(kind) return function() return #_story(kind) > 0 end end
-- Seiten: Name, Überschrift, gibt es sie hier? Ein Spiel darf eigene anhängen, ihr Inhalt steht in J.pages[name]
J.tabs = {
    { "quests", function() return tr("ui.page_quests", nil, "Quests") end },
    { "bag", function() return tr("ui.page_bag", nil, "Belongings") end, any("item") },
    { "craft", function() return tr("ui.page_craft", nil, "Crafting") end, function()
        for _, id in _story("recipe") do
            if not _story("recipe", id).at then return true end
        end
        return false
    end },
    { "skills", function() return tr("ui.page_skills", nil, "Skills") end, any("skill") },
    { "map", function() return tr("ui.page_map", nil, "Map") end, function()
        return J.maps[world.scene] ~= nil or _story("map", world.scene) ~= nil
    end },
    { "codex", function() return tr("ui.page_codex", nil, "Codex") end, any("codex") },
    { "feats", function() return tr("ui.page_feats", nil, "Achievements") end, any("feat") },
    { "history", function() return tr("ui.page_history", nil, "Conversations") end },
}
-- Welche es gibt, ändert sich nicht, solange die Seite offen ist
local open = {}
local function turn(by)
    for i, t in open do
        if t[1] == J.page then
            J.page = open[(i - 1 + by) % #open + 1][1]
            return
        end
    end
    J.page = open[1][1]
end
local FEET = {
    bag = function() return require("skald/bag/page").foot() end,
    craft = function() return P.refusal() or require("skald/bag/pieces").load(require("skald/bag").mine) end,
    skills = function() return require("skald/skills/page").foot() end,
    map = function() return require("skald/map/page").foot() end,
}
local function build()
    -- Links und rechts wechseln die Seite, wo daneben kein Knopf liegt
    local head = { gap = 6, align = "center" }
    for _, t in open do
        local on = t[1] == J.page
        table.insert(head, U.button(nil, function() J.page = t[1] end, {
            id = "tab_" .. t[1],
            edge = 0,
            pad = { 8, 13 },
            turned = turn,
            U.text(t[2](), "small", { wrap = false, size = 18, color = if on then GOLD else DIM }),
        }))
    end
    local hints = { { "menu_back", tr("ui.close", nil, "Close") } }
    if J.page == "map" then
        hints = require("skald/map/page").hints()
    elseif J.page == "quests" then
        table.insert(hints, 1, { "menu_ok", tr("ui.follow", nil, "Follow") })
    end
    local foot = FEET[J.page]
    return P.page({ tabs = U.row(head), hints = hints, foot = foot and foot(), J.pages[J.page]() })
end
function J.open(page)
    J.page = page or J.page
    open = {}
    for _, t in J.tabs do
        if not t[3] or t[3]() then table.insert(open, t) end
    end
    P.forget("journal")
    local alone = require("skald/act").send == nil
    U.show("journal", build, { modal = true, pause = alone, dim = 0.45, order = 20, rise = 18, page = turn })
end
function J.close() U.hide("journal") end
function J.shown() return U.shown("journal") end

return J
