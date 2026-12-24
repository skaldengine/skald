-- Trupps: Einer sieht etwas, alle erfahren es. Jeder weiß, wohin die anderen wollen, und was sie einander zurufen,
-- hört auch das Spiel. Wer zuschlagen darf, steht in `squad/turns`, wer was tut, in `squad/roles`.
local mind = require("skald/ai/mind")
local turns = require("skald/ai/squad/turns")
-- order: die Namen aller Trupps der Reihe nach, sonst verliefe jeder Lauf anders
local M = { all = {}, order = {} }
for k, v in turns do
    M[k] = v
end
local Squad = {}
Squad.__index = Squad

-- o: wie er sich abspricht, siehe `skald/ai/tactics`
function M.get(name, o)
    local s = M.all[name]
    if not s then
        -- Nicht alle Trupps planen im selben Bild
        local first = time.now + #M.order % 8 * 0.06
        s = setmetatable({
            name = name, list = {}, called = 0, o = {}, had = 0, said = {}, hunt = {}, next = first, state = "calm",
        }, Squad)
        M.all[name] = s
        table.insert(M.order, name)
        table.sort(M.order)
    end
    for k, v in o or {} do
        s.o[k] = v
    end
    -- Wer nachrücken soll, braucht Deckung. Jetzt nachsehen, wo welche ist, und nicht mitten im Kampf
    if o and (o.advance or 0) > 0 and nav.ready then nav:cover() end
    return s
end

function Squad:add(me)
    if me.squad == self then return end
    if me.squad then me.squad:leave(me) end
    me.squad = self
    -- Von den Alten steht keiner mehr: Die Neuen fangen ohne deren Verluste an
    if not self:lead() then
        self.had, self.broken, self.plan, self.wait, self.hunt = 0, nil, nil, nil, {}
    end
    self.had += 1
    table.insert(self.list, me)
end

function Squad:leave(me)
    local i = table.find(self.list, me)
    if i then table.remove(self.list, i) end
    -- Wer fiel, zählt weiter als Verlust, wer geht, nicht
    if not me.gone then self.had -= 1 end
    if me.area then me.area.by = nil end
    me.squad, me.role, me.side, me.task, me.area = nil, nil, nil, nil, nil
    M.free(me)
end

-- Der Erste, der noch lebt, führt
function Squad:lead()
    for _, m in self.list do
        if m.e.alive and not m.gone then return m end
    end
    return nil
end

function Squad:others(me)
    local out = {}
    for _, o in self.list do
        if o ~= me and o.e.alive and not o.gone then table.insert(out, o) end
    end
    return out
end

-- Orte aller anderen, für nav:seek { apart = … }. Wer unterwegs ist, zählt dort, wo er hinwill: So laufen nicht zwei
-- hinter dieselbe Kiste
function Squad:places(me)
    local out = {}
    for _, o in self:others(me) do
        table.insert(out, o.taken or o.e.pos)
    end
    return out
end

-- Rufen: Wer in Hörweite ist, weiß danach Bescheid. Braucht einen Moment, wie im Leben.
function Squad:call(me, foe, radius)
    if time.now < self.called then return end
    self.called = time.now + 4
    local at, from = foe.pos, me.e.pos
    emit("ai:call", { me = me, who = me.e, foe = foe.who, squad = self })
    go(function()
        wait(rand(0.35, 0.6))
        for _, o in self:others(me) do
            if o.e.alive and dist(o.e.pos, from) < (radius or 30) then
                wait(rand(0.05, 0.25))
                if o.e.alive and not o.gone and foe.who.alive then o.e:tell(foe.who, at, 1) end
            end
        end
    end)
end

-- Was man dabei ruft. Ein Spiel hängt Stimmen oder Untertitel daran: on("ai:say", …)
-- o: { to = wem, pos = wo, quiet = so viele Sekunden ruft es danach niemand im Trupp noch einmal }
-- Rückgabe: ob er es rief
function M.say(me, what, o)
    o = o or {}
    local s = me.squad
    if o.quiet and s then
        if time.now - (s.said[what] or -math.huge) < o.quiet then return false end
        s.said[what] = time.now
    end
    me:note("say", what, if o.to then "to " .. o.to.e.name else "")
    emit("ai:say", {
        me = me, who = me.e, what = what, to = o.to and o.to.e, pos = o.pos, foe = me.foe and me.foe.who,
        squad = s and s.name,
    })
    return true
end

-- Reihe und Glied: Alle folgen dem ersten. form: "column", "line", "wedge" oder eigene Plätze { {rechts, dahinter} … }
function Squad:formation(form, o)
    o = o or {}
    local gap = o.gap or 1.5
    local lead = self:lead()
    local i = 1
    for _, m in self.list do
        if m ~= lead and m.e.alive and not m.gone then
            i += 1
            local k, side = math.floor(i / 2), if i % 2 == 0 then -1 else 1
            local right, back
            if type(form) == "table" and form[i - 1] then
                right, back = form[i - 1][1], form[i - 1][2]
            elseif form == "line" then
                right, back = side * k * gap, 0.01
            elseif form == "wedge" then
                right, back = side * k * gap, k * gap
            else
                right, back = (o.wide or 0) * side, if o.wide then k * gap else (i - 1) * gap
            end
            m.e:go_to({ lead.e, right = right, back = back }, { speed = o.speed or 2.4, near = 0.3 })
        end
    end
end

-- Wer geht, gibt seine Marken zurück
table.insert(mind.left, function(me)
    if me.squad then me.squad:leave(me) else M.free(me) end
end)

on("spotted", function(ev)
    local me = mind.of(ev.who)
    -- Eine Leiche zu sehen, ist kein Grund zu rufen
    if mind.dead and mind.dead(ev.by) then return end
    if me and me.squad then me.squad:call(me, { who = ev.by, pos = ev.pos }) end
end)

return M
