-- Begleiter gehen zu Boden, statt zu sterben: [down] in `minds/<name>.toml`. Wer bei ihnen stehen bleibt, hilft ihnen
-- auf. Kommt lange niemand, sterben sie. Dazu alles, was sie heilt.
local mind = require("skald/ai/mind")
local combat = require("skald/combat")
local health = require("skald/health")
local tactics = require("skald/ai/tactics")
local orders = require("skald/ai/companion/orders")
local P = require("skald/parts")
local D = {}

local may = P.may
-- help: Sekunden bis er wieder steht. share: mit so viel Leben. bleeds: Sekunden bis zum Tod, 0 = nie
local KEYS = { clip = may("string"), up = may("string"), aid = may("string"), help = 3, share = 0.4, bleeds = 60 }
-- So nah muss ein Helfer stehen
local NEAR = 1.8

function D.read(raw, where) return P.options({ keys = KEYS }, raw, where .. ".down") end

-- Unverwundbar und ohne Schlag, bis er wieder steht. "szene": Kein Ende eines Clips macht ihn wieder frei
local function helpless(f)
    f.e:attack_end()
    f.hp, f.invuln, f.state, f.act, f.free = 1, math.huge, "szene", nil, false
end
-- Statt zu sterben, aufgerufen von `skald/combat`. Rückgabe: true, wenn er nur zu Boden geht
function D.fall(me, by)
    if me.down then return true end
    me:quit()
    helpless(me.f)
    me.down, me.data.down, me.next = { help = 0, bled = 0, by = by }, true, 0
    tactics.say(me, "down")
    emit("ai:down", { me = me, who = me.e, by = by and by.e })
    return true
end

-- Niemand achtet auf ihn, niemand stößt sich an ihm
local function lie(me, on)
    local e, d = me.e, me.down
    e.hurtable, e.solid = not on, not on
    if on then
        d.team = e.team
        e:senses(nil)
        e.team = ""
    else
        e:senses(me.senses)
        e.team = d.team or me.team
    end
end
local function helper(me)
    local lead = orders.lead(me)
    if lead and not mind.dead(lead) and dist(lead.pos, me.e.pos) < NEAR then
        -- Nur wer stehen bleibt, nicht wer vorbeiläuft
        if vector.magnitude(orders.vel(lead)) < 0.6 then return lead end
    end
    for _, m in orders.list do
        if m.aids == me and m.e.alive then return m.e end
    end
    return nil
end
local function die(me)
    local f, by = me.f, me.down.by
    lie(me, false)
    me.down, me.data.down = nil, nil
    f.hp, f.invuln, f.state = 0, 0, "tot"
    emit("death", { f = f, by = if by and by.e.alive then by else nil })
end
local function rise(me)
    local f, s = me.f, me.down
    lie(me, false)
    me.down, me.data.down = nil, nil
    f:reset()
    f.hp, f.poise, f.invuln = math.max(1, f.max_hp * s.up), f.max_poise, 1.2
    emit("ai:up", { me = me, who = me.e, by = s.who })
end

-- Liegen, bis jemand hilft. c: die Angaben aus [down]
function D.lies(c)
    return {
        name = "down",
        lock = true,
        want = function(me) return if me.data.down then 2 else 0, "is down" end,
        run = function(me)
            -- Aus einem Spielstand liegt er schon
            me.down = me.down or { help = 0, bled = 0 }
            local s, last = me.down, time.now
            helpless(me.f)
            lie(me, true)
            me.e:halt()
            if c.clip then me.e:play(c.clip, { fade = 0.12, hold = true }) end
            while not s.up do
                wait(0.15)
                local dt = time.now - last
                last = time.now
                s.who = helper(me)
                s.help = math.max(0, s.help + (if s.who then dt else -dt) / math.max(c.help, 0.01))
                if s.help >= 1 then
                    s.up = c.share
                elseif not s.who and c.bleeds > 0 then
                    s.bled += dt
                    if s.bled >= c.bleeds then
                        die(me)
                        return
                    end
                end
            end
            if c.up then wait(me.e:play(c.up, { fade = 0.2 })) else me.e:stop(0.3) end
            rise(me)
        end,
        exit = function(me)
            if me.down and me.e.alive then lie(me, false) end
        end,
    }
end

-- Ist es ruhig, helfen sie auch einander
function D.aids(c)
    local function mate(me)
        for _, m in orders.list do
            local s = m.down
            local free = s and not s.up and (not s.aid or s.aid == me or not s.aid.e.alive)
            if m ~= me and free and m.e.alive and m.lead == me.lead and dist(m.e.pos, me.e.pos) < 15 then return m end
        end
        return nil
    end
    return {
        name = "help up",
        want = function(me)
            if me.level == "combat" then return 0 end
            local m = mate(me)
            return if m then 0.6 else 0, m and "helps " .. m.e.name
        end,
        run = function(me)
            local m = mate(me)
            if not m then return end
            m.down.aid, me.cares = me, m
            if not me:reach(m.e.pos, { speed = me.company.speed, near = 1.2 }, 15) then
                wait(1)
                return
            end
            if not m.e.alive then return end
            me:turn_to(m.e.pos, 300)
            me.aids = m
            if c.aid then me.e:play(c.aid, { fade = 0.3, hold = true }) end
            while m.down and m.e.alive do
                wait(0.2)
            end
        end,
        exit = function(me)
            local m = me.cares
            if m and m.down and m.down.aid == me then m.down.aid = nil end
            if me.aids and c.aid and not me.gone then me.e:stop(0.3) end
            me.aids, me.cares = nil, nil
        end,
    }
end

-- Heilen, wer auch immer es ist: Kämpfer oder Bauteil `health`. Wer am Boden liegt, steht davon auf.
-- Rückgabe: wie viel davon ankam
function D.heal(e, amount)
    if amount <= 0 or not world.decides then return 0 end
    local me, f, n = mind.of(e), combat.of(e), nil
    if me and me.down then
        n = math.min(amount, me.f.max_hp)
        me.down.up = me.down.up or n / me.f.max_hp
    elseif f then
        if f:dead() then return 0 end
        n = math.min(amount, f.max_hp - f.hp)
        f:heal(amount)
    else
        n = health.heal(e, amount)
    end
    if n > 0 then emit("ai:healed", { me = me, who = e, amount = n }) end
    return n
end

return D
