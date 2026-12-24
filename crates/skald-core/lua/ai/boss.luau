-- Boss: Folgen aus Schlägen und Pausen, Phasen nach seinem Leben, Antworten auf Heilen und Weglaufen, lesbare Ansagen.
-- Beschrieben wird er in `minds/<name>.toml`, siehe docs/en/bosses.md.
local squad = require("skald/ai/squad")
local parts = require("skald/ai/parts")
local frame = require("skald/ai/frame")
local check = require("skald/ai/boss/check")
local tell = require("skald/ai/boss/tell")
local react = require("skald/ai/boss/react")

local far_from = parts.foe_dist
local function now(b) return b.phases[b.at] end

-- In welche Phase gehört er nach seinem Leben? nil: Er ist schon dort
local function due(me)
    local b, left = me.boss, me.f.hp / me.f.max_hp
    local n = b.at
    while b.phases[n + 1] and left <= b.phases[n + 1].below do
        n += 1
    end
    return if n > b.at then n else nil
end

-- Von jetzt an gelten die Zahlen dieser Phase
local function begin(me, n)
    local b, p = me.boss, me.boss.phases[n]
    b.at, me.data.phase, me.f.power = n, n, p.power
    local close = math.huge
    for _, x in p.patterns do
        if x.want > 0 then close = math.min(close, x.near) end
    end
    b.press.reach = close * 0.95
    if p.base then
        local c = table.clone(me.clips or {})
        c.calm, c.combat = c.calm or p.base, p.base
        me.clips = c
        me.e:base(p.base)
    end
end

-- Muss eine Folge abbrechen, weil etwas Wichtigeres ansteht?
local function called(me)
    local a = me.boss.answer
    return due(me) ~= nil or (a ~= nil and time.now >= a.at)
end

-- Nachsetzen, bis der nächste Schlag ankommt. Rückgabe: ob er es tut
local function chase(me, a, secs, speed)
    local e, foe, most = me.e, me.foe.who, a.reach[2]
    if dist(foe.pos, e.pos) > most then
        e:go_to(foe, { speed = speed, near = most * 0.85 })
        wait_for(function() return not foe.alive or dist(foe.pos, e.pos) <= most end, secs)
        e:halt()
    end
    return foe.alive and dist(foe.pos, e.pos) <= most + 0.8
end

local function pause(me, secs)
    local t = 0
    while t < secs and me.foe and me.foe.who.alive do
        t += wait(0)
        -- In diesem Bild kann er ihn verloren haben
        if not me.foe or not me.foe.who.alive then break end
        turn(me.e, yaw_to(me.e.pos, me.foe.who.pos), 160, time.dt)
    end
end

-- Eine Folge von Anfang bis Ende. Läuft in einem Ablauf
local function perform(me, p, speed)
    local b, f = me.boss, me.f
    local phase = now(b)
    b.last, b.doing = p, p.name
    b.cool[p] = time.now + p.cooldown
    me.e:halt()
    squad.hold(me)
    for k, m in p.moves do
        if k > 1 and called(me) then break end
        if not me.foe or not me.foe.who.alive or f:dead() then break end
        me.e:look(me.foe.who)
        if type(m) == "number" then
            pause(me, m * phase.pace)
        else
            -- Beim Nachsetzen kann er vergessen haben, um wen es ging
            if not chase(me, m, p.chase, speed) or not me.foe then break end
            -- Beim Hindrehen kann er ihn aus den Augen verlieren
            local foe = me.foe.who
            me:turn_to(foe.pos, 420)
            squad.struck(me, foe, "melee")
            if not tell.strike(me, m, phase.speed) then break end
        end
    end
    me.rest = time.now + rand(p.pause[1], p.pause[2]) * phase.pace
end

-- Was jetzt möglich wäre
local function open(me)
    local b, d, can = me.boss, far_from(me), {}
    for _, p in now(b).patterns do
        if p.want > 0 and d >= p.beyond and d <= p.near and (b.cool[p] or 0) <= time.now then table.insert(can, p) end
    end
    return can
end
-- Eine davon, nach Gewicht, und nicht zweimal dieselbe, solange es eine andere gibt
local function pick(b)
    local can, sum = {}, 0
    for _, p in b.can do
        if #b.can == 1 or p ~= b.last then
            table.insert(can, p)
            sum += p.want
        end
    end
    local x = rand(0, sum)
    for _, p in can do
        x -= p.want
        if x <= 0 then return p end
    end
    return can[#can]
end

-- Läuft zu Ende, was auch kommt. Solange nennt `skald ai who` die Zeile der Folge
local function whole(self)
    self.lock = true
    self.exit = function(me)
        self.at, me.boss.doing = nil, nil
        squad.free(me)
        me.e:look(nil)
    end
    return self
end

local function patterns(speed)
    local self = whole({ name = "pattern" })
    function self.want(me)
        local b = me.boss
        b.can = open(me)
        if not me.foe.seen then return 0, "does not see it" end
        if not me.f:ready() then return 0, "is not on its feet" end
        if time.now < (me.rest or 0) then return 0, "leaves an opening" end
        if #b.can == 0 then return 0, string.format("no pattern for %.1f m", far_from(me)) end
        if not squad.ask(me, me.foe.who, "melee", 2) then return 0, "waits for a turn" end
        return 0.9, string.format("%d possible at %.1f m", #b.can, far_from(me))
    end
    function self.run(me)
        local p = pick(me.boss)
        self.at = p.at
        me:note("pattern", p.name, now(me.boss).name)
        perform(me, p, speed)
    end
    return self
end

local function answers(speed)
    local self = whole({ name = "react" })
    function self.want(me)
        local a = me.boss.answer
        if not a then return 0, "nothing to answer" end
        if time.now < a.at or not me.f:ready() then return 0, "about to answer " .. a.r.to end
        return 0.95, `{a.r.to}: {a.r.with.name}`
    end
    function self.run(me)
        local r = me.boss.answer.r
        me.boss.answer, self.at = nil, r.at
        perform(me, r.with, speed)
    end
    return self
end

-- Der Übergang in die nächste Phase
local function changes()
    local self = whole({ name = "change phase" })
    function self.want(me)
        local n = due(me)
        if not n or not me.f:ready() then return 0, "phase " .. now(me.boss).name end
        return 1, "phase " .. me.boss.phases[n].name
    end
    function self.run(me)
        local b, e, f = me.boss, me.e, me.f
        local was, foe = now(b).name, me.foe and me.foe.who
        begin(me, due(me))
        local p = now(b)
        self.at = p.at
        e:halt()
        me:note("phase", p.name, string.format("%d %% health", 100 * f.hp / f.max_hp))
        emit("ai:phase", { me = me, who = e, foe = foe, phase = p.name, number = b.at, was = was })
        if p.sends then emit(p.sends, { me = me, who = e, foe = foe }) end
        if p.clip then
            f:action("phase", p.clip, { fade = 0.15, invuln = if p.guarded then { 0, math.huge } else nil })
            wait_for(function() return f.state ~= "phase" end, 15)
            -- Ein Clip, der nie endet, soll ihn nicht für immer festhalten
            if f.state == "phase" then f:reset() end
        end
        f.poise, b.answer = f.max_poise, nil
        me.rest = time.now + 0.3
    end
    return self
end

-- Zu weit fort: nach Hause, und mit `resets` beginnt der Kampf von vorn
local function goes_home(leash, resets, speed)
    local function away(me)
        return math.max(dist(me.home, me.e.pos), if me.foe then dist(me.home, me.foe.pos) else 0)
    end
    local self = { name = "go home", lock = true }
    function self.want(me)
        local d = away(me)
        return if d > leash then 0.97 else 0, string.format("%.0f m from home, %d m allowed", d, leash)
    end
    function self.run(me)
        if dist(me.home, me.e.pos) > 1.5 then
            me:reach(me.home, { speed = speed, near = 1, yaw = me.home_yaw }, 40)
        end
        local f, b = me.f, me.boss
        if resets and (f.hp < f.max_hp or b.at > 1) then
            f.hp, f.shown, f.poise, b.cool = f.max_hp, f.max_hp, f.max_poise, {}
            begin(me, 1)
            emit("ai:reset", { me = me, who = me.e })
        end
        if me.foe then me:turn_to(me.foe.pos, 200) end
        wait(0.5)
    end
    return self
end

-- Für `skald ai who`
local function report(me)
    local b, out, attacks = me.boss, {}, {}
    for _, p in now(b).patterns do
        local d, cool = far_from(me), (b.cool[p] or 0) - time.now
        local why = if p.want <= 0
            then "only as an answer"
            elseif cool > 0 then string.format("cooling down for %.1f s", cool)
            elseif d == math.huge then "nobody to fight"
            elseif d < p.beyond or d > p.near then string.format("not at %.1f m", d)
            else "possible"
        table.insert(out, { name = p.name, at = p.at, why = why })
    end
    for _, a in b.attacks do
        local _, _, secs = tell.times(b, me.e, a, now(b).speed)
        table.insert(attacks, { name = tell.name(a), tell = secs })
    end
    local a = b.answer
    return { phase = now(b).name, doing = b.doing, answer = a and a.r.to, patterns = out, attacks = attacks }
end

-- o: { attacks, pattern, phase, react, tell, rest, ring, speed, walk, stalk, leash, resets, route oder post, yaw, hp }
return function(e, o)
    o = table.clone(o)
    o.hp = o.hp or 60
    local b = check.build(o, o.where or "ai.boss", o.from)
    local speed, longest = o.speed or 4.4, 0
    for _, a in b.attacks do
        longest = math.max(longest, a.reach[2])
    end
    -- `begin` setzt die Reichweite, je nachdem, welche Folgen die Phase hat
    b.press = { reach = longest, speed = speed, walk = o.stalk, walk_below = 6 }
    local press = parts.close_in(b.press)
    local want = press.want
    press.want = function(me)
        if time.now < (me.rest or 0) and far_from(me) < 9 then return 0, "leaves an opening" end
        local s, why = want(me)
        return if s > 0 then 0.8 else 0, why
    end
    local list = { frame.duty(o), parts.investigate(), parts.search() }
    if o.leash then table.insert(list, goes_home(o.leash, o.resets, speed)) end
    local ring = parts.circle({ range = o.ring or { longest + 0.5, longest + 2.5 }, speed = o.stalk })
    table.insert(list, frame.fight({ changes(), answers(speed), patterns(speed), press, ring }, o))
    local me = frame.base(e, o, "boss", { fov = 150, range = 32 }, list)
    b.at, b.marks, b.cool, b.again, b.hits, b.can, b.looked = 1, {}, {}, {}, {}, {}, time.now
    b.report = report
    me.boss = b
    me.each = function()
        -- Erst jetzt steht fest, ob er aus einem Spielstand kommt und dort schon weiter war
        if not b.begun then
            b.begun = true
            begin(me, clamp(me.data.phase or 1, 1, #b.phases))
        end
        react.watch(me)
    end
    return me
end
