-- Hilfe holen: Mit `reports = true` ruft ein Zeuge nicht, sondern läuft zum nächsten seiner Leute, der kämpfen kann,
-- oder zu einem Ort der Art "alarm". Bis er dort ist, weiß sonst niemand, wer es war.
local mind = require("skald/ai/mind")
local memory = require("skald/ai/memory")
local spots = require("skald/ai/spots")
local R = {}

-- So weit läuft er dafür, und so lange nimmt er es sich vor
local FAR, PATIENCE = 120, 60

local function fights(me)
    if me.fights == nil then
        me.fights = false
        for _, o in me.options do
            me.fights = me.fights or o.name == "fight"
        end
    end
    return me.fights
end
-- Läuft er damit zu einem anderen?
function R.runs(me) return me.o.reports == true and not fights(me) end
-- r: { by, what, tell = function(), known = function() }
function R.send(me, r)
    -- Das Schlimmere geht vor
    local old = me.report
    if old and memory.deeds.get(old.what, true).worth < memory.deeds.get(r.what, true).worth then return end
    r.till, r.tries = time.now + PATIENCE, 0
    me.report, me.next = r, 0
end

local function helper(me)
    local best, far = nil, FAR
    for _, m in mind.list do
        if m == me or m.team ~= me.team or not m.o.law or not fights(m) or not memory.awake(m) then continue end
        local d = dist(m.e.pos, me.e.pos)
        if d < far then
            best, far = m, d
        end
    end
    return best
end

R.parts = {}
function R.parts.report(o)
    o = o or {}
    return {
        name = "report",
        want = function(me)
            local r = me.report
            if r and (not r.by.alive or time.now > r.till or r.known()) then
                me.report, r = nil, nil
            end
            if not r then return 0, "has nothing to report" end
            return 0.88, "runs to tell somebody about the " .. r.what
        end,
        run = function(me)
            local r, e = me.report, me.e
            e:look(nil)
            local h = helper(me)
            local s = not h and spots.find(me, "alarm", FAR)
            emit("ai:report", { me = me, who = e, by = r.by, what = r.what, to = h and h.e })
            local there = true
            if h then
                there = me:reach(h.e, { speed = o.speed or 4.4, near = 1.8 }, 40)
                if not h.e.alive or not memory.awake(h) then return end
                if there then me:turn_to(h.e.pos, 240) end
            elseif s then
                there = me:reach(s.pos, { speed = o.speed or 4.4, near = 0.6 }, 40)
            end
            if me.report ~= r then return end
            r.tries += 1
            -- Kommt er nicht hin, ruft er eben
            if not there and r.tries < 3 then return end
            if there and me.clips and me.clips.talk then e:play(me.clips.talk, { fade = 0.2 }) end
            wait(0.8)
            me.report = nil
            if r.by.alive then r.tell() end
        end,
        exit = function(me)
            if me.clips and me.clips.talk and me.e.alive and not me.gone then me.e:stop(0.3) end
        end,
    }
end

return R
