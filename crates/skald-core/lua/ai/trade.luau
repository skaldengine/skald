-- Möglichkeit für Händler: tagsüber am Stand stehen, wer herankommt, wird begrüßt. Den Laden selbst öffnet das Spiel:
-- on("ai:greet", …) und `me.open`.
local spots = require("skald/ai/spots")
local memory = require("skald/ai/memory")
local who = require("skald/who")
local M = {}

-- o: { stall = Art oder Name eines Ortes, open = {8, 19}, greet = Meter, lines = { greet = {…}, bye = {…} }, yaw,
-- refuses = -0.5 }. Wen er weniger mag als `refuses`, dem verkauft er nichts
function M.tend(o)
    o = o or {}
    local near = o.greet or 3.5
    local function tell(me, what, guest)
        local like = if guest.alive then memory.opinion(me, guest) else 0
        local line = if guest.alive then memory.line(me, guest, o.lines, what) else nil
        emit("ai:" .. what, { me = me, who = me.e, by = guest, line = line, opinion = like })
    end
    local function shop(me, on)
        if (me.open or false) == on then return end
        me.open = on
        emit("ai:shop", { me = me, who = me.e, open = on })
    end
    local function serve(me, s)
        local _, yaw = spots.seat(s, 1)
        local guest
        me.guest = nil
        shop(me, true)
        while spots.between(o.open) do
            local p, d = who.near(me.e.pos, true)
            -- Wer schon da ist, darf einen Schritt weiter weg stehen
            local e = if p and d < (if p.e == guest then near + 1.5 else near) then p.e else nil
            if e ~= guest then
                if guest and me.guest then tell(me, "bye", guest) end
                guest, me.guest = e, e
                me.e:look(e)
                if e and o.refuses and memory.opinion(me, e) <= o.refuses then
                    me.guest = nil
                    tell(me, "refuse", e)
                elseif e then
                    tell(me, "greet", e)
                end
            end
            me:turn_to(if guest and guest.alive then guest.pos else me.e.pos + dir_of(yaw) * 5, 160)
            wait(0.3)
        end
        me.guest = nil
        shop(me, false)
    end
    return {
        name = "tend",
        want = function()
            if not spots.between(o.open) then return 0, "closed" end
            return 0.4, "open"
        end,
        run = function(me)
            local stall, back = o.stall or "trade", me.resume and me.resume.s
            local mine = back and (back.kind == stall or back.name == stall)
            local s = if mine then back else spots.find(me, stall, 200)
            -- Ohne Ort in der Szene ist der Stand dort, wo er am Anfang stand
            s = s or { pos = me.home, yaw = o.yaw or me.home_yaw, places = 1, ring = 0, stay = { 6, 16 }, used = {} }
            if not spots.use(me, s, { use = serve }) then wait(2) end
        end,
        exit = function(me)
            me.guest = nil
            shop(me, false)
            spots.leave(me)
        end,
    }
end

return M
