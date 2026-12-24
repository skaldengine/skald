-- Wo jemand beginnt, wohin er zurückkommt, und wie viele auf einmal erscheinen.
--   spawn.floor = -20
--   on("died", function(ev) spawn.back(ev.who, 1.5) end)
local P = require("skald/parts")
local who = require("skald/who")
local health = require("skald/health")
local S = { floor = nil }
local homes, coming = {}, {}

local function place(where, yaw)
    if type(where) == "string" then
        local e = world:find(where)
        if not e then error(`there is nothing called '{where}' in this scene`, 3) end
        where = e
    end
    if type(where) == "vector" then return where, yaw end
    return where.pos, yaw or where.yaw
end
function S.at(e, where, yaw)
    local pos
    pos, yaw = place(where, yaw)
    e:teleport(pos, yaw or e.yaw)
    local p = who.of(e)
    if not p then return end
    if p.move then p.move:reset() end
    if p.view and p.view.cut then
        if p.kind ~= "side" and p.kind ~= "top" then p.view.yaw = yaw or e.yaw end
        p.view:cut()
    end
end
-- Mit Ort: merken. Ohne: fragen
function S.home(e, pos, yaw)
    if pos then
        pos, yaw = place(pos, yaw)
        homes[e] = { pos = pos, yaw = yaw or e.yaw }
        return
    end
    local h, p = homes[e], who.of(e)
    if h then return h.pos, h.yaw end
    if p and p.home then return p.home, p.home_yaw end
    return e.pos, e.yaw
end
function S.back(e, secs)
    if coming[e] then return end
    coming[e] = true
    go(function()
        wait(secs or 0)
        coming[e] = nil
        if not e.alive then return end
        local pos, yaw = S.home(e)
        S.at(e, pos, yaw)
        health.reset(e)
        emit("back", { who = e })
    end)
end
-- Platz mit dem größten Abstand zu allen in `away`
function S.best(team, o)
    local best, far = nil, -1
    local away = o and o.away or {}
    for _, p in P.all("spawn") do
        if team and team ~= "" and p.o.team ~= "" and p.o.team ~= team then continue end
        local near = 1000
        for _, e in away do
            if not e.alive then continue end
            near = math.min(near, dist(e.pos, p.e.pos))
        end
        near += rand() * 2 -- unter gleich guten wechselt es
        if near > far then
            best, far = p.e, near
        end
    end
    if not best then error("spawn.best: no entity in this scene has parts.spawn", 2) end
    return best
end

-- Viele auf einmal ------------------------------------------------------------
local WAVE = {
    what = false, count = 5, every = 0.8, at = false, radius = 0, together = 0, ground = true,
}
local function gone(e)
    if not e.alive then return true end
    local h = health.of(e)
    if h then return h.dead end
    local f = who.combat and who.combat.of(e)
    return f ~= nil and f:dead()
end
local Wave = {}
Wave.__index = Wave
function Wave:update()
    for i = #self.list, 1, -1 do
        if gone(self.list[i]) then table.remove(self.list, i) end
    end
    self.alive = #self.list
    self.done = self.left == 0 and self.alive == 0
end
function Wave:stop() self.left = 0 end
function S.wave(opts)
    local o = table.clone(WAVE)
    for k, v in opts do
        if WAVE[k] == nil then error(`spawn.wave has no option '{k}', see building-blocks.md`, 2) end
        o[k] = v
    end
    if not o.what then error("spawn.wave needs what = keys for world:spawn, or a function returning an entity", 2) end
    local w = setmetatable({ left = o.count, alive = 0, done = false, list = {}, n = 0 }, Wave)
    local points = if type(o.at) == "string" then world:all(o.at) else { o.at or v3() }
    if #points == 0 then error(`spawn.wave: nothing in this scene has the tag '{o.at}'`, 2) end
    -- Verschwindet ein solcher Ort, zählt, wo er zuletzt war
    local spots = {}
    for i, p in points do
        spots[i] = if type(p) == "vector" then p else p.pos
    end
    go(function()
        while w.left > 0 do
            -- Nicht mehr als `together` zugleich
            while o.together > 0 and w.alive >= o.together do
                wait(0)
            end
            if w.left == 0 then break end
            local k = math.random(#points)
            if type(points[k]) ~= "vector" and points[k].alive then spots[k] = points[k].pos end
            local at = spots[k]
            if o.radius > 0 then
                at += dir_of(rand(0, 360)) * o.radius * math.sqrt(rand())
                if o.ground then at = v3(at.x, world:ground(at.x, at.z, at.y + 1), at.z) end
            end
            w.n += 1
            local e
            if type(o.what) == "function" then
                e = o.what(at, w.n)
            else
                local desc = table.clone(o.what)
                desc.pos = at
                e = world:spawn(desc)
            end
            if e then
                table.insert(w.list, e)
                w.alive = #w.list
            end
            w.left = math.max(w.left - 1, 0) -- `what` kann die Welle selbst beenden
            if o.every > 0 then wait(o.every) end
        end
    end)
    local off
    off = on_tick(function()
        w:update()
        if w.done then off() end
    end, -40)
    return w
end

on_tick(function()
    if not S.floor then return end
    for _, p in who.all() do
        if p.e.alive and p.e.pos.y < S.floor and not p.dead then health.kill(p.e, nil, "fall") end
    end
end, -55)

return S
