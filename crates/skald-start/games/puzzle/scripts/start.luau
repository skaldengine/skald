-- Belongs to scenes/start.toml. Stones on squares: push them onto their sockets, and lead light to the crystals.
-- The rules live on a grid (skald/grid), the things in the picture only follow it.
local grid = require("skald/grid")
local board = require("skald/board")
local menu = require("skald/menu") -- pause, settings, title: skald docs settings
local CREDIT = "Made with Skald" -- shown in the pause menu. We are glad if you keep it, but you may delete it

local LEVELS = data("levels").level
local SIZE = 1.2 -- metres per square
local BEAM = UP * 0.56 -- height of the light
local STEP, PUSH = 0.24, 0.34 -- seconds for a square

local WALL = { ["#"] = true, [">"] = true, ["<"] = true, ["^"] = true, ["v"] = true, ["o"] = true }
local LAMPS = { [">"] = { 1, 0 }, ["<"] = { -1, 0 }, ["^"] = { 0, -1 }, ["v"] = { 0, 1 } }
local MODEL = { ["#"] = "bollard", ["o"] = "altar", ["$"] = "stone", ["/"] = "mirror", ["\\"] = "mirror" }

local hero = world:find("hero")
local level, g -- entry in levels.toml, its grid with everything that cannot be pushed
local made, stones, sockets, crystals, lamps, beams = {}, {}, {}, {}, {}, {}
local at = { x = 1, z = 1 } -- the square of the hero
local moves, walk, won, first = 0, nil, nil, true

local function put(desc)
    local e = world:spawn(desc)
    table.insert(made, e)
    return e
end
local function stone_at(x, z)
    for _, s in stones do
        if s.x == x and s.z == z then return s end
    end
    return nil
end

-- Light -----------------------------------------------------------------------
local function ray(x, z, dx, dz)
    beams[#beams + 1] = { x = x, z = z, dx = dx, dz = dz }
end
local function shine()
    table.clear(beams)
    local lit = {}
    for _, l in lamps do
        local x, z, dx, dz = l.x, l.z, l.dx, l.dz
        for _ = 1, 200 do
            ray(x, z, dx, dz)
            x, z = x + dx, z + dz
            local s, what = stone_at(x, z), g:get(x, z)
            if what == "o" then lit[g:pos(x, z)] = true end
            if what ~= nil or not g:inside(x, z) or (at.x == x and at.z == z) then break end
            if s and s.kind == "$" then break end
            if s and s.kind == "/" then dx, dz = -dz, -dx elseif s then dx, dz = dz, dx end
        end
    end
    -- One piece per square. Those that are not needed wait in the dark
    local pool = world:all("beam")
    for i = 1, math.max(#beams, #pool) do
        local b, e = beams[i], pool[i]
        if not e then e = world:spawn({ model = "beam", tags = { "beam" }, glow = 1, scale = SIZE, rt = false }) end
        e.visible = b ~= nil
        if b then
            e.pos = g:pos(b.x, b.z) + BEAM
            e.yaw = yaw_to(v3(), v3(b.dx, 0, b.dz))
        end
    end
    local all = true
    for _, c in crystals do
        c.lit = lit[c.home] == true
        all = all and c.lit
    end
    return all
end
-- After every step: who has light, which socket has its stone, is it done?
local function judge()
    local done = shine()
    for _, s in sockets do
        local x = stone_at(s.x, s.z)
        local on = x ~= nil and x.kind == "$"
        if on and not s.on and not first then audio:play("point", { pos = s.e.pos, vol = 0.7 }) end
        s.on = on
        done = done and on
    end
    first = false
    if not done or won then return end
    won = 0
    audio:play("win")
    board.banner("Solved", 1.8, { small = `{moves} steps` })
    local best = store.best or {}
    best[level.name] = math.min(best[level.name] or 9999, moves)
    store.best = best -- stays saved
    emit("solved", { name = level.name })
end

-- Building --------------------------------------------------------------------
local function build(n)
    for _, e in made do
        e:remove()
    end
    made, stones, sockets, crystals, lamps = {}, {}, {}, {}, {}
    moves, walk, won, first = 0, nil, nil, true
    level = LEVELS[n]
    local rows = string.split(level.map:gsub("%s+$", ""), "\n")
    local every = { [" "] = " " }
    for c in ("#.@$_></\\^vo*"):gmatch(".") do
        every[c] = c
    end
    g = grid.read(rows, every, { size = SIZE })
    for _, c in g:find() do
        local pos, what = g:pos(c.x, c.z), c.what
        g:set(c.x, c.z, if WALL[what] or what == " " then what else nil)
        if what == " " then continue end
        if what ~= "#" then put({ model = "tile", pos = pos, rot = { c.x * 90 % 360, 0, 0 } }) end
        if what == "@" then at = { x = c.x, z = c.z } end
        if what == "_" or what == "*" then
            table.insert(sockets, { x = c.x, z = c.z, e = put({ model = "socket", pos = pos, glow = 0.25 }) })
        end
        if LAMPS[what] then
            local dx, dz = LAMPS[what][1], LAMPS[what][2]
            put({ model = "source", pos = pos, glow = 1, rot = { yaw_to(v3(), v3(dx, 0, dz)), 0, 0 } })
            table.insert(lamps, { x = c.x, z = c.z, dx = dx, dz = dz })
        elseif MODEL[what] then
            local yaw = if what == "\\" then 90 elseif what == "#" then (c.x * 7 + c.z * 3) % 4 * 90 else 0
            -- The row in front is sunk halfway, or it would hide what stands behind it
            local low = if what == "#" and c.z == g.deep then UP * 0.7 * SIZE else v3()
            local e = put({ model = MODEL[what], pos = pos - low, rot = { yaw, 0, 0 } })
            if what == "o" then
                local light = { color = { 0.25, 0.85, 1.0 }, power = 0, radius = 0.12, range = 6 }
                local e2 = put({ model = "crystal", pos = pos + UP * 0.86, scale = 0.7, light = light })
                table.insert(crystals, { e = e2, home = pos, lit = false })
            elseif what ~= "#" then
                table.insert(stones, { x = c.x, z = c.z, e = e, kind = what })
            end
        end
        if what == "*" then
            table.insert(stones, { x = c.x, z = c.z, e = put({ model = "stone", pos = pos }), kind = "$" })
        end
    end
    hero:teleport(g:pos(at.x, at.z), 180)
    store.level = n
    judge()
    board.banner(level.name, if level.hint then 4 else 2, { small = level.hint or `Level {n} of {#LEVELS}` })
end
local function again() build(store.level) end

-- Moving ----------------------------------------------------------------------
local function try(dx, dz)
    hero.yaw = yaw_to(v3(), v3(dx, 0, dz))
    local x, z = at.x + dx, at.z + dz
    if g:get(x, z) ~= nil then return end
    local s = stone_at(x, z)
    if s and (g:get(x + dx, z + dz) ~= nil or stone_at(x + dx, z + dz)) then return end
    -- What undo brings back: where everything stood
    local before = { x = at.x, z = at.z, stones = {} }
    for i, o in stones do
        before.stones[i] = { o.x, o.z }
    end
    g:mark(before)
    walk = { t = 0, secs = if s then PUSH else STEP, from = g:pos(at.x, at.z), to = g:pos(x, z), stone = s }
    moves += 1
    at.x, at.z = x, z
    if not s then return end
    s.x, s.z = x + dx, z + dz
    audio:play("slide", { pos = s.e.pos, vol = 0.5, pitch = rand(0.75, 0.9) })
end
local function undo()
    local ok, before = g:undo()
    if not ok or won then return end
    walk, moves = nil, moves - 1
    at.x, at.z = before.x, before.z
    for i, p in before.stones do
        local s = stones[i]
        s.x, s.z = p[1], p[2]
        s.e.pos = g:pos(s.x, s.z)
    end
    hero:teleport(g:pos(at.x, at.z), hero.yaw)
    audio:play("click", { vol = 0.5 })
    judge()
end
local function step(dt)
    walk.t += dt
    local k = math.min(walk.t / walk.secs, 1)
    local way = walk.to - walk.from
    hero.pos = walk.from + way * k
    hero.vel = way / walk.secs
    if walk.stone then walk.stone.e.pos = hero.pos + way end
    if k < 1 then return end
    walk = nil
    judge()
end
local function control()
    local x, y = input.x, input.y
    if math.abs(x) > math.abs(y) then y = 0 else x = 0 end
    if math.abs(x) + math.abs(y) < 0.5 then
        hero.vel = v3()
        return
    end
    try(math.sign(x), -math.sign(y))
    if walk == nil then hero.vel = v3() end
end

function start()
    hero.accel = 80
    build(math.min(store.level or 1, #LEVELS))
    audio:loop("wind", "wind", 0.2, 2)
end
function tick(dt)
    if input:pressed("pause") then menu.pause({ restart = again, note = CREDIT }) end
    if walk then step(dt) end
    local push = walk ~= nil and walk.stone ~= nil
    hero:overlay("arms", if push then "push" else nil, { fade = 0.12 })
    if won then
        won += dt
        hero.vel = v3()
        if won > 2.2 then build(store.level % #LEVELS + 1) end
    elseif not walk then
        if input:pressed("undo") then undo() elseif input:pressed("again") then again() else control() end
    end
    -- Everything glows as it should
    for _, s in sockets do
        s.e.glow = damp(s.e.glow, if s.on then 3 else 0.25, 6, dt)
    end
    for _, s in stones do
        local on = false
        for _, o in sockets do
            on = on or (o.x == s.x and o.z == s.z)
        end
        s.e.glow = damp(s.e.glow, if on and s.kind == "$" then 2.4 else 0.05, 6, dt)
    end
    for i, c in crystals do
        c.k = damp(c.k or 0, if c.lit then 1 else 0, 5, dt)
        c.e.glow, c.e.power = 0.08 + 2.4 * c.k, 9 * c.k
        c.e.pos = c.home + UP * (0.80 + 0.12 * c.k + 0.03 * math.sin(time.now * 1.6 + i))
        c.e.yaw = time.now * (12 + 40 * c.k)
    end
end
function draw()
    board.count(`{store.level}  {level.name}`, { at = "top left", key = "name", size = 28 })
    board.count(moves, { at = "top right", text = "steps", key = "moves" })
    board.keys({ { "move", "Walk, push" }, { "undo", "Undo" }, { "again", "Start again" } }, { a = 0.85 })
end
