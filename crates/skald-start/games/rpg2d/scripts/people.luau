-- Who and what can be talked to and read, and the shop. The words are in dialogue/
local parts = require("skald/parts")
local logic = require("skald/logic")
local act = require("skald/act")
local dialogue = require("skald/dialogue")
local box = require("skald/dialogue/box") -- conversations in a window with a portrait: skald docs dialogue
local hero = require("hero")
local show = require("show")
box.options.sound = "click"

-- Name of a thing in the scene and the conversation it begins
local TALK = {
    marrit = "marrit", odo = "odo", pim = "pim", bram = "bram",
    receipt = "things/receipt", road = "things/road", well = "things/well", notice = "things/notice",
}
on("used", function(ev)
    local talk = TALK[ev.who.name]
    if talk then dialogue.start(talk) end
end)

-- Odo says "~ trade()", and his shop opens as soon as he has finished talking
local shop = false
logic.add("trade", function() shop = true end)
on("talk_end", function()
    if shop then act.page("shop", "odo") end
    shop = false
end)

local P = {}
-- Gives a thing a conversation. `talk` is its name or a function that returns one, `free` says whether it is there now
function P.talk(e, text, talk, free, high)
    parts.add(e, "use", {
        text = text,
        reach = 2.6,
        offset = v3(0, high or 1.2, 0),
        free = free,
        run = function() dialogue.start(if type(talk) == "function" then talk() else talk) end,
    })
end
-- They look at whoever comes near, and otherwise in front of them
local near = {}
function P.step()
    for _, name in { "marrit", "odo", "pim", "bram" } do
        local e = world:find(name)
        if not e or dialogue.active then continue end
        local _, far = show.way(e.pos, hero.who.pos)
        if far < 3.4 then
            e:look(hero.who)
            near[name] = true
        elseif near[name] then
            near[name] = nil
            e:play("idle_down")
        end
    end
end

return P
