-- Die große Karte: links sie selbst, rechts Ziele und Orte. Wer einen Ort wählt, sieht ihn in der Mitte, Bestätigen
-- setzt den Wegpunkt. Mit der Maus geht das auch auf der Karte selbst.
local U = require("skald/ui")
local P = require("skald/ui/pieces")
local M = require("skald/motion")
local Q = require("skald/quests")
local act = require("skald/act")
local map = require("skald/map")
local C = U.color
local X = { zoom = 1 }
local WIDE, HIGH = 780, 600
-- Der gezeigte Ausschnitt, für den Mauszeiger
local shown = nil

local function same(a, b) return a and b and vector.magnitude(flat(a - b)) < 0.5 end
local function toggle(p) map.mark(if same(Q.way, p) then nil else p) end
local function list()
    local out = {}
    local e = map.who()
    if e then table.insert(out, { id = "you", name = tr("ui.you", nil, "You"), pos = e.pos, icon = "arrow" }) end
    for i, t in Q.targets() do
        local name = if Q.followed then Q.title(Q.followed) else ""
        table.insert(out, { id = "quest" .. i, name = name, pos = t.pos, icon = "quest" })
    end
    for _, p in map.places() do
        table.insert(out, p)
    end
    return out
end
local function draw(at)
    return function(x, y, w, h)
        local d = map.desc()
        local sx, sz = d.to[1] - d.from[1], d.to[2] - d.from[2]
        local zoom = M.spring("map.zoom", X.zoom, 9)
        -- Bildpunkte je Meter, und wie viel davon in den Kasten passt
        local k = math.min(w / sx, h / sz) * zoom
        local mw, mh = math.min(w, sx * k), math.min(h, sz * k)
        local hu, hv = mw / k / sx / 2, mh / k / sz / 2
        local u, v = 0.5, 0.5
        if at then u, v = map.uv(at) end
        u = M.spring("map.u", clamp(u, hu, 1 - hu), 8)
        v = M.spring("map.v", clamp(v, hv, 1 - hv), 8)
        u, v = clamp(u, hu, 1 - hu), clamp(v, hv, 1 - hv)
        local px, py = x + (w - mw) / 2, y + (h - mh) / 2
        local uv = { u - hu, v - hv, u + hu, v + hv }
        shown = { (px - x) / w, (py - y) / h, mw / w, mh / h, uv }
        map.paint(px, py, mw, mh, uv, { icon = 24, names = zoom > 1.5 })
        ui:box(px, py, mw, mh, { line = U.faded(C.accent, 0.35), edge = 1, radius = 3 })
        local way = Q.way and at and same(Q.way, at)
        if at and not way then
            local cu, cv = map.uv(at)
            local r = 17 + 2 * math.sin(M.now * 4)
            local cx, cy = px + (cu - uv[1]) / (uv[3] - uv[1]) * mw, py + (cv - uv[2]) / (uv[4] - uv[2]) * mh
            ui:ring(cx, cy, r, 2, 1, C.accent)
        end
    end
end
local function zoom() X.zoom = if X.zoom >= 4 then 1 else X.zoom * 2 end
-- Bestätigen auf der Karte: mit der Maus dort, wohin sie zeigt, sonst näher heran
local function pressed()
    local s, x = U.focus.now(), input.pointer_x
    if not (x and s and shown and input:pressed("menu_click")) then return zoom() end
    local u = ((x - s.left) / s.wide - shown[1]) / shown[3]
    local v = ((input.pointer_y - s.top) / s.high - shown[2]) / shown[4]
    if u < 0 or v < 0 or u > 1 or v > 1 then return end
    local uv = shown[5]
    toggle(map.pos(uv[1] + (uv[3] - uv[1]) * u, uv[2] + (uv[4] - uv[2]) * v))
end
function X.body(page)
    if not map.has() then return P.nothing(tr("ui.no_map", nil, "There is no map of this place"), HIGH) end
    local all, chosen = list(), P.chosen(page)
    local now = all[1]
    for _, p in all do
        if p.id == chosen then now = p end
    end
    local you = map.who()
    local rows = { w = "grow", h = 420, gap = 4 }
    for _, p in all do
        local far = if you and p.id ~= "you"
            then `{math.floor(vector.magnitude(flat(p.pos - you.pos)) + 0.5)} m`
            else nil
        local row = {
            id = "place_" .. p.id,
            item = p.id,
            first = p.id == "you",
            w = "grow",
            pad = { 9, 12 },
            gap = 12,
            edge = 0,
            more = zoom,
            U.icon({ icon = p.icon, size = 18, color = if p.icon == "quest" then C.accent else C.text }),
            U.text(p.name, "small", { w = "grow" }),
        }
        if same(Q.way, p.pos) then table.insert(row, U.icon({ icon = "pin", size = 16, color = C.accent })) end
        if far then table.insert(row, U.text(far, "small", { wrap = false, color = C.dim, size = 14 })) end
        table.insert(rows, U.button(nil, function()
            if p.id ~= "you" then toggle(p.pos) end
        end, row))
    end
    local side = U.column({ w = "grow", h = HIGH, gap = 16, U.scroll(rows) })
    if now and now.text and now.text ~= "" then
        table.insert(side, U.rule({ w = "grow", thick = 1 }))
        table.insert(side, U.text(now.text, "body", { w = "grow", size = 17, color = C.dim }))
    end
    return U.row({
        w = "grow",
        gap = 26,
        U.custom({
            id = "map", w = WIDE, h = HIGH, on = pressed, more = zoom, draw = draw(now and now.pos),
        }),
        side,
    })
end
function X.foot()
    local d = map.desc()
    if not d or d.fog <= 0 then return nil end
    local share = math.floor(map.explored() * 100 + 0.5)
    return U.text(`{tr("ui.explored", nil, "Explored")}  <gold>{share} %</>`, "small", { wrap = false })
end
X.hints = function()
    return {
        { "menu_ok", tr("ui.waypoint", nil, "Waypoint") },
        { "menu_more", tr("ui.zoom", nil, "Zoom") },
        { "menu_back", tr("ui.close", nil, "Close") },
    }
end
function X.open()
    P.forget("map")
    U.show("map", function()
        local title = map.title()
        return P.page({
            title = if title ~= "" then title else tr("ui.page_map", nil, "Map"),
            foot = X.foot(),
            hints = X.hints(),
            X.body("map"),
        })
    end, { modal = true, pause = act.send == nil, dim = 0.45, order = 20, rise = 18 })
end
function X.close() U.hide("map") end

return X
