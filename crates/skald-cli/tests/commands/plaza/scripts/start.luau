local player = require("skald/player")
local health = require("skald/health")
local score = require("skald/score")
local board = require("skald/board")
local menu = require("skald/menu")

local COINS = 3
local hero = world:find("hero")
local me = player.new(hero, { kind = "third", view = { dist = 4.5, pitch = 16 } })
local over = nil

signal("paid", false)

local function again() world:load("start") end
local function ends(won)
    if over ~= nil then return end
    over = won
    me.active = false
    board.banner(if won then "You are through" else "The guard caught you", 4)
end

on("score", function(ev)
    if ev.key == "coins" and ev.value >= COINS then
        signal("paid", true)
        board.banner("The door opens", 2)
    end
end)
on("goal", function() ends(true) end)
on("died", function(ev) if ev.who == hero then ends(false) end end)

function tick(dt)
    if input:pressed("pause") then menu.pause({ restart = again }) end
    if over ~= nil and input:pressed("use") then again() end
end
function draw()
    board.count(score.get("coins"), { at = "top right", icon = "star", text = `of {COINS}` })
    board.bar(health.of(hero).k, { at = "bottom left", text = "Health", low = 0.3 })
    if over ~= nil then board.press("use", "Play again") end
end
