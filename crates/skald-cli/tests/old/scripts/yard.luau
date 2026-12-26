local combat = require("skald/combat")
local leute = require("skald/crowd")

local held, foe, guest = world:find("held"), world:find("foe"), world:find("guest")
local blade, cup = world:find("held_waffe"), world:find("cup")
local f = combat.fighter(held, { hp = 100, poise = 10, team = "held" })
local g = combat.fighter(foe, { hp = 40, poise = 5, team = "foe" })
local BLOW = { clip = "schlag", damage = 20, bone = "hand_r", radius = 0.4, turn = 300 }

store.seen = {}
local function seen(what) store.seen[what] = true end

on("clip:an", function() seen("mark_on") end)
on("clip:aus", function() seen("mark_off") end)
on("clip:frei", function() seen("mark_free") end)
on("clip:drehen_aus", function() seen("mark_turn_off") end)
on("stagger", function(ev) ev.f:action("taumeln", "reel") end)
on("anim", function(ev)
    if ev.name == "an" and ev.who.name == "held" then seen("blade_is_mine") end
end)

function start()
    cup:attach(held, "hand_links", v3(0, 0, 0))
    leute.linse = 0
    leute.walk(guest, {
        punkte = { v3(5, 0, 0), v3(5, 0, 2), v3(5, 0, 4) },
        speed = 2,
        halt = { [2] = { secs = 0.2, blick = v3(0, 1, 0) } },
        ende = function() seen("walk_done") end,
    })
    fx:burst({ kind = if held then "funke" else "brocken", pos = foe.pos, count = 3 })
    fx:burst({ kind = if blade then "staub" else "glut", pos = foe.pos, count = 3 })
    fx:play("flamme", { pos = foe.pos })
    fx:play("gischt", { pos = foe.pos })
end

function tick(dt)
    leute.update(dt)
    f:update(dt, foe)
    g:update(dt, held)
    if leute.linse == 0 and guest.pos.z > 1 then seen("walks") end
    if f.state == "angriff" then seen("attack") end
    if g.state == "taumeln" and not g:ready() then seen("stagger") end
    if g.state == "tot" then
        seen("dead")
        if f.state == "frei" then f:action("szene", "schlag") end
        if f.state == "szene" and f.t > 1.2 then seen("scene") end
    elseif f.state == "frei" and f:ready() then
        f:attack(BLOW)
    end
end
