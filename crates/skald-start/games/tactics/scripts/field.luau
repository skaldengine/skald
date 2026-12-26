-- The board and everybody on it: where one can go, who can hit whom, and how it looks when they do.
-- Whatever has `yields` in its comment belongs into go(function() … end).
local grid = require("skald/grid")
local health = require("skald/health")
local KINDS = data("units")
local SIZE = 1.2 -- metres per square
local STEP = 0.26 -- seconds per square
-- Everybody may look in here: figures, squares, and what scripts/start.luau is doing with them
local M = { units = {}, tiles = {}, name = "", cell = nil, chosen = nil, busy = false, turns = 0 }
local made = {}
local g = grid.new({})

local function put(desc)
    local e = world:spawn(desc)
    table.insert(made, e)
    return e
end
local function key(x, z) return z * 100 + x end

-- Building --------------------------------------------------------------------
local function unit(kind, x, z)
    local d = KINDS[kind]
    local ours = d.side == "ours"
    local e = put({
        name = `{kind}{#M.units + 1}`,
        character = d.character,
        paint = d.paint,
        scale = d.scale or 1,
        pos = g:pos(x, z),
        rot = { if ours then 0 else 180, 0, 0 },
        parts = { health = { hp = d.hp, team = d.side } },
    })
    -- The grid decides who stands where, so nobody pushes anybody
    e.solid = false
    table.insert(M.units, { kind = kind, d = d, e = e, x = x, z = z, ours = ours, moved = false, acted = false })
end
function M.build(battle)
    for _, e in made do
        if e.alive then e:remove() end
    end
    made, M.units, M.tiles, M.name = {}, {}, {}, battle.name
    local every, sign = { ["."] = ".", ["#"] = "wall", ["o"] = "rock" }, {}
    for kind, d in KINDS do
        every[d.sign] = d.sign
        sign[d.sign] = kind
    end
    g = grid.read(string.split(battle.map:gsub("%s+$", ""), "\n"), every, { size = SIZE })
    M.grid = g
    for z = 1, g.deep do
        for x = 1, g.wide do
            local what, pos = g:get(x, z), g:pos(x, z)
            if what == nil then
                g:set(x, z, "hole")
                continue
            end
            M.tiles[key(x, z)] = put({ model = "tile", pos = pos, rot = { (x * 7 + z * 3) % 4 * 90, 0, 0 } })
            if what == "wall" then
                put({ model = "bollard", pos = pos, rot = { (x * 3 + z) % 4 * 90, 0, 0 } })
            elseif what == "rock" then
                put({ model = "rock0", pos = pos + UP * 0.1, scale = 0.5, rot = { (x * 47 + z * 91) % 360, 0, 0 } })
            else
                g:set(x, z, nil)
                if sign[what] then unit(sign[what], x, z) end
            end
        end
    end
end

-- Asking ----------------------------------------------------------------------
function M.alive(ours)
    local out = {}
    for _, u in M.units do
        if not u.dead and (ours == nil or u.ours == ours) then table.insert(out, u) end
    end
    return out
end
function M.at(x, z)
    for _, u in M.units do
        if not u.dead and u.x == x and u.z == z then return u end
    end
    return nil
end
function M.tile(x, z) return M.tiles[key(x, z)] end
local function free(x, z, what) return what == nil and M.at(x, z) == nil end
local function far(a, b) return math.abs(a.x - b.x) + math.abs(a.z - b.z) end
-- Where it can go in this turn, first where it stands
function M.reach(u)
    local out = { { x = u.x, z = u.z, steps = 0 } }
    if u.moved then return out end
    for _, c in g:reach(u, u.d.move, free) do
        table.insert(out, c)
    end
    return out
end
function M.hits(from, u, t)
    local d = far(from, t)
    if d < u.d.reach[1] or d > u.d.reach[2] then return false end
    return g:sees(from, t, function(_, _, what) return what == "wall" end)
end
-- The best square for `u` to get at `t` in this turn: as far away as it can, then as few steps as possible.
-- nil = not in this turn
function M.spot(u, t)
    local best, worth = nil, -math.huge
    for _, c in M.reach(u) do
        local w = far(c, t) * 10 - c.steps
        if w > worth and M.hits(c, u, t) then
            best, worth = c, w
        end
    end
    return best
end
-- Shortest way to stand beside the nearest of these, only as far as it gets in this turn
function M.closer(u, list)
    local best = nil
    for _, t in list do
        local way = g:way(u, t, function(x, z, what) return free(x, z, what) or (x == t.x and z == t.z) end)
        if way and (not best or #way < #best) then best = way end
    end
    if not best then return nil end
    return best[math.min(u.d.move, #best - 1)]
end
-- What `u` would take from `t`, or give it
function M.effect(u, t)
    return if u.ours == t.ours then -(u.d.heal or 0) else math.min(u.d.damage, health.of(t.e).hp)
end
function M.hurt(u)
    local h = health.of(u.e)
    return h.max - h.hp
end

-- Doing -----------------------------------------------------------------------
-- Yields
function M.walk(u, x, z)
    local way = g:way(u, { x = x, z = z }, free) or {}
    u.x, u.z, u.moved = x, z, true
    for _, c in way do
        local from, to = u.e.pos, g:pos(c.x, c.z)
        local t = 0
        audio:play("slide", { pos = to, vol = 0.08, pitch = rand(1.5, 1.8) })
        while t < STEP do
            local dt = wait(0)
            t = math.min(t + dt, STEP)
            turn(u.e, yaw_to(from, to), 900, dt)
            u.e.pos = from + (to - from) * (t / STEP)
            u.e.vel = (to - from) / STEP
        end
    end
    u.e.vel = v3()
end
local BLUE, GOLD, GREEN = { 1.4, 3.6, 7, 1 }, { 7, 4.2, 1.2, 1 }, { 1.2, 7, 2.4, 1 }
-- Yields
function M.act(u, t)
    u.acted, u.moved = true, true
    local from, to = u.e, t.e
    for _ = 1, 10 do
        turn(from, yaw_to(from.pos, to.pos), 900, wait(0))
    end
    local afar = u.d.reach[2] > 1
    from:play(if afar then "cast" else "strike")
    wait(0.34)
    local high = to.pos + UP * 1.1
    if u.ours == t.ours then
        health.heal(to, u.d.heal)
        audio:play("point", { pos = to.pos })
        fx:ring({ pos = to.pos + UP * 0.05, from = 0.2, to = 0.9, width = 0.1, life = 0.5, color = GREEN })
        fx:burst({ kind = "sparks", pos = high, count = 24, vel = UP * 1.4, spread = 1, size = 0.02, life = 0.9,
            gravity = -1, color = GREEN })
    else
        local dir = vector.normalize(flat(to.pos - from.pos))
        if afar then
            local start = from:bone("hand_r") + UP * 0.7
            fx:bolt({ from = start, to = high, color = if u.ours then BLUE else GOLD, width = 0.03, life = 0.16,
                jag = 0.4, light = 8 })
            audio:play("shot", { pos = from.pos, vol = 0.35, pitch = 1.5 })
        else
            audio:play("hit", { pos = to.pos })
            cam:shake(0.12)
        end
        fx:burst({ kind = "sparks", pos = high, count = 14, vel = dir * 2, spread = 3, size = 0.014, life = 0.35,
            gravity = 9, color = GOLD })
        health.hurt(to, u.d.damage, { by = from, pos = high, dir = dir })
    end
    wait(0.75)
end
function M.fall(u)
    u.dead = true
    u.e:play("fall", { hold = true })
    -- What somebody holds is a thing of its own, and the engine gives it this name
    local both = { u.e, world:find(`{u.e.name}_weapon`) }
    go(function()
        wait(1.3)
        tween(0.9, function(k)
            for _, e in both do
                if e.alive then e.dissolve = k end
            end
        end)
        for _, e in both do
            if e.alive then e.visible = false end
        end
    end)
end
return M
