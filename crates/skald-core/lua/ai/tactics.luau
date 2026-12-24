-- Absprache im Trupp. Zweimal in der Sekunde sieht jeder nach, wie es um seine Leute steht, und verteilt Aufgaben,
-- siehe `skald/ai/squad/roles`. Wer sucht, bekommt einen eigenen Bereich. Fallen zu viele, zieht sich der Rest zum
-- Sammelpunkt zurück.
-- Im Trupp: ai.squad("yard", { flankers = 1, morale = 0.4, rally = v3(…), regroup = 15, advance = 10, together = … })
local mind = require("skald/ai/mind")
local squad = require("skald/ai/squad")
local roles = require("skald/ai/squad/roles")
local T = { say = squad.say }

-- So oft wird geplant, und so weit weg von jedem Zuschauer genügt ein Drittel davon
local EACH, FAR = 0.5, 60
-- So weit hören sie einander im Kampf
local VOICE = 30

local function by_id(a, b) return a.e.id < b.e.id end
local function fit(m) return m.e.alive and not m.gone and not m.asleep end

-- Wie viele stehen noch? Unter `morale` weichen sie, bis sie sich gesammelt haben
local function hearts(s, alive, fighting)
    if s.broken and time.now > s.broken then
        s.broken, s.had, s.plan = nil, alive, nil
    end
    local least = s.o.morale or 0
    if least <= 0 or s.broken or not fighting or alive == 0 then return end
    if alive < s.had and alive / s.had <= least then
        s.broken, s.shaken, s.swap, s.plan = time.now + (s.o.regroup or 15), time.now, 0, nil
        T.say(fighting, "fall back")
        emit("ai:broken", { squad = s, me = fighting, who = fighting.e })
    end
end

-- Einer ist gefallen: Wer am nächsten steht, ruft es den anderen zu
local function mourn(s, dead)
    dead.missed = true
    if not dead.e.alive then return end
    local best, near = nil, VOICE
    for _, m in s.list do
        local d = if fit(m) then dist(m.e.pos, dead.e.pos) else VOICE
        if d < near then
            best, near = m, d
        end
    end
    if best then T.say(best, "man down", { pos = dead.e.pos }) end
end

-- Wer den Gegner verlor, während ein anderer ihn noch sieht, erfährt, wo er steht
local function share(fighters, seekers)
    for _, m in seekers do
        for _, f in fighters do
            if m.foe and f.foe and f.foe.seen and f.foe.who == m.foe.who and dist(f.e.pos, m.e.pos) < VOICE then
                m.e:tell(f.foe.who, f.foe.pos, 1)
                break
            end
        end
    end
end

local function plan(s)
    local alive, fighters, seekers = 0, {}, {}
    -- Wer etwas gerufen hört, darf dabei jemanden aus dem Trupp nehmen
    for _, m in table.clone(s.list) do
        if fit(m) then
            alive += 1
            if m.level == "combat" and m.foe then
                table.insert(fighters, m)
            elseif m.level == "searching" then
                table.insert(seekers, m)
            elseif m.role or m.task then
                roles.give(m, nil)
            end
        elseif m.gone and not m.missed then
            mourn(s, m)
        end
    end
    hearts(s, alive, fighters[1])
    if s.broken and #fighters + #seekers > 0 then
        s.state = "withdraw"
        table.move(seekers, 1, #seekers, #fighters + 1, fighters)
        roles.withdraw(s, fighters)
    elseif #fighters > 0 then
        s.state = "fight"
        share(fighters, seekers)
        local foe = roles.fight(s, fighters)
        for _, m in seekers do
            roles.give(m, nil, nil, "searches while the others still fight")
        end
        -- Schützen in Deckung kämpfen weiter, auch wenn ihn keiner sieht. Wer da schon sucht, behält seinen Bereich
        if foe.seen then s.hunt[foe.who.id] = nil end
    elseif #seekers > 0 then
        s.state = "search"
        table.sort(seekers, by_id)
        roles.search(s, seekers)
    else
        s.state, s.plan, s.wait = "calm", nil, nil
        if next(s.hunt) ~= nil then s.hunt = {} end
    end
end

function T.update()
    for _, name in squad.order do
        local s = squad.all[name]
        if time.now < s.next or #s.list == 0 then continue end
        local lead = s:lead()
        s.next = time.now + EACH * (if lead and lead.e.watched > FAR then 3 else 1)
        plan(s)
    end
end

-- Alle derselben Mannschaft im Umkreis erfahren, wo er ist. Rückgabe: wie viele es waren
function T.alarm(me, radius)
    local foe, n = me.foe, 0
    if not foe then return 0 end
    for _, m in mind.list do
        if m ~= me and fit(m) and m.team == me.team and dist(m.e.pos, me.e.pos) < radius then
            m.e:tell(foe.who, foe.pos, 1)
            n += 1
        end
    end
    return n
end

return T
