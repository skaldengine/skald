-- Belongs to scenes/start.toml. The same script for playing alone with bots, as the host and as somebody who joins:
--   skald play                   alone
--   skald play --host            others may come
--   skald play --join ADDRESS    go to them, with --watch only to look on
-- Rules, teams and equipment are in matches/, weapons in weapons/. How it works: skald docs matches
local online = require("skald/match/online")
local board = require("skald/match/board")
local menu = require("skald/menu") -- pause, settings: skald docs settings
local CREDIT = "Made with Skald" -- shown in the pause menu. We are glad if you keep it, but you may delete it

local SETS = { "assault", "breacher" }
local game

board.look.sounds.hit = "hit"

function start()
    audio:loop("wind", "wind", 0.25, 2)
    game = online.new({ "hold", "flags", "last" }, {
        team = "amber", loadout = "assault", level = "normal", view = "third",
        -- Who is there, what comes next, who is ready. `least = 2` waits for a second person
        lobby = { least = 1, secs = 20 },
    })
end

on("match:zone", function(ev)
    if ev.what == "taken" then audio:play("point", { vol = 0.5 }) end
end)
on("match:flag", function(ev)
    audio:play(if ev.what == "captured" then "point" else "click", { vol = 0.5 })
end)
on("match:win", function(ev)
    if not ev.over or not game or not game.me then return end
    audio:play(if ev.team == game.me.team then "win" else "lose", { vol = 0.6 })
end)
on("hurt", function(ev)
    if game and game.me and ev.s == game.me.s then audio:play("hurt", { vol = 0.4 }) end
end)
on("blast", function(ev) audio:play("boom", { pos = ev.pos }) end)

function tick(dt)
    if input:pressed("pause") then menu.pause({ note = CREDIT }) end
    local me = game.me
    if me then
        -- Other weapons, from the next life on
        if input:pressed("loadout") then
            local i = table.find(SETS, me.loadout) or 1
            game:equip(me, SETS[i % #SETS + 1])
        end
        if me.alive and input:pressed("ping") then game:point(me) end
    end
    online.update(dt)
end

function draw() game:draw() end
