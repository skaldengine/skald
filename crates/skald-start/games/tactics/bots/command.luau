-- scene: start
-- time: 420
-- Bot for `skald test`: plays every battle with the mouse. It lets the others come for two turns, strikes whom it can
-- reach, heals who needs it. Nothing in this game depends on luck: if a number in units.toml changes, it may lose.
local phase = require("skald/phase")
local field = require("field")
local foes = require("foes")
local BATTLES = data("battles").battle
local PATIENCE = 2 -- turns until it walks towards them
local todo, seen, turn, won, spare = {}, {}, 0, 0, 0
local rest = { pad = false, pointer_x = 960, pointer_y = 1060 }

on("phase", function(ev)
    if ev.name == "ready" then turn = 0 end
    if ev.name == "ours" then
        turn += 1
        table.clear(seen)
        if turn > 25 then fail(`'{field.name}' does not come to an end`) end
    end
    if ev.name ~= "over" then return end
    if #field.alive(true) == 0 then fail(`beaten in '{field.name}' after {turn} turns`) end
    won += 1
    if won == #BATTLES then pass(`all {won} battles won in {field.turns} turns`) end
end)
local function add(o, frames)
    for _ = 1, frames do
        table.insert(todo, o)
    end
end
local function click(c)
    local x, y = ui:project(field.grid:pos(c.x, c.z))
    rest = { pad = false, pointer_x = x, pointer_y = y }
    add(rest, 2)
    add({ pad = false, pointer_x = x, pointer_y = y, select = true }, 2)
    add(rest, 3)
end
local function needy(u)
    local best = nil
    for _, t in field.alive(true) do
        if t == u or field.hurt(t) < 4 or not field.spot(u, t) then continue end
        if not best or t.d.hp - field.hurt(t) < best.d.hp - field.hurt(best) then best = t end
    end
    return best
end
local function think()
    for _, u in field.alive(true) do
        if u.acted or seen[u] then continue end
        if field.chosen ~= u then return click(u) end
        local t = u.d.heal and needy(u) or foes.choose(u)
        if t then return click(t) end
        seen[u] = true
        local c = turn > PATIENCE and field.closer(u, field.alive(false))
        if c then return click(c) end
    end
    add({ pad = false, pointer_x = 960, pointer_y = 1060, end_turn = true }, 2)
    add(rest, 3)
end
return function(dt)
    if #todo > 0 then return table.remove(todo, 1) end
    spare = if phase.is("ours") and not field.busy then spare + dt else 0
    if spare > 0.1 then think() end
    return rest
end
