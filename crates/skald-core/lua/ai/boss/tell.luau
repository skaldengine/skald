local T = {}

local SLOWEST = 0.4
local PEAK, HELD = 0.6, 0.05
local AMBER = { 3.2, 1.0, 0.35, 0.7 }

function T.name(a) return a.name or a.clip end

local function lands(b, e, clip)
    if b.marks[clip] == nil then
        b.marks[clip] = false
        for _, m in e:events(clip) do
            if m.name == "an" then
                b.marks[clip] = m.t
                break
            end
        end
    end
    return b.marks[clip]
end

function T.times(b, e, a, speed)
    local own = (a.speed or 1) * speed
    local at = lands(b, e, a.clip)
    if not at then return own, own, nil, 0 end
    local need = a.tell or b.tell.least
    local wind = clamp(at / math.max(need, 0.01), own * SLOWEST, own)
    return wind, own, math.max(at / wind, need), math.max(need - at / wind, 0)
end

local function announce(me, a, act, secs)
    local t, e = me.boss.tell, me.e
    local chest = e.pos + UP * e.height * 0.7
    if t.sound then audio:play(t.sound, { pos = chest }) end
    if t.effect then fx:play(t.effect, { pos = chest }) end
    if a.warn and secs then
        fx:ring({ pos = e.pos, from = a.warn, to = a.warn, width = 0.3, life = secs, color = t.color or AMBER })
    end
    emit("ai:tell", { me = me, who = e, foe = me.foe and me.foe.who, attack = T.name(a), act = act, secs = secs })
end

function T.strike(me, a, speed)
    local e, f, b = me.e, me.f, me.boss
    local wind, own, secs, held = T.times(b, e, a, speed)
    local act = table.clone(a)
    act.speed = wind
    f:attack(act)
    announce(me, a, act, secs)
    me:note("act", T.name(a), if secs then string.format("%.2f s to read it", secs) else "its clip has no marker an")
    if secs and wind < own then
        local at = b.marks[a.clip]
        if held > 0.01 then
            wait_for(function() return f.act ~= act or e.clip_time >= at * PEAK end, 8)
            if f.act == act then
                e.clip_speed = HELD
                local till = time.now + held / (1 - HELD / wind)
                wait_for(function() return f.act ~= act or time.now >= till end, 8)
            end
            if f.act == act then e.clip_speed = wind end
        end
        wait_for(function() return f.act ~= act or e.clip_time >= at end, 8)
        if f.act == act then e.clip_speed = own end
    end
    wait_for(function() return f:ready() or f:dead() or f.state == "taumeln" end, 8)
    return f:ready()
end

return T
