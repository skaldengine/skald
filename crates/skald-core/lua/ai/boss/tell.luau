-- Ansagen: Vom ersten Zucken bis zum Schaden muss Zeit genug sein, einen Schlag zu erkennen. Ist seine Animation
-- schneller, holt der Boss langsamer aus und schlägt dann im eigenen Tempo zu.
local T = {}

-- Noch langsamer sähe es aus wie unter Wasser
local SLOWEST = 0.4
local AMBER = { 3.2, 1.0, 0.35, 0.7 }

function T.name(a) return a.name or a.clip end

-- Wann in der Animation beginnt der Schaden? false: Sie hat keine Marke `an`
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

-- Tempo beim Ausholen, Tempo danach, und so viele Sekunden hat der Gegner
function T.times(b, e, a, speed)
    local own = (a.speed or 1) * speed
    local at = lands(b, e, a.clip)
    if not at then return own, own, nil end
    local wind = clamp(at / math.max(a.tell or b.tell.least, 0.01), own * SLOWEST, own)
    return wind, own, at / wind
end

local function announce(me, a, act, secs)
    local t, e = me.boss.tell, me.e
    local chest = e.pos + UP * e.height * 0.7
    if t.sound then audio:play(t.sound, { pos = chest }) end
    if t.effect then fx:play(t.effect, { pos = chest }) end
    -- Bis hierher wird es gefährlich. Der Kreis füllt sich, bis es so weit ist
    if a.warn and secs then
        fx:ring({ pos = e.pos, from = a.warn, to = a.warn, width = 0.3, life = secs, color = t.color or AMBER })
    end
    emit("ai:tell", { me = me, who = e, foe = me.foe and me.foe.who, attack = T.name(a), act = act, secs = secs })
end

-- Zuschlagen und warten, bis er wieder darf. Läuft in einem Ablauf. false: Jemand kam dazwischen
function T.strike(me, a, speed)
    local e, f, b = me.e, me.f, me.boss
    local wind, own, secs = T.times(b, e, a, speed)
    local act = table.clone(a)
    act.speed = wind
    f:attack(act)
    announce(me, a, act, secs)
    me:note("act", T.name(a), if secs then string.format("%.2f s to read it", secs) else "its clip has no marker an")
    if secs and wind < own then
        local at = b.marks[a.clip]
        wait_for(function() return f.act ~= act or e.clip_time >= at end, 8)
        if f.act == act then e.clip_speed = own end
    end
    wait_for(function() return f:ready() or f:dead() or f.state == "taumeln" end, 8)
    return f:ready()
end

return T
