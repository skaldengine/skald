-- Schützen über die Leitung bewegen. Der Server rechnet jeden mit dessen Eingabe, jeder Mitspieler seinen eigenen mit
-- derselben Funktion gleich mit. Muss etwas berichtigt werden, wird nur das Gehen wiederholt: Waffen und Fähigkeiten
-- stehen dann so in den Notizen, wie sie beim ersten Mal waren.
local net = require("skald/net")
local shooter = require("skald/shooter")
local arms = require("skald/arms")
local keys = require("skald/shooter/keys")
local walk = require("skald/shooter/walk")
local play = require("skald/shooter/play")
local gear = require("skald/match/gear")
local D = { views = {} }
-- Nummer der Eingabe → { c, plan, out }
local notes, last, chain = {}, 0, false

local function pitch_of(dir) return math.deg(math.asin(clamp(dir.y, -1, 1))) end

-- Was andere von Waffe und Haltung sehen
function D.look(s, c, yaw, pitch)
    local a = s.arms
    local at = a.at
    return {
        yaw = yaw % 360, pitch = pitch, runs = s.s.runs or false, aims = (c.aim or false) and a.aim > 0,
        loads = a.reload > 0, slot = if a.list[at] then at else 0, mag = a.mags[at] or 0, stock = a.stock[at] or 0,
        shots = a.shots % 65536,
    }
end
local function put(f, out)
    for k, v in out do
        f[k] = v
    end
end

-- Waffen auseinandergelaufen? Der Unterschied zur Notiz von damals gilt auch für jetzt
local function adopt(s, f, n)
    local was = notes[n]
    if not was then return end
    local o, a = was.out, s.arms
    if f.slot ~= o.slot and a.list[f.slot] then
        a.at, a.reload, a.left = f.slot, 0, 0
        a.equip = arms.now(a).equip
        a.mags[a.at], a.stock[a.at] = f.mag, f.stock
        a.shots += f.shots - o.shots
        for k, x in notes do
            if k >= n then x.out.slot, x.out.mag, x.out.stock, x.out.shots = f.slot, f.mag, f.stock, f.shots end
        end
        return
    end
    local mag, stock, shots = f.mag - o.mag, f.stock - o.stock, f.shots - o.shots
    if mag == 0 and stock == 0 and shots == 0 then return end
    local i = o.slot
    if a.mags[i] then
        a.mags[i], a.stock[i] = math.max(0, a.mags[i] + mag), math.max(-1, a.stock[i] + stock)
    end
    a.shots += shots
    for k, x in notes do
        local y = x.out
        if k >= n and y.slot == i then
            y.mag, y.stock = math.max(0, y.mag + mag), math.max(-1, y.stock + stock)
        end
        if k >= n then y.shots = (y.shots + shots) % 65536 end
    end
end
-- Neu ausgerüstet: Was noch unterwegs ist, zählt ab hier
function D.fresh(s)
    local a = s.arms
    for _, x in notes do
        x.out.slot, x.out.mag, x.out.stock = a.at, a.mags[a.at] or 0, a.stock[a.at] or 0
    end
end

local function again(e, s, input, dt)
    local f, n = e.net, input.n
    if not chain then
        chain = true
        if gear.wear(s, f.arms) then D.fresh(s) end
        adopt(s, f, n - 1)
    end
    local x = notes[n]
    if not x or f.down or s.ride then
        e.vel = v3()
        return
    end
    walk.step(s, x.c, dt, x.plan)
    put(f, x.out)
end
local function first(e, s, input, dt, p)
    local f, a = e.net, s.arms
    if f.down or s:dead() then
        e.vel = v3()
        if s:dead() then s:step(shooter.NOTHING, dt) end
        return
    end
    local yaw, pitch = input.yaw, pitch_of(input.dir)
    local c = keys.read(input, s, yaw - a.rx, pitch - a.ry)
    c.face = yaw
    s.command_x = input.x
    local function step()
        local v = D.views[p.id]
        if v and v.third then
            local y, up = play.through(s, yaw, pitch, if v.left then -1 else 1)
            c.yaw, c.pitch = y - a.rx, up - a.ry
        end
        s:step(c, dt)
    end
    -- Wer über eine Leitung schießt, meint, was er sah. Was dabei geschieht, gilt danach in der Gegenwart
    if net.server and p ~= net.me and (c.fire or c.ability or a.left > 0 or s.s.strike > 0) then
        local todo = {}
        shooter.later = todo
        -- Auch nach einem Fehler: Sonst sammelte sich jeder weitere Treffer hier und geschähe nie
        local ok, why = pcall(net.rewind, p, step)
        shooter.later = nil
        if not ok then error(why, 0) end
        for _, g in todo do
            g()
        end
    else
        step()
    end
    if not e.alive then return end
    local out = D.look(s, c, yaw, pitch)
    put(f, out)
    if not net.server then
        notes[input.n] = { c = c, plan = s.plan, out = out }
        notes[input.n - 240] = nil
        last = input.n
    end
end
net.move(function(e, input, dt, p)
    local s = shooter.of(e)
    if not s or s.led ~= true then return end
    local f, st = e.net, s.s
    st.duck, st.push, st.leapt = f.duck, f.push, f.leapt
    if net.again then
        again(e, s, input, dt)
    else
        chain = false
        first(e, s, input, dt, p)
    end
    if not e.alive then return end
    f.duck, f.push, f.leapt = st.duck, st.push, st.leapt or false
end)
function D.clear()
    notes, last, chain, D.views = {}, 0, false, {}
end

return D
