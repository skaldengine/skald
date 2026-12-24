-- Möglichkeiten, die ohne andere keinen Sinn haben: in die Flanke gehen, weichen und sammeln, Hilfe holen, begleiten
local spots = require("skald/ai/spots")
local tactics = require("skald/ai/tactics")
local M = {}

-- Winkel, von vorn gesehen, unter dem er jetzt zum Gegner steht
function M.angle(me) return wrap(yaw_to(me.foe.pos, me.e.pos) - (me.front or 0)) end
local angle = M.angle

-- Außen herum, statt von vorn. Nur wer die Aufgabe "flank" hat, siehe skald/ai/tactics
function M.flank(o)
    o = o or {}
    local from, to = (o.range or { 3, 7 })[1], (o.range or { 3, 7 })[2]
    return {
        name = "flank",
        want = function(me)
            if me.role ~= "flank" or not me.foe then return 0 end
            if math.abs(angle(me)) > 65 then return 0, "is in the flank" end
            if o.reach and dist(me.foe.pos, me.e.pos) < o.reach * 0.7 then return 0, "too close to walk around" end
            return 0.84, if me.side < 0 then "goes around the left" else "goes around the right"
        end,
        run = function(me)
            local tries = 0
            while me.foe and me.role == "flank" do
                local foe, now = me.foe.pos, angle(me)
                if math.abs(now) > 80 then return end
                me.e:look(me.foe.who)
                local step = clamp(me.side * 110 - now, -45, 45)
                local far = clamp(dist(foe, me.e.pos), from, to)
                local p = nav:spot(foe + dir_of(me.front + now + step) * far)
                if not p or not me:reach(p, { speed = o.speed or 4.2, near = 0.7 }, 3) then
                    tries += 1
                    if tries > 2 then
                        -- Da ist kein Weg herum: Dann eben von hier
                        me.role, me.task = "press", "finds no way around"
                        return
                    end
                end
                wait(0)
            end
        end,
        exit = function(me)
            me.e:halt()
            me.e:look(nil)
        end,
    }
end

-- Der Trupp ist geschlagen: zum Sammelpunkt, dort umdrehen und warten
function M.fall_back(o)
    o = o or {}
    return {
        name = "fall back",
        want = function(me)
            local s = me.squad
            if not s or not s.broken or time.now > s.broken then return 0 end
            if me.role == "cover" then return 0, "shoots while the others fall back" end
            return 0.96, "the squad falls back"
        end,
        run = function(me)
            local s = me.squad
            local lead = s:lead()
            local to = s.o.rally or (lead and lead.home) or me.home
            me:reach(to, { speed = o.speed or 4.6, near = rand(1, 2.5) }, 15)
            -- Ab hier muss ihn niemand mehr decken, und er selbst auch niemanden
            me.back = s.broken
            while me.foe and s.broken do
                me:turn_to(me.foe.pos, 220)
                wait(0.4)
            end
        end,
    }
end

-- Allein gegen jemanden: erst zur Glocke. Ein Ort der Art `at` ruft jeden der Mannschaft in `loud` Metern
function M.fetch_help(o)
    o = o or {}
    local kind = o.at or "alarm"
    return {
        name = "fetch help",
        cooldown = o.again or 60,
        want = function(me)
            if (me.level ~= "combat" and me.level ~= "searching") or not me.foe then return 0 end
            if dist(me.foe.pos, me.e.pos) < 3 then return 0, "cannot get away" end
            if me.squad then
                for _, m in me.squad:others(me) do
                    if dist(m.e.pos, me.e.pos) < (o.alone or 20) then return 0, "is not alone" end
                end
            end
            if not spots.find(me, kind, o.far or 60) then return 0, "there is no " .. kind end
            return 0.92, "runs for help"
        end,
        run = function(me)
            local s = spots.find(me, kind, o.far or 60)
            if not s then return end
            tactics.say(me, "alarm")
            local pos, yaw = spots.seat(s, 1)
            if not me:reach(pos, { speed = o.speed or 5, yaw = yaw, near = 0.4 }, 25) then return end
            if s.clip and s.clip ~= "" then me.e:play(s.clip, { fade = 0.2 }) end
            local n = tactics.alarm(me, o.loud or 70)
            emit("ai:alarm", { me = me, who = me.e, pos = s.pos, heard = n })
            wait(o.secs or 1.5)
            me.e:stop(0.3)
        end,
    }
end

-- Bei jemandem bleiben. who: Ding, Name oder "leader". Ohne right und back hat im Trupp jeder seinen Platz
function M.follow(o)
    o = o or {}
    local function whom(me)
        if type(o.who) == "userdata" then return o.who end
        if o.who and o.who ~= "leader" then return world:find(o.who) end
        local lead = me.squad and me.squad:lead()
        return lead and lead ~= me and lead.e or nil
    end
    local function place(me)
        local k = me.squad and table.find(me.squad.list, me) or 2
        local row = math.floor(k / 2)
        return o.right or (if k % 2 == 0 then -1.1 else 1.1) * row, o.back or 1.6 * math.max(row, 1)
    end
    return {
        name = "follow",
        want = function(me)
            local e = whom(me)
            if not e or not e.alive then return 0 end
            return 0.34, "stays with " .. (if e.name ~= "" then e.name else e.model)
        end,
        run = function(me)
            local e = whom(me)
            while e and e.alive do
                local far = dist(e.pos, me.e.pos)
                local fast = if far > (o.far or 8) then o.run or 4.4 else o.speed or 2.2
                local right, back = place(me)
                me.e:go_to({ e, right = right, back = back }, { speed = fast, near = 0.5 })
                wait(1)
            end
        end,
        exit = function(me) me.e:halt() end,
    }
end

return M
