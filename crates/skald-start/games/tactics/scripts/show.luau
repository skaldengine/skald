-- What one sees of a turn: colours of the squares, health over the heads, the numbers of a figure.
local board = require("skald/board")
local health = require("skald/health")
local field = require("field")
local WALK, HIT, HEAL = { 0.30, 0.62, 1.5, 0.75 }, { 1.7, 0.22, 0.14, 0.85 }, { 0.3, 1.4, 0.5, 0.8 }
local OURS, THEIRS = { 0.4, 0.8, 1, 1 }, board.style.bad
local M = {}
local mark = nil -- the ring under the chosen one

function M.squares()
    for _, e in field.tiles do
        e.tint = { 1, 1, 1, 0 }
    end
    local u = field.chosen
    mark = mark or world:spawn({ model = "mark", scale = 0.70, glow = 2.4, rt = false })
    mark.visible = u ~= nil
    if field.busy then return end
    if not u then
        -- Nobody chosen: what the one under the ring could reach
        local o = field.cell and field.at(field.cell.x, field.cell.z)
        if not o or o.ours then return end
        for _, c in field.reach(o) do
            field.tile(c.x, c.z).tint = { 1.3, 0.75, 0.3, 0.6 }
        end
        return
    end
    for _, c in field.reach(u) do
        if c.steps > 0 then field.tile(c.x, c.z).tint = WALK end
    end
    if u.acted then return end
    for _, t in field.alive() do
        local want = if t.ours == u.ours then u.d.heal and t ~= u and field.hurt(t) > 0 else true
        if want and field.spot(u, t) then field.tile(t.x, t.z).tint = if t.ours then HEAL else HIT end
    end
end
-- Health over every head, and how much of it the chosen one would take
function M.health(waiting)
    local c = field.cell
    if mark and field.chosen then mark.pos = field.chosen.e.pos + UP * 0.012 end
    for _, u in field.alive() do
        local h = health.of(u.e)
        local x, y, seen = ui:project(u.e.pos + UP * 2.05 * u.e.scale)
        if not seen then continue end
        local w = h.max * 5
        ui:rect(x - w / 2 - 2, y - 5, w + 4, 10, { 0, 0, 0, 0.65 }, 3)
        ui:rect(x - w / 2, y - 3, w * h.k, 6, if u.ours then OURS else THEIRS, 2)
        local by = field.chosen
        local aimed = by and by ~= u and not by.acted and c and c.x == u.x and c.z == u.z
        if aimed and by.ours ~= u.ours and field.spot(by, u) then
            local lose = field.effect(by, u) / h.max * w
            local a = 0.55 + 0.45 * math.sin(time.now * 9)
            ui:rect(x - w / 2 + w * h.k - lose, y - 3, lose, 6, { 1, 1, 1, a }, 2)
        end
        if u.ours and u.acted and waiting then ui:icon("check", x + w / 2 + 6, y - 8, 16, OURS, 0.5) end
    end
end
-- The one under the ring, otherwise the chosen one
function M.figure()
    local u = field.cell and field.at(field.cell.x, field.cell.z) or field.chosen
    if u then
        local d = u.d
        local far = if d.reach[1] == d.reach[2] then `{d.reach[1]}` else `{d.reach[1]}-{d.reach[2]}`
        local heal = if d.heal then `   heals {d.heal}` else ""
        local text = `{health.of(u.e).hp} of {d.hp}   walks {d.move}   strikes {d.damage} at {far}{heal}`
        ui:text(46, 962, d.name, { size = 26, color = if u.ours then OURS else THEIRS })
        ui:text(46 + ui:measure(d.name, 26) + 20, 962, text, { size = 19, color = board.style.dim })
    end
end
return M
