-- Miteinander in einem Dorf: unterwegs stehen bleiben und reden, vor dem Wetter unter ein Dach, von einem Kampf weg.
-- Gebaut für Hunderte: Wer wen trifft, sucht einmal in der Sekunde einer für alle, das Wetter liest einer für alle.
local mind = require("skald/ai/mind")
local spots = require("skald/ai/spots")
local M = { parts = {}, wet = 0 }

-- So nah müssen sie aneinander vorbeikommen
local MEET, WIDE = 3, 65536
-- Weiter weg von jeder Kamera sieht niemand, dass sie nicht reden
local SEEN = 60
-- Ab so viel Regen gehen sie hinein, und erst darunter wieder hinaus
local WET, DRY = 0.25, 0.1

-- Reden ----------------------------------------------------------------------
local talkers, next_meeting = {}, 0

-- Hat er gerade Zeit? Nur wer unterwegs ist und nichts Wichtiges vorhat
local function free(me)
    if me.level ~= "calm" or me.gone or me.chat or time.now < (me.talked or 0) or not me.e.alive then return false end
    local p = me.path[1]
    return p ~= nil and p.score < 0.42 and not me.at_spot and me.e.going == "going"
end
local function meet()
    if #talkers < 2 or time.now < next_meeting then return end
    next_meeting = time.now + 1
    -- Ein Gitter: Wer noch allein ist, steht in seinem Feld, und jeder sieht nur in seinem und den acht darum nach
    local cells = {}
    for _, me in talkers do
        if not free(me) then continue end
        local p = me.e.pos
        local key = math.floor(p.x / MEET) * WIDE + math.floor(p.z / MEET)
        local you, at
        for k = 0, 8 do
            at = key + (k % 3 - 1) * WIDE + k // 3 - 1
            local o = cells[at]
            if o and o.team == me.team and vector.magnitude(o.e.pos - p) < MEET then
                you = o
                break
            end
        end
        if not you then
            cells[key] = me
            continue
        end
        cells[at] = nil
        -- Wer nicht mag, geht eine Weile weiter, ohne dass noch einmal gewürfelt wird
        if rand() > math.min(me.social, you.social) or me.e.watched > SEEN then
            me.talked, you.talked = time.now + 8, time.now + 8
            continue
        end
        local c = { first = me, till = time.now + rand(8, 18) }
        me.chat, you.chat, me.other, you.other = c, c, you, me
        me.next, you.next = 0, 0
    end
end
table.insert(mind.left, function(me)
    local k = table.find(talkers, me)
    if k then table.remove(talkers, k) end
end)

local function speak(me, you, c)
    -- Neuigkeiten gehen so durch das ganze Dorf
    local news = me.data.news
    if news and you.data.news ~= news then
        you.data.news, c.topic = news, news
    end
    local lines = me.lines and me.lines.talk
    local line = if type(lines) == "table" and #lines > 0 then lines[math.random(1, #lines)] else nil
    if me.clips and me.clips.talk then me.e:play(me.clips.talk, { fade = 0.3, hold = true }) end
    emit("ai:talk", { me = me, who = me.e, to = you.e, line = line, topic = c.topic })
end
-- Wer sich trifft, bleibt stehen und redet abwechselnd. o: { chance = 0.3 }
function M.parts.chat(o)
    o = o or {}
    return {
        name = "chat",
        want = function(me)
            if not me.social then
                me.social = o.chance or 0.3
                table.insert(talkers, me)
            end
            local c = me.chat
            -- Der andere ist fort, oder es kam ihm etwas dazwischen
            if c and (not me.other.e.alive or time.now > c.till) then me.chat = nil end
            if not me.chat then return 0, "meets nobody" end
            return 0.42, "talks to " .. me.other.e.name
        end,
        run = function(me)
            local c, you, e = me.chat, me.other, me.e
            local function on() return you.chat == c and you.e.alive and time.now < c.till end
            if c.first == me then
                e:halt()
            else
                me:reach(you.e.pos, { speed = 1.2, near = 1.1 }, 5)
            end
            if not on() then return end
            me:turn_to(you.e.pos, 160)
            e:look(you.e)
            -- Der Erste fängt an, und wer dran ist, gibt weiter
            c.turn = c.turn or c.first
            while on() do
                if c.turn == me then
                    speak(me, you, c)
                    wait(rand(2.4, 4.5))
                    if me.clips and me.clips.talk then e:stop(0.3) end
                    c.turn = you
                else
                    wait(0.3)
                end
            end
        end,
        exit = function(me)
            me.chat, me.other, me.talked = nil, nil, time.now + rand(40, 90)
            if me.gone then return end
            me.e:look(nil)
            if me.clips and me.clips.talk then me.e:stop(0.3) end
        end,
    }
end

-- Wetter ---------------------------------------------------------------------
local next_look, weather = 0, true
local function look_up()
    if not weather or time.now < next_look then return end
    next_look = time.now + 1
    local w
    -- Ohne [weather] in der Szene gibt es keins, dann fragt auch niemand mehr
    weather, w = pcall(function()
        local now = world.weather
        return math.max(now.rain, now.snow * 0.7, now.hail * 2, now.sand)
    end)
    if weather then M.wet = if w > WET then 1 elseif w < DRY then 0 else M.wet end
end
-- o: { shelter = "shelter", speed = 2.8 }. Lieber dorthin, wo sie ohnehin hinwollen, wenn da ein Dach ist
function M.parts.take_shelter(o)
    o = o or {}
    -- Am Marktstand und an der Glocke stellt sich niemand unter
    local function good(s) return s.kind ~= "trade" and s.kind ~= "alarm" and spots.roofed(s) end
    local function find(me)
        local kind, own
        if me.plan then
            kind, own = spots.now(me.plan, me.late)
        end
        return own and spots.find(me, own, 500, spots.roofed)
            or kind and spots.find(me, kind, 120, spots.roofed)
            or spots.find(me, o.shelter or "shelter", 120, spots.roofed)
            or spots.find(me, nil, 120, good)
    end
    return {
        name = "take shelter",
        want = function(me)
            look_up()
            if M.wet == 0 then return 0, "the weather is fine" end
            if me.at_spot and not me.sheltered and spots.roofed(me.at_spot) then return 0, "has a roof already" end
            if time.now < (me.roofless or 0) then return 0, "there is no free roof" end
            return 0.5, "goes in from the weather"
        end,
        enter = function(me) me.sheltered = true end,
        run = function(me)
            local s = find(me)
            local kind = me.plan and spots.now(me.plan, me.late)
            -- Wird etwas anderes dran, geht er nur hinaus, wenn auch dafür irgendwo ein Dach ist
            local function keep()
                if M.wet == 0 or not me.plan then return M.wet > 0 end
                local now, own = spots.now(me.plan, me.late)
                if now == kind then return true end
                kind = now
                local new = own and spots.find(me, own, 500, spots.roofed) or spots.find(me, now, 120, spots.roofed)
                return not new or new == s
            end
            if not s or not spots.use(me, s, { speed = o.speed or 2.8, keep = keep }) then
                me.roofless = time.now + rand(15, 30)
            end
        end,
        exit = function(me)
            me.sheltered = nil
            spots.leave(me)
        end,
    }
end

-- Kämpfe ---------------------------------------------------------------------
local troubles = {}
local function trouble(p)
    for k = #troubles, 1, -1 do
        local t = troubles[k]
        if dist(t.pos, p) < 6 then
            t.pos, t.t = p, time.now
            return
        end
        if time.now - t.t > 8 then table.remove(troubles, k) end
    end
    if #troubles < 16 then table.insert(troubles, { pos = p, t = time.now }) end
end
on("damage", function(ev)
    if ev.f.e.alive then trouble(ev.f.e.pos) end
end)
on("hurt", function(ev)
    if ev.by and ev.who.alive then trouble(ev.who.pos) end
end)
local function nearest(p, far)
    local best
    for _, t in troubles do
        local d = dist(t.pos, p)
        if time.now - t.t < 8 and d < far then
            best, far = t, d
        end
    end
    return best
end
-- Abstand halten und zusehen. o: { far = 14, speed = 3.2 }
function M.parts.keep_away(o)
    o = o or {}
    local far = o.far or 14
    return {
        name = "keep away",
        want = function(me)
            if #troubles == 0 or not nearest(me.e.pos, far) then return 0, "all is quiet" end
            return 0.7, "keeps away from a fight"
        end,
        run = function(me)
            local e = me.e
            e:halt()
            while true do
                local t = nearest(e.pos, far)
                if not t then return end
                if dist(t.pos, e.pos) < far * 0.7 then
                    -- Geradeaus weg, dort, wo am meisten Platz ist. Einen Weg suchen müsste jeder für sich
                    local yaw, best, room = yaw_to(t.pos, e.pos), nil, 2
                    for _, a in { rand(-20, 20), 60, -60 } do
                        local p = nav:walk(e.pos, e.pos + dir_of(yaw + a) * far * 0.7)
                        if dist(p, e.pos) > room then
                            best, room = p, dist(p, e.pos) + 1
                        end
                    end
                    e:look(nil)
                    if best then me:reach(best, { speed = o.speed or 3.2, near = 0.5 }, 5) end
                end
                e:look(t.pos + UP)
                me:turn_to(t.pos, 200)
                wait(rand(1, 2))
            end
        end,
        exit = function(me) me.e:look(nil) end,
    }
end

-- Einmal je Bild, kostet nichts, solange niemand redet
function M.update() meet() end

return M
