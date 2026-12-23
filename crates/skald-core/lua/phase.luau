-- Was das Spiel gerade tut: warten, spielen, vorbei.
--   local game = require("skald/phase").new({ ready = { secs = 3, next = "play" }, play = { tick = f } }, "ready")
-- Von außen, für `skald eval`, Testspieler und playtest.toml: require("skald/phase").is("over")
local who = require("skald/who")
local M = {}
local Phase = {}
Phase.__index = Phase
local KEYS = { start = true, tick = true, draw = true, stop = true, secs = true, next = true, still = true }

function M.new(list, first)
    for name, p in list do
        for k in p do
            if KEYS[k] then continue end
            error(`phase '{name}' has no key '{k}'. Keys: start, tick, draw, stop, secs, next, still`, 2)
        end
        if p.next and not list[p.next] then error(`phase '{name}' goes on with '{p.next}', which is missing`, 2) end
        if p.next and not p.secs then error(`phase '{name}' has 'next' but no 'secs'`, 2) end
    end
    local g = setmetatable({ list = list, name = "", t = 0, left = 0 }, Phase)
    on_tick(function(dt) g:step(dt) end, -30)
    on_draw(function()
        local p = g.list[g.name]
        if p and p.draw then p.draw(g) end
    end)
    M.now = g
    g:go(first)
    return g
end
function M.is(name) return M.now ~= nil and M.now.name == name end
function Phase:step(dt)
    local p = self.list[self.name]
    self.t += dt
    if p.secs then
        self.left = math.max(p.secs - self.t, 0)
        if self.left == 0 and p.next then
            self:go(p.next)
            return
        end
    end
    if self.still then
        for _, x in who.all() do
            x.still = true
        end
    end
    if p.tick then p.tick(self, dt) end
end
function Phase:go(name, ...)
    local p, old = self.list[name], self.list[self.name]
    if not p then error(`there is no phase '{name}'`, 2) end
    local before = self.name
    if old and old.stop then old.stop(self) end
    self.name, self.t, self.left, self.still = name, 0, p.secs or 0, p.still == true
    for _, x in who.all() do
        x.still = self.still
    end
    emit("phase", { name = name, before = before })
    if p.start then p.start(self, ...) end
end

return M
