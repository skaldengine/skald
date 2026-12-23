-- Belongs to scenes/pvp.toml: four against four for the middle of an old engine works. Alone with seven bots, or with
-- others: `skald play --scene pvp --host`, `skald play --scene pvp --join <address>`. The same script everywhere.
-- Rules in matches/depot*.toml, one after another; N goes on to the next one, alone or as the host. Without teams:
-- `store.matches = { "depot_solo" }`. A second person joins at the same screen with D-pad right on a pad.
-- `store.lobby = true`: a waiting room before each match, Enter = ready, arrows = vote.
-- V = first or third person, B = other equipment, Tab = table, G and F = abilities
local online = require("skald/match/online")
local charge = require("pvp/charge")
require("pvp/signs")

local SETS = { "assault", "breacher", "marksman" }
local game
local chooser = 0 -- how visible the choice of equipment is

local PADS = { "pad1", "pad2", "pad3", "pad4" }

function start()
    input:apart(true)
    game = online.new(store.matches or { "depot", "depot_flag", "depot_charge" }, {
        name = store.name or "You", team = "amber", loadout = "assault", level = store.level or "normal",
        view = store.view or "first", ranks = true, lobby = store.lobby,
    })
end

-- The next set of weapons, from the next life on
local function other_set(me)
    local i = table.find(SETS, me.loadout) or 1
    game:equip(me, SETS[i % #SETS + 1])
    chooser = 3
end

function tick(dt)
    for _, me in game.locals do
        local i = me.s.seat and me.s.seat.input or input
        if i:pressed("loadout") then other_set(me) end
        if me.alive and i:pressed("ping") then game:point(me) end
    end
    for _, d in PADS do
        local i = input:device(d)
        if i.connected and i:pressed("join") and not online.leave(d) then online.join(d) end
    end
    if input:pressed("match") then online.next() end
    online.update(dt)
    charge.tick(game, dt)
    chooser = math.max(0, chooser - time.real_dt)
end

function draw()
    game:draw()
    local me = game.me
    local a = math.max(clamp(chooser, 0, 1), if game.phase == "warmup" then 1 else 0)
    if a <= 0 or not me or not me.alive or cam.views > 1 then return end
    for i, name in SETS do
        local on = name == me.loadout
        ui:label(ui.width / 2 + (i - 2) * 190, 880, game.cfg.loadouts[name].title, {
            style = "hud", size = if on then 26 else 21, align = 0.5, shadow = 0.8,
            color = if on then { 1, 0.95, 0.85, a } else { 0.8, 0.85, 0.9, 0.5 * a },
        })
    end
    ui:label(ui.width / 2, 915, `{ui:key("loadout")} other equipment`, {
        style = "hud", size = 15, align = 0.5, shadow = 0.8, color = { 0.8, 0.85, 0.9, 0.6 * a },
    })
end
