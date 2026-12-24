-- Was sich alle merken, ohne dass ein Skript es sagt: Er brachte einen von ihnen um, oder einen ihrer Feinde
local mind = require("skald/ai/mind")
local memory = require("skald/ai/memory")
local law = require("skald/ai/law")
local who = require("skald/who")

-- Für einen Begleiter steht der gerade, dem er folgt
local function culprit(by)
    local me = by and by.alive and mind.of(by)
    if me and me.company and me.lead and me.lead.alive then return me.lead end
    return if by and by.alive and by.height > 0 then by else nil
end

local function fell(victim, by)
    by = culprit(by)
    if not by or not victim.alive or by == victim then return end
    local me, team = mind.of(victim), victim.team
    local side = memory.team_of(by)
    if me and me.o.law and me.team ~= side and not nav:foes(me.team, side) then
        law.crime(by, { what = "murder", pos = victim.pos, of = me.team, whom = victim })
        return
    end
    -- Von Wachen erwartet man es, von einem Spieler nicht
    if team == "" or not who.of(by) then return end
    local done = {}
    for _, m in mind.list do
        local t = m.team
        if t == "" or done[t] or not memory.has(m) then continue end
        done[t] = true
        if nav:foes(t, team) and not nav:foes(t, side) then
            memory.deed(by, "defence", { of = t, pos = victim.pos })
        end
    end
end
on("death", function(ev) fell(ev.f.e, ev.by and ev.by.e) end)
on("died", function(ev) fell(ev.who, ev.by) end)

return true
