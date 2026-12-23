-- Belongs to scenes/pvp.toml: four against four, seven of them bots, for the middle of an old engine works.
-- The rules stand in matches/depot.toml. V = first or third person, B = other equipment, Tab = table, G and F = abilities
local shooter = require("skald/shooter")
local match = require("skald/match")
local replay = require("skald/match/replay")
local play = require("skald/shooter/play")

-- What is left of a bullet in a wall. Any other surface takes `any`
local holes = require("skald/shooter/impact").holes
holes.any, holes.metal, holes.wood = "pvp_loch_stein", "pvp_loch_metall", "pvp_loch_holz"

local SETS = { "assault", "breacher", "marksman" }
local game, me
local chooser = 0 -- how visible the choice of equipment is

function start()
    game = match.new("depot")
    me = game:join({ name = store.name or "You", player = true, team = "amber", loadout = "assault" })
    game:fill({ level = store.level or "normal" })
    shooter.play(me.s, { view = store.view or "first" })
    replay.start(game)
    game:begin()
end

-- The next set of weapons, from the next life on, or at once while nothing counts yet
local function other_set()
    local i = table.find(SETS, me.loadout) or 1
    game:equip(me, SETS[i % #SETS + 1])
    chooser = 3
end

-- What only this player hears: the own hits, and how the middle changes hands
on("struck", function(n)
    local e = me and n.s == me.s and shooter.of(n.e)
    if e and not e:dead() then audio:play("ui_pvp_treffer", { vol = 0.7 }) end
end)
on("match:kill", function(n)
    if n.by == me and n.p ~= me then audio:play("ui_pvp_toter") end
end)
on("match:zone", function(n)
    if n.what == "taken" then audio:play(if n.team == me.team then "ui_pvp_zone" else "ui_pvp_verloren") end
end)

function tick(dt)
    if input:pressed("loadout") then other_set() end
    if input:pressed("ping") and me.alive then game:point(me) end
    shooter.update(dt)
    game:update(dt)
    chooser = math.max(0, chooser - time.real_dt)
end

function draw()
    play.draw()
    game:draw()
    local a = math.max(clamp(chooser, 0, 1), if game.phase == "warmup" then 1 else 0)
    if a > 0 and me.alive then
        for i, name in SETS do
            local on = name == me.loadout
            ui:text(ui.width / 2 + (i - 2) * 190, 1010, game.cfg.loadouts[name].title, {
                size = if on then 26 else 21, align = 0.5, shadow = 0.8,
                color = if on then { 1, 0.95, 0.85, a } else { 0.8, 0.85, 0.9, 0.5 * a },
            })
        end
        ui:text(ui.width / 2, 1042, `{ui:key("loadout")} other equipment`, {
            size = 15, align = 0.5, shadow = 0.8, color = { 0.8, 0.85, 0.9, 0.6 * a },
        })
    end
end
