-- Haltung und Tod für Figuren, denen niemand ein Skript schreibt: clips = { calm, combat, hurt, death }
local mind = require("skald/ai/mind")

on("ai:level", function(ev)
    local c = ev.me.clips
    if not c or not c.combat or ev.me:dead() then return end
    ev.who:base(if ev.level == "combat" or ev.level == "searching" then c.combat else c.calm)
end)
on("stagger", function(ev)
    local me = if ev.f.e.alive then mind.of(ev.f.e) else nil
    if me and me.clips and me.clips.hurt then ev.f:action("taumeln", me.clips.hurt, { fade = 0.05 }) end
end)

local function lie(me, o)
    me.e.solid, me.e.hurtable = false, false
    if not me.f then
        me.e:play(me.clips.death, o)
        return
    end
    me.f:action("tot", me.clips.death, o)
    me.f.state, me.f.free = "tot", false
end
local function fall(e, o)
    local me = mind.of(e)
    if me and e.alive and me.clips and me.clips.death then lie(me, o) end
end
on("death", function(ev) fall(ev.f.e, { hold = true, fade = 0.08 }) end)
on("died", function(ev) fall(ev.who, { hold = true, fade = 0.08 }) end)
-- Aus einem Spielstand: Er lag schon da
on("ai:fallen", function(ev) fall(ev.who, { hold = true, fade = 0, speed = 50 }) end)
return true
