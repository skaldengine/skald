-- Belongs to scenes/start.toml. Click or drag to choose workers, send them with the other button: onto ore they
-- gather, anywhere else they walk. 1 builds a tower, 2 makes a worker. The numbers stand in balance.toml.
local view = require("skald/view")
local pointer = require("skald/pointer")
local health = require("skald/health")
local spawn = require("skald/spawn")
local score = require("skald/score")
local board = require("skald/board")
local glyphs = require("skald/glyphs")
local parts = require("skald/parts")
local phase = require("skald/phase")
local menu = require("skald/menu") -- pause, settings, title: skald docs settings
local towers = require("towers") -- scripts/towers.luau
local crew = require("workers") -- scripts/workers.luau
local CREDIT = "Made with Skald" -- shown in the pause menu. We are glad if you keep it, but you may delete it

local B = data("balance")
local core = world:find("core")
local eye = view.new("over", nil, { dist = 28, pitch = 54, zoom = { 14, 46 }, area = { -30, -30, 30, 30 },
    turn = false }) -- the right stick of a gamepad moves the pointer
local workers, raiders = crew.list, {} -- entity → what it is doing
local chosen, building = {}, false
local wave, number, record = nil, 0, false

pointer.key = "select"
score.set("ore", B.start)
local function again() world:load("start") end
parts.add(core, "health", { hp = B.core.hp, team = "us" })

local function pay(cost)
    if score.get("ore") < cost then
        board.note(`{cost - score.get("ore")} ore are missing`)
        audio:play("click", { vol = 0.5, pitch = 0.6 })
        return false
    end
    score.add("ore", -cost)
    return true
end

-- Orders ----------------------------------------------------------------------
local function choose(list)
    chosen = list
    for e, w in workers do
        w.mark.visible = table.find(list, e) ~= nil
    end
    if #list > 0 then audio:play("click", { vol = 0.35 }) end
end
local function send()
    local ore, at = pointer.over("ore", 46), pointer.ground(0)
    if not at then return end
    local n, ring = 0, 0
    for _, e in chosen do
        local w = workers[e]
        if not w then continue end
        if ore then
            crew.gather(e, w, ore)
        else
            -- In rings around the point, so that nobody pushes
            local a = n * 2.4
            w.does, e.solid = "walk", true
            crew.walk(e, at + v3(math.cos(a), 0, math.sin(a)) * 0.75 * math.sqrt(n))
        end
        n += 1
    end
    if n == 0 then return end
    fx:ring({ pos = at + UP * 0.04, from = 0.9, to = 0.2, width = 0.08, life = 0.35, color = { 1, 4, 6, 1 } })
end
local function place()
    local at = pointer.ground(0)
    local ok = towers.fits(at)
    towers.show(at, ok)
    if input:pressed("order") then
        building = false
    elseif pointer.click then
        if not ok then board.note("There is no room for a tower here") return end
        if pay(B.turret.cost) then
            towers.build(at)
            building = false
        end
    end
    if not building then towers.show(nil) end
end
local function command()
    if input:pressed("turret") then
        building = not building and score.get("ore") >= B.turret.cost
        if not building then audio:play("click", { vol = 0.5, pitch = 0.6 }) end
    end
    if input:pressed("worker") then
        if #world:all("worker") >= B.worker.most then
            board.note("More workers do not fit in here")
        elseif pay(B.worker.cost) then
            local ore = crew.nearest(core.pos, "ore")
            local e = crew.make(v3(rand(-1, 1), 0, 2.4))
            if ore then crew.gather(e, workers[e], ore) end
            audio:play("build", { vol = 0.6 })
        end
    end
    if building then
        place()
        return
    end
    towers.show(nil)
    local framed = pointer.box("worker")
    if framed then
        choose(framed)
    elseif pointer.click then
        choose({ pointer.over("worker", 40) })
    end
    if input:pressed("order") then send() end
end

-- Raiders ---------------------------------------------------------------------
local function raider(pos)
    local e = world:spawn({
        character = "worker",
        pos = pos,
        tags = { "raider" },
        paint = { wood = "wood_dark", cloak = "cloak_dark" },
        parts = { health = { hp = B.raider.hp, team = "them" } },
    })
    raiders[e] = { think = 0, blow = 0 }
    return e
end
local function raid(e, r, dt)
    r.think -= dt
    r.blow -= dt
    if r.think <= 0 then
        r.think = 0.5
        -- Whatever of ours is close, otherwise the core
        r.goal = core
        local best, far = nil, 6
        for _, tag in { "worker", "tower" } do
            local x, d = crew.nearest(e.pos, tag)
            if x and d < far then best, far = x, d end
        end
        r.goal = best or core
        local near = if r.goal == core then 1.6 elseif workers[r.goal] then 1.0 else 1.3
        e:go_to(r.goal.pos * v3(1, 0, 1), { speed = B.raider.speed, near = near, accel = 8 })
        r.reach = near + 0.5
    end
    if r.goal.alive and r.blow <= 0 and crew.away(e, r.goal) < r.reach then
        r.blow = B.raider.every
        e.yaw = yaw_to(e.pos, r.goal.pos)
        e:play("dig", { speed = 1.6 })
        health.hurt(r.goal, B.raider.damage, { by = e })
    end
end

-- What happens ----------------------------------------------------------------
local game
game = phase.new({
    build = {
        start = function(g) g.wait = if number == 0 then B.waves.first else B.waves.pause end,
        tick = function(g)
            if g.t > g.wait then g:go("raid") end
        end,
        draw = function(g)
            board.clock(g.wait - g.t, { at = "top", size = 34, low = 6, digits = 0 })
        end,
    },
    raid = {
        start = function()
            number += 1
            local edges = world:all("edge")
            local from = edges[(number - 1) % #edges + 1]
            wave = spawn.wave({ what = raider, count = B.waves.count[number], every = 0.7, at = from.pos, radius = 4 })
            board.banner(`Raid {number}`, 2, { small = `from the {from.name}`, color = board.style.bad })
            audio:play("lose", { vol = 0.6 })
        end,
        tick = function(g)
            if wave.done then g:go(if number == #B.waves.count then "over" else "build", true) end
        end,
    },
    over = {
        start = function(g, won)
            g.secs = time.now
            record = won and score.best("time", g.secs, "low")
            audio:play(if won then "win" else "lose")
        end,
        tick = function(g)
            if g.t > 1.5 and input:pressed("use") then again() end
        end,
        draw = function(g)
            local alive = core.alive and health.of(core).hp or 0
            board.list({
                { "Time", score.time(g.secs, 0), mark = record },
                { "Core", `{math.ceil(alive)} of {B.core.hp}` },
                { "Raids", `{if alive > 0 then number else number - 1} of {#B.waves.count}` },
            }, { title = if alive > 0 then "The core holds" else "The core is lost" })
            board.press("use", "Play again")
        end,
    },
}, "build")

on("died", function(ev)
    local e = ev.who
    if e == core then
        core.visible = false
        cam:shake(1)
        audio:play("boom", { vol = 0.9 })
        fx:burst({ kind = "sparks", pos = core.pos, count = 300, vel = UP * 3, spread = 9, size = 0.04, life = 1.6,
            gravity = 6, color = { 9, 4, 1, 1 } })
        game:go("over", false)
        return
    elseif towers.fell(e) then
        return
    end
    local w = workers[e]
    if w then w.mark:remove() end
    workers[e], raiders[e] = nil, nil
    e:halt()
    e:play("fall", { hold = true })
    e.solid = false
    go(function()
        wait(0.9)
        tween(0.9, function(k) if e.alive then e.dissolve = k end end)
        wait(0.95)
        if e.alive then e:remove() end
    end)
end)
on("hurt", function(ev)
    if ev.who == core then
        audio:play("hit", { vol = 0.5 })
        cam:shake(0.15)
    end
end)

function start()
    pointer.show(true)
    audio:loop("wind", "wind", 0.25, 2)
    local ore = world:all("ore")
    for i = 1, 4 do
        local a = i * 1.57
        local e = crew.make(v3(math.cos(a), 0, math.sin(a)) * 2.6)
        if i < 3 then crew.gather(e, workers[e], ore[i]) end
    end
    local small = `Gather ore, build towers, keep the core alive through {#B.waves.count} raids`
    board.banner("TITLE", 3, { small = small })
end
function tick(dt)
    if input:pressed("pause") then menu.pause({ restart = again, note = CREDIT }) end
    eye:tick(dt, input)
    if game.name ~= "over" then command() else towers.show(nil) end
    crew.tick(dt)
    for _, e in world:all("raider") do
        if raiders[e] then raid(e, raiders[e], dt) end
    end
    towers.tick(dt)
    core.glow = damp(core.glow, 1.6, 3, dt)
    core.yaw = time.now * 14
end

-- Costs beside the keys, grey while they are too high
local function offer(action, text, cost, x)
    local a = if score.get("ore") >= cost then 1 else 0.45
    ui:rect(x, 982, 300, 58, { 0.02, 0.025, 0.035, 0.6 * a }, 8)
    glyphs.hint(action, text, x + 14, 1011, 34, a)
    ui:text(x + 284, 1018, tostring(cost), { size = 20, align = 1, color = { 0.45, 0.9, 1, a } })
    return x + 316
end
function draw()
    local blue = { 0.45, 0.9, 1, 1 }
    board.count(score.get("ore"), { at = "top left", icon = "mark", text = "ore", color = blue, key = "ore" })
    board.count(#world:all("worker"), { at = "top left", icon = "dot", text = "workers", key = "workers" })
    local h = health.of(core)
    board.bar(h.k, { at = "top right", text = "Core", low = 0.35 })
    if game.name == "over" then return end
    offer("worker", "Worker", B.worker.cost, offer("turret", "Tower", B.turret.cost, 46))
    board.keys({
        { "select", "Choose, drag for several" }, { "order", "Send to ore or anywhere" }, { "move", "Move the view" },
        { "wheel", "Zoom" },
    }, { x = 46, y = 926, secs = 24 })
    -- Health of everybody who has been hurt
    for _, tag in { "worker", "raider", "tower" } do
        for _, e in world:all(tag) do
            local l = health.of(e)
            if not l or l.dead or l.k >= 1 then continue end
            local x, y, seen = ui:project(e.pos + UP * 2.1)
            if not seen then continue end
            ui:rect(x - 21, y - 3, 42, 6, { 0, 0, 0, 0.6 }, 3)
            ui:rect(x - 20, y - 2, 40 * l.k, 4, if tag == "raider" then board.style.bad else { 0.4, 0.9, 0.5, 1 }, 2)
        end
    end
end
