-- Spiele auf Feldern: Rätsel, Taktik, Aufbau. Felder zählen ab 1, x nach rechts, z nach hinten zum Betrachter.
--   local g = grid.read({ "####", "#.@#", "####" }, { ["#"] = "wall", ["@"] = "hero" })
local M = {}
local Grid = {}
Grid.__index = Grid
local STEPS = { { 1, 0 }, { -1, 0 }, { 0, 1 }, { 0, -1 } }

function M.new(o)
    local g = setmetatable({
        size = o.size or 1,
        wide = o.wide or 10,
        deep = o.deep or 10,
        cells = {},
        past = {},
    }, Grid)
    -- `at` ist die Mitte des Bretts
    g.at = (o.at or v3()) - v3((g.wide + 1) * g.size / 2, 0, (g.deep + 1) * g.size / 2)
    return g
end
-- Zeilen aus Zeichen. `key`: Zeichen → Inhalt, alles andere bleibt leer
function M.read(rows, key, o)
    o = table.clone(o or {})
    o.deep, o.wide = #rows, 0
    for _, r in rows do
        o.wide = math.max(o.wide, utf8.len(r))
    end
    local g = M.new(o)
    for z, r in rows do
        local x = 0
        for _, code in utf8.codes(r) do
            x += 1
            local what = key[utf8.char(code)]
            if what ~= nil then g:set(x, z, what) end
        end
    end
    return g
end
function Grid:pos(x, z) return self.at + v3(x * self.size, 0, z * self.size) end
function Grid:cell(pos)
    local d = (pos - self.at) / self.size
    return math.floor(d.x + 0.5), math.floor(d.z + 0.5)
end
function Grid:inside(x, z) return x >= 1 and z >= 1 and x <= self.wide and z <= self.deep end
function Grid:get(x, z) return if self:inside(x, z) then self.cells[(z - 1) * self.wide + x] else nil end
function Grid:set(x, z, what)
    if not self:inside(x, z) then error(`the cell {x}, {z} is outside of the grid, {self.wide} by {self.deep}`, 2) end
    self.cells[(z - 1) * self.wide + x] = what
end
-- Alle Felder mit diesem Inhalt als { x, z }
function Grid:find(what)
    local out = {}
    for z = 1, self.deep do
        for x = 1, self.wide do
            local c = self:get(x, z)
            if c ~= nil and (what == nil or c == what) then table.insert(out, { x = x, z = z, what = c }) end
        end
    end
    return out
end
-- Kürzester Weg ohne das Startfeld, nil wenn es keinen gibt. free(x, z, was dort steht)
function Grid:way(from, to, free)
    free = free or function(_, _, what) return what == nil end
    local key = function(x, z) return z * 10000 + x end
    local came, open = { [key(from.x, from.z)] = true }, { { x = from.x, z = from.z } }
    local i = 1
    while open[i] do
        local c = open[i]
        i += 1
        if c.x == to.x and c.z == to.z then
            local way = {}
            while type(came[key(c.x, c.z)]) == "table" do
                table.insert(way, 1, { x = c.x, z = c.z })
                c = came[key(c.x, c.z)]
            end
            return way
        end
        for _, d in STEPS do
            local x, z = c.x + d[1], c.z + d[2]
            if self:inside(x, z) and not came[key(x, z)] and free(x, z, self:get(x, z)) then
                came[key(x, z)] = c
                table.insert(open, { x = x, z = z })
            end
        end
    end
    return nil
end
-- Stand merken und zurückholen. `more`: was sich das Spiel dazu merken will
function Grid:mark(more) table.insert(self.past, { cells = table.clone(self.cells), more = more }) end
function Grid:undo()
    local p = table.remove(self.past)
    if not p then return false end
    self.cells = p.cells
    return true, p.more
end

return M
