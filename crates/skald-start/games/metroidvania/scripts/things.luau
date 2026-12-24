-- What stands in the rooms and changes for good: statues, relics, hearts, veils, the doors of the last hall, the gate.
-- What was taken is in store.run, under the tile it lies on, so a saved game knows it.
local show = require("show")
local rooms = require("rooms")
local wanderer = require("wanderer")
local save = require("skald/save")
local T = { near = nil, gift = nil } -- the statue he stands at; the relic he has just taken
local statues, veils, slabs = world:all("statue"), {}, {}
local hearts, relics = world:all("heart"), {}
local gate = world:all("gate")[1]

local function place(e) return `{math.floor(e.pos.x)} {math.floor(e.pos.y)}` end
for _, e in hearts do
    T.total = (T.total or 0) + 1
end
for name in wanderer.relics do
    for _, e in world:all(name) do
        table.insert(relics, { e = e, name = name })
    end
end
for _, e in world:all("veil") do
    table.insert(veils, { e = e, open = false })
end
for _, e in world:all("slab") do
    table.insert(slabs, { e = e, base = e.pos, open = false })
end
table.sort(slabs, function(a, b) return a.base.x < b.base.x end)

local function shut(s, open, secs)
    if s.open == open then return end
    s.open = open
    local from, to = s.e.pos, s.base + v2(0, if open then 3.1 else 0)
    if not secs then
        s.e.pos = to
        return
    end
    show.sound("door", 0.6, 0.8)
    go(function()
        tween(secs, function(k) s.e.pos = lerp(from, to, k * k) end)
        cam:shake(0.2)
        show.dust(s.base, 14, 2)
    end)
end
-- The left one lets him in, the right one opens when the warden has fallen
function T.doors(left, right, secs)
    shut(slabs[1], left, secs)
    shut(slabs[2], right, secs)
end
-- Between the doors
function T.inside(at)
    return rooms.has(slabs[1].base) and at.x > slabs[1].base.x + 2.5 and at.x < slabs[2].base.x - 1
end

local function show_or_not(e, on)
    e.visible = on
    e:light({ power = if on then 1.2 else 0 })
end
-- As it has to look after a new start or a loaded game
function T.setup()
    for _, r in relics do
        show_or_not(r.e, not store.run.relics[r.name])
    end
    for _, e in hearts do
        show_or_not(e, not store.run.taken[place(e)])
    end
    T.doors(true, store.run.boss)
end
-- Where one wakes: at the last statue, or where the hero stands in the scene
function T.wake(first)
    for _, e in statues do
        if place(e) == store.run.statue then return e.pos + v2(-1.2, 0) end
    end
    return first
end

local function rest(e)
    wanderer.heal()
    store.run.statue = place(e)
    rooms.enter(rooms.now) -- foes come back too
    show.sparks(e.pos + v2(0, 1.6), 40, show.blue, 3)
    show.sound("chime", 0.6)
    save.write("run", { name = rooms.now.name })
    e.glow = 3
    go(function()
        wait(0.6)
        tween(1.2, function(k) e.glow = 3 - 1.8 * k end)
    end)
end

local function take(r)
    store.run.relics[r.name] = true
    wanderer.learn()
    show_or_not(r.e, false)
    show.sparks(r.e.pos, 60, show.gold, 6)
    show.sound("win", 0.5)
    cam:shake(0.2)
    T.gift = wanderer.relics[r.name]
    wanderer.state = "still"
    go(function()
        wait(2.2)
        T.gift, wanderer.state = nil, "play"
    end)
end

-- Lanterns swing when they are struck. Their picture hangs below the place where the chain begins
wanderer.on_strike(function(at, size, way)
    for _, e in world:all("lamp") do
        if show.touch(at, size, e.pos - v2(0, 1.05), v2(0.6, 0.9)) then e:push(way * 6) end
    end
    return false
end)

local function near(e, far) return vector.magnitude(e.pos - wanderer.who.pos - v2(0, 0.7)) < far end
function T.step()
    local who, playing = wanderer.who, wanderer.state == "play"
    T.near = nil
    for _, r in relics do
        if not r.e.visible then continue end
        r.e.glow = 1.5 + math.sin(time.now * 2.4) * 0.5
        if playing and near(r.e, 1.2) then take(r) end
    end
    for _, e in hearts do
        if e.visible and playing and near(e, 1) then
            store.run.taken[place(e)] = true
            store.run.hearts += 1
            wanderer.heal()
            show_or_not(e, false)
            show.sparks(e.pos, 50, show.red, 5)
            show.sound("coin", 0.7)
        end
    end
    for _, e in statues do
        if playing and who.grounded and near(e, 1.6) then T.near = e end
    end
    if T.near and input:pressed("use") then rest(T.near) end
    for _, v in veils do
        local far = math.abs(who.pos.x - v.e.pos.x)
        -- It stays open while he is in it, so that nobody gets stuck
        local open = wanderer.hero.state == "dash" or v.open and far < 0.75
        if open ~= v.open then
            v.open = open
            v.e:collider(not open)
        end
        if open and far < 0.8 and near(v.e, 3) then show.sparks(who.pos + v2(0, rand() * 1.4), 4, show.violet, 3) end
    end
end
function T.at_gate() return store.run.boss and near(gate, 1.2) and wanderer.who.grounded end

return T
