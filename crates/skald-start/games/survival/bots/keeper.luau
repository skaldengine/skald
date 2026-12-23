-- scene: start
-- time: 330
-- Bot for `skald test`: fells trees, builds three sides of a wall, picks mushrooms, keeps the fire burning and fights
-- beside it. Two nights have to pass. The third is for you.
local health = require("skald/health")
local score = require("skald/score")
local phase = require("skald/phase")
local build = require("build")
local hero, fire = world:find("hero"), world:find("fire")
local days, turn, ate, built, spent = 0, 0, 0, 0, 0
-- Open to the south, so that nobody stands before a closed ring: { piece, x, z }, the fire is in 9, 9
local plan = { { "gate", 9, 6 } }
for i = 1, 3 do
    table.insert(plan, { "palisade", 9 - i, 6 })
    table.insert(plan, { "palisade", 9 + i, 6 })
end
for z = 7, 11 do
    table.insert(plan, { "palisade", 6, z })
    table.insert(plan, { "palisade", 12, z })
end
for _, p in { { "stakes", 8, 13 }, { "stakes", 10, 13 }, { "stones", 6, 12 }, { "stones", 12, 12 } } do
    table.insert(plan, p)
end

on("phase", function(ev)
    if ev.name == "over" then
        local why = if health.of(fire).dead then "the fire went out" else "the hero fell"
        fail(`{why} in night {days}, with {built} pieces built`)
    elseif ev.name == "day" then
        days += 1
        if days < 3 then return end
        if built == 0 then fail("two nights have passed, but nothing was built") end
        pass(`two nights in {math.floor(time.now)} s, {built} pieces built, fire at {math.floor(health.of(fire).hp)}`)
    end
end)

-- Walks there around everything that is in the way
local function way(goal, near)
    if dist(flat(hero.pos), flat(goal)) < near then return v3() end
    local to = flat((nav:next(hero.pos, goal) or goal) - hero.pos)
    return if vector.magnitude(to) > 0.05 then vector.normalize(to) else v3()
end
local function act(go_way, at, more)
    local x, y = ui:project(at)
    local out = { x = go_way.x, y = -go_way.z, pad = false, pointer_x = x, pointer_y = y }
    for k, v in more or {} do
        out[k] = v
    end
    return out
end
local function nearest(tag, far)
    local best = nil
    for _, e in world:all(tag) do
        local h = health.of(e)
        if h and h.dead then continue end
        local d = dist(e.pos, hero.pos)
        if d < far then best, far = e, d end
    end
    return best, far
end
local function chest(e) return flat(e.pos) + UP * 0.9 end
-- A key goes down for two frames in twenty
local function tap() return turn % 20 < 2 end

local function tend()
    local close = dist(flat(hero.pos), v3()) < 2.25
    return act(way(v3(0, 0, 1.9), 0.3), chest(fire), { use = close and tap() })
end
local function make(p, spec)
    local x, z = spec[2], spec[3]
    local pos = build.g:pos(x, z)
    local go_way = way(pos * 0.5, 0.5)
    if dist(flat(hero.pos), pos) > 3.6 or vector.magnitude(go_way) > 0 and spent < 5 then return act(go_way, pos) end
    if build.kind ~= p then return act(v3(), pos, { [p.name] = tap() }) end
    return act(v3(), pos, { attack = true })
end
-- What stands next in the plan, as long as there is enough for it
local function next_piece()
    local spec = plan[1]
    if not spec then return nil end
    local e = build.g:get(spec[2], spec[3])
    if e or spent > 10 then
        if e then built += 1 end
        table.remove(plan, 1)
        spent = 0
        return next_piece()
    end
    for _, p in build.pieces do
        if p.name == spec[1] then return if build.can(p) then p else nil end
    end
    return nil
end

return function(dt)
    turn += 1
    local night = phase.is("night")
    local piece = if night then nil else next_piece()
    -- Nothing in the hands while there is something else to do
    if build.kind and build.kind ~= piece then return act(v3(), fire.pos, { [build.kind.name] = tap() }) end
    local foe, far = nearest("raider", 12)
    if foe and (dist(foe.pos, fire.pos) < 9 or far < 4) then
        return act(way(foe.pos, 1.4), chest(foe), { attack = far < 1.9 })
    end
    if health.of(fire).k < 0.65 and score.get("wood") >= 3 then return tend() end
    if night then return act(way(v3(0, 0, 3), 0.6), v3(0, 0.9, 7)) end
    if piece then
        spent += dt
        return make(piece, plan[1])
    end
    local food = nearest("food", 20)
    if food and time.now - ate > 40 then
        local there = dist(flat(food.pos), flat(hero.pos)) < 1
        if there then ate = time.now end
        return act(way(food.pos, 0.2), chest(food))
    end
    local stones = score.get("wood") >= 20 and score.get("stone") < 6
    local what = nearest(if stones then "rock" else "tree", 40)
    if not what then return act(v3(), chest(fire)) end
    local close = if stones then 1.9 else 1.5
    return act(way(what.pos, close), chest(what), { attack = dist(flat(what.pos), flat(hero.pos)) < close + 0.3 })
end
