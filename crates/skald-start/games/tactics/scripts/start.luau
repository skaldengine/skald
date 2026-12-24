-- Belongs to scenes/start.toml. Three against many, turn by turn: each of ours walks once and strikes once. Then the
-- others do the same. Nothing depends on luck. Battles stand in battles.toml, figures in units.toml.
local board = require("skald/board")
local phase = require("skald/phase")
local pointer = require("skald/pointer")
local score = require("skald/score")
local menu = require("skald/menu") -- pause, settings, title: skald docs settings
local field = require("field") -- scripts/field.luau: the board and everybody on it
local foes = require("foes") -- scripts/foes.luau: what the others do
local show = require("show") -- scripts/show.luau: colours of the squares, health, numbers
local CREDIT = "Made with Skald" -- shown in the pause menu. We are glad if you keep it, but you may delete it

local BATTLES = data("battles").battle

local back = {} -- ways that can be taken back
local ring -- under the pointer
local last, pause = v3(), 0
local game
pointer.key = "select"
store.battle = math.min(store.battle or 1, #BATTLES) -- there may be fewer than last time
field.turns = store.turns or 0 -- of all battles so far

local function again()
    store.battle, store.turns = 1, 0
    world:load("start")
end

-- Our turn --------------------------------------------------------------------
local function choose(u)
    field.chosen = u
    if u then audio:play("click", { vol = 0.4 }) end
    show.squares()
end
local function no() audio:play("click", { vol = 0.4, pitch = 0.6 }) end

-- Something that takes a moment. Nobody can give orders meanwhile
local function run(f)
    field.busy = true
    show.squares()
    go(function()
        f()
        field.busy = false
        if game.name ~= "ours" then return end
        if #field.alive(false) == 0 then
            game:go("over", true)
            return
        end
        if field.chosen and field.chosen.acted then field.chosen = nil end
        show.squares()
        for _, u in field.alive(true) do
            if not u.acted then return end
        end
        game:go("theirs")
    end)
end
local function order(u, t, x, z)
    if t then
        local s = field.spot(u, t)
        if u.acted or not s then return false end
        run(function()
            back = {}
            if s.steps > 0 then field.walk(u, s.x, s.z) end
            field.act(u, t)
        end)
        return true
    end
    for _, c in field.reach(u) do
        if c.steps == 0 or c.x ~= x or c.z ~= z then continue end
        table.insert(back, { u = u, x = u.x, z = u.z, yaw = u.e.yaw })
        run(function() field.walk(u, x, z) end)
        return true
    end
    return false
end
local function confirm()
    local c, u = field.cell, field.chosen
    if not c then return end
    local t = field.at(c.x, c.z)
    if u and u ~= t then
        local friend = t ~= nil and t.ours == u.ours
        if friend and (not u.d.heal or u.acted or field.hurt(t) == 0) then
            choose(if t.acted then nil else t)
        elseif not order(u, t, c.x, c.z) then
            if friend and not t.acted then choose(t) else no() end
        end
    elseif t and t.ours and not t.acted and u ~= t then
        choose(t)
    else
        choose(nil)
    end
end
local function undo()
    local b = table.remove(back)
    if not b then return no() end
    b.u.x, b.u.z, b.u.moved = b.x, b.z, false
    b.u.e:teleport(field.grid:pos(b.x, b.z), b.yaw)
    choose(b.u)
end
local function follow()
    local list, from = field.alive(true), 0
    for i, u in list do
        if u == field.chosen then from = i end
    end
    for i = 1, #list do
        local u = list[(from + i - 1) % #list + 1]
        if not u.acted then
            field.cell = { x = u.x, z = u.z }
            return choose(u)
        end
    end
end
-- The ring follows the mouse, or walks from square to square
local function aim(dt)
    local before, g = field.cell, field.grid
    pause -= dt
    local p = v3(pointer.x, pointer.y)
    if p ~= last then
        last = p
        local at = pointer.ground(0)
        if at then
            local x, z = g:cell(at)
            field.cell = if g:inside(x, z) then { x = x, z = z } else nil
        end
    elseif math.abs(input.x) + math.abs(input.y) < 0.5 then
        pause = 0
    elseif pause <= 0 then
        pause = 0.17
        local c = field.cell or { x = math.ceil(g.wide / 2), z = math.ceil(g.deep / 2) }
        local side = math.abs(input.x) > math.abs(input.y)
        local dx = if side then math.sign(input.x) else 0
        local dz = if side then 0 else -math.sign(input.y)
        field.cell = { x = clamp(c.x + dx, 1, g.wide), z = clamp(c.z + dz, 1, g.deep) }
    end
    local c = field.cell
    ring.visible = c ~= nil and field.tile(c.x, c.z) ~= nil
    if ring.visible then ring.pos = g:pos(c.x, c.z) + UP * 0.01 end
    if not before ~= not c or c and before and (c.x ~= before.x or c.z ~= before.z) then show.squares() end
end

-- What happens ----------------------------------------------------------------
on("died", function(ev)
    for _, u in field.units do
        if u.e == ev.who then field.fall(u) end
    end
    audio:play("hurt", { pos = ev.who.pos })
end)
on("hurt", function(ev) board.pop(ev.who.pos + UP * 2, `-{ev.amount}`, { color = { 1, 0.45, 0.35, 1 } }) end)
on("healed", function(ev) board.pop(ev.who.pos + UP * 2, `+{ev.amount}`, { color = { 0.5, 1, 0.6, 1 } }) end)

local function result(g)
    if not g.won or store.battle < #BATTLES then return end
    board.list({
        { "Battles", #BATTLES },
        { "Turns", field.turns, mark = g.record },
        { "Fewest", score.record("turns") },
    }, { title = "All battles won" })
end
function start()
    ring = world:spawn({ model = "mark", scale = 0.86, glow = 0.7, rt = false })
    pointer.show(true)
    pointer.frame = false
    audio:loop("wind", "wind", 0.2, 2)
    game = phase.new({
        ready = {
            secs = 1.8,
            next = "ours",
            start = function()
                back, field.chosen, field.cell = {}, nil, nil
                field.build(BATTLES[store.battle])
                show.squares()
                board.banner(field.name, 1.8, { small = `Battle {store.battle} of {#BATTLES}: beat them all` })
            end,
        },
        ours = {
            start = function()
                field.turns += 1
                store.turns = field.turns
                back = {}
                -- The others too: then one sees how far they come
                for _, u in field.alive() do
                    u.moved, u.acted = false, false
                end
                follow()
            end,
            tick = function(g)
                if field.busy then return end
                if input:pressed("end_turn") then
                    g:go("theirs")
                elseif input:pressed("next") then
                    follow()
                elseif input:pressed("undo") then
                    undo()
                elseif pointer.click or input:pressed("use") then
                    confirm()
                end
            end,
        },
        theirs = {
            start = function(g)
                choose(nil)
                for _, u in field.alive(false) do
                    u.moved, u.acted = false, false
                end
                go(function()
                    wait(0.4)
                    foes.turn()
                    if #field.alive(true) == 0 then g:go("over", false) else g:go("ours") end
                end)
            end,
        },
        over = {
            start = function(g, won)
                g.won = won
                choose(nil)
                audio:play(if won then "win" else "lose")
                board.banner(if won then "Won" else "Beaten", 2.2)
                g.record = won and store.battle == #BATTLES and score.best("turns", field.turns, "low")
            end,
            tick = function(g)
                if g.t < 2.4 then return end
                if g.won and store.battle < #BATTLES then
                    store.battle += 1
                    g:go("ready")
                elseif input:pressed("use") or pointer.click then
                    -- Lost: the same battle again. All won: from the beginning
                    if g.won then store.battle, store.turns, field.turns = 1, 0, 0 end
                    g:go("ready")
                end
            end,
            draw = function(g)
                if g.t < 2.4 then return end
                result(g)
                board.press("use", if g.won then "Play again" else "Try this battle again")
            end,
        },
    }, "ready")
end
function tick(dt)
    if input:pressed("pause") then menu.pause({ restart = again, note = CREDIT }) end
    aim(dt)
end
function draw()
    show.health(game.name == "ours")
    local who = if game.name == "ours" then "Your turn" elseif game.name == "theirs" then "Their turn" else nil
    if who then board.count(who, { at = "top", key = "who", size = 26 }) end
    board.count(field.name, { at = "top left", key = "name", size = 26 })
    board.count(field.turns, { at = "top right", text = "turns", key = "turns" })
    show.figure()
    if game.name ~= "ours" then return end
    board.keys({
        { if input.pad then "use" else "select", "Choose, walk, strike" }, { "next", "Next figure" },
        { "undo", "Step back" }, { "end_turn", "End turn" },
    }, { x = 32, y = 998, a = 0.85 })
end
