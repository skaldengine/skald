-- Befehle für Begleiter: folgen, warten, hingehen, angreifen, und wen sie von sich aus angreifen. Was gilt, steht in
-- `me.data` und damit im Spielstand.
--   ai.order(e, "wait")      ai.order(ai.company(hero), "attack", troll)
local mind = require("skald/ai/mind")
local squad = require("skald/ai/squad")
local who = require("skald/who")
local P = require("skald/parts")
local O = { list = {} }

-- So lange geht ihn jemand etwas an, der ihn oder seinen Anführer angriff
local MARK = 12
-- So lange sucht er den, den er angreifen soll
local LOST = 8
local STANCES = { "guard", "defend", "passive" }
local ORDERS = { "follow", "wait", "go", "attack" }

-- Angaben prüfen, die nur einer von wenigen Texten sein dürfen
function O.check(o, where)
    for key, list in { order = { "follow", "wait" }, stance = STANCES } do
        if o[key] and not table.find(list, o[key]) then
            error(`{where}: {key} cannot be '{o[key]}'. There are: {table.concat(list, ", ")}`, 0)
        end
    end
end

-- Wem er folgt: `of` aus seinen Angaben, sonst dem Spieler, der ihm am Anfang am nächsten ist
function O.lead(me)
    local l = me.lead
    if l and l.alive then return l end
    if l then me.vanished = time.now end
    if me.company.of then
        me.lead = world:find(me.company.of)
    else
        local p = who.near(me.e.pos)
        me.lead = p and p.e
    end
    return me.lead
end
-- Wie schnell und wohin, in der Ebene. Anführen kann auch etwas, das keine Figur ist
function O.vel(e) return if e.height > 0 then flat(e.vel) else v3() end
-- Wo er warten soll, nil = nirgends
function O.place(me)
    local d = me.data
    return if d.order == "wait" and d.ox then v3(d.ox, d.oy, d.oz) else nil
end
local function put(me, p)
    local d = me.data
    d.order, d.ox, d.oy, d.oz = "wait", p.x, p.y, p.z
end
O.put = put

-- Für `Mind:look_around`: Wie sehr geht ihn dieser Gegner an? nil = gar nicht
function O.judge(me, k)
    local foe = k.who
    if foe == me.target then return 3 end
    local stance = me.data.stance
    if stance == "passive" or foe == me.lead then return nil end
    local marked = (me.marks[foe.id] or 0) > time.now
    if stance == "defend" and not marked then return nil end
    -- Wen er schon hat, dem geht er etwas weiter nach
    local far = me.company.guard * (if me.foe and me.foe.who == foe then 1.4 else 1)
    local lead = O.lead(me)
    local post = O.place(me) or lead and lead.pos or me.home
    if dist(k.pos, post) > far then
        -- Wer ihm auf den Leib rückt, zählt auch weiter draußen
        if dist(me.e.pos, post) > far or dist(k.pos, me.e.pos) > 3 then return nil end
    end
    return if marked then 0.4 else 0
end

-- Wer den Anführer oder ihn selbst angreift, und wen der Anführer angreift
local function mark(victim, by)
    if #O.list == 0 or not by or by == victim or not by.alive or not victim.alive then return end
    for _, me in O.list do
        if not me.e.alive or me.gone then continue end
        local foe
        if victim == me.e or victim == me.lead then
            foe = by
        elseif by == me.lead and nav:foes(me.team, victim.team) then
            -- Einem Freund, den er aus Versehen trifft, tun sie nichts
            foe = victim
        end
        if not foe or foe == me.e or foe == me.lead or foe.team ~= "" and foe.team == me.team then continue end
        me.marks[foe.id] = time.now + MARK
        me.e:tell(foe, foe.pos, 1)
    end
end
on("damage", function(ev) mark(ev.f.e, ev.by and ev.by.e) end)
on("hurt", function(ev) mark(ev.who, ev.by) end)

-- Lebt der noch, den er angreifen soll, und ist er noch zu finden?
function O.watch(me)
    local t = me.target
    local k = t and t.alive and not mind.dead(t) and me.e:knows(t)
    if not k or k.since > LOST then me.target = nil end
    -- So lange geht er auch dorthin, wo er ihn gerade nicht sieht
    me.o.lose = if me.target then LOST + 1 else me.company.lose
end

-- Alle, die ihm folgen. Ohne Angabe alle Begleiter
function O.company(lead)
    local out = {}
    for _, me in O.list do
        if me.e.alive and not me.gone and (not lead or O.lead(me) == lead) then table.insert(out, me) end
    end
    return out
end

local function give(me, what, x, k, n)
    local d = me.data
    if table.find(STANCES, what) then
        d.stance = what
        if what == "passive" then me.target = nil end
    elseif what == "attack" then
        if not x.alive or x == me.e or x == me.lead then return end
        me.target = x
        me.e:tell(x, x.pos, 1)
    else
        me.target = nil
        if what == "follow" then
            d.order = "follow"
        elseif what == "wait" then
            put(me, me.e.pos)
        else
            local to = if type(x) == "vector" then x else x.pos
            to = nav:spot(to) or to
            -- Zu mehreren stehen sie im Kreis darum
            if n > 1 then to = nav:walk(to, to + dir_of(k * 360 / n) * 0.9) end
            put(me, to)
        end
        -- Was er gerade ohne Kampf tat, fängt er neu an. Wer am Boden liegt, merkt es sich für später
        if me.level ~= "combat" and not me.down then me:quit() end
    end
    me.next = 0
    emit("ai:order", { me = me, who = me.e, order = what, foe = me.target, pos = O.place(me) })
end

-- whom: ein Ding, sein Name, der Name eines Trupps oder eine Liste. x: wohin, oder wen.
-- Rückgabe: wie viele es hörten
function O.order(whom, what, x)
    if not table.find(ORDERS, what) and not table.find(STANCES, what) then
        local all = table.concat(ORDERS, ", ") .. ", " .. table.concat(STANCES, ", ")
        error(`ai.order: there is no order '{what}'. There are: {all}`, 2)
    end
    local kind = type(x)
    if what == "attack" and kind ~= "userdata" then error('ai.order(…, "attack", who) needs somebody to attack', 2) end
    if what == "go" and kind ~= "vector" and kind ~= "userdata" then
        error('ai.order(…, "go", place) needs a place or a thing', 2)
    end
    if not world.decides or kind == "userdata" and not x.alive then return 0 end
    if type(whom) == "string" then
        local s = squad.all[whom]
        whom = if s then table.clone(s.list) else world:find(whom)
    end
    local list, all = {}, if type(whom) == "table" and not whom.e then whom else { whom }
    for _, m in all do
        local me = if type(m) == "userdata" then mind.of(m) else m
        if me and me.company and me.e.alive and not me.gone then table.insert(list, me) end
    end
    for k, me in list do
        if me.e.alive then give(me, what, x, k, #list) end
    end
    return #list
end

-- Mit dem Bauteil `use` und ohne eigenes Skript: warten und wieder mitkommen
on("used", function(ev)
    local me = mind.of(ev.who)
    if not me or not me.company or me.down or ev.by ~= me.lead then return end
    local u = P.of(ev.who, "use")
    if u and (u.o.run or u.o.sends ~= "") then return end
    O.order(me, if me.data.order == "wait" then "follow" else "wait")
end)

table.insert(mind.left, function(me)
    local k = table.find(O.list, me)
    if k then table.remove(O.list, k) end
end)
return O
