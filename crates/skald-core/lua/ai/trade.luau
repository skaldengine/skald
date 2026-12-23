-- Möglichkeit für Händler: tagsüber am Stand stehen, wer herankommt, wird begrüßt. Den Laden selbst öffnet das Spiel:
-- on("ai:greet", …) und `me.open`.
local spots = require("skald/ai/spots")
local who = require("skald/who")
local M = {}

local function open_now(hours)
    if not hours then return true end
    local from, to, h = hours[1], hours[2], spots.hour
    -- Auch über Mitternacht
    return if from <= to then h >= from and h < to else h >= from or h < to
end
M.open_now = open_now

-- o: { stall = Art oder Name eines Ortes, open = {8, 19}, greet = Meter, lines = { greet = {…}, bye = {…} }, yaw }
function M.tend(o)
    o = o or {}
    local near, lines = o.greet or 3.5, o.lines or {}
    local function word(kind)
        local l = lines[kind]
        return if type(l) == "table" and #l > 0 then l[math.random(1, #l)] elseif type(l) == "string" then l else nil
    end
    local function tell(me, what, guest)
        emit("ai:" .. what, { me = me, who = me.e, by = guest, line = word(what) })
    end
    local function serve(me, s)
        local _, yaw = spots.seat(s, 1)
        local guest
        me.open, me.guest = true, nil
        while open_now(o.open) do
            local p, d = who.near(me.e.pos, true)
            -- Wer schon da ist, darf einen Schritt weiter weg stehen
            local e = if p and d < (if p.e == guest then near + 1.5 else near) then p.e else nil
            if e ~= guest then
                if guest then tell(me, "bye", guest) end
                guest, me.guest = e, e
                me.e:look(e)
                if e then tell(me, "greet", e) end
            end
            me:turn_to(if guest and guest.alive then guest.pos else me.e.pos + dir_of(yaw) * 5, 160)
            wait(0.3)
        end
        me.open, me.guest = false, nil
    end
    return {
        name = "tend",
        want = function()
            if not open_now(o.open) then return 0, "closed" end
            return 0.4, "open"
        end,
        run = function(me)
            local s = spots.find(me, o.stall or "trade", 200)
            -- Ohne Ort in der Szene ist der Stand dort, wo er am Anfang stand
            s = s or { pos = me.home, yaw = o.yaw or me.home_yaw, places = 1, ring = 0, stay = { 6, 16 }, used = {} }
            if not spots.use(me, s, { use = serve }) then wait(2) end
        end,
        exit = function(me)
            me.open, me.guest = false, nil
            spots.leave(me)
        end,
    }
end

return M
