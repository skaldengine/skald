-- Zustände auf Zeit: schneller, brennend, stumm. Sie ändern Werte, wirken wiederholt und fangen Schaden ab.
local desc = require("skald/ability/desc")
local B = {}
-- Setzt `skald/ability`: führt eine Liste von Effekten aus
B.run = nil

local function sheet(b) return desc.states[b.name] or desc.buff(b.name) end
B.sheet = sheet

local function loops(u, b, on)
    local d = sheet(b)
    if d.loop ~= "" then
        audio:loop(`buff:{u.e.id}:{b.name}`, d.loop, if on then 1 else 0, 0.2, { on = if on then u.e else nil })
    end
end
local function paint(u)
    if not u.e.alive then return end
    local tint = nil
    for _, b in u.s.buffs do
        local d = sheet(b)
        if #d.tint == 4 then tint = d.tint end
    end
    if tint or u.tinted then
        u.e.tint = tint or { 1, 1, 1, 0 }
        u.tinted = tint ~= nil
    end
end

function B.add(u, name, o)
    o = o or {}
    local d = desc.states[name] or desc.buff(name)
    local have
    for _, b in u.s.buffs do
        if b.name == name then have = b end
    end
    local secs = o.secs or d.secs
    if have then
        have.stacks = math.min(have.stacks + (o.stacks or 1), d.stacks)
        have.left = if secs > 0 then math.max(have.left, secs) else 0
        have.shield, have.by = d.shield, o.by or have.by
        return have
    end
    local b = {
        name = name, left = secs, ends = secs > 0, stacks = math.min(o.stacks or 1, d.stacks), by = o.by or 0,
        next = d.every, shield = d.shield,
    }
    table.insert(u.s.buffs, b)
    loops(u, b, true)
    paint(u)
    if d.sound ~= "" then audio:play(d.sound, { on = u.e }) end
    emit("buff", { u = u, name = name, on = true, by = b.by, secs = secs })
    return b
end
-- Wer darauf hört, darf weitere wegnehmen: Danach kann an jeder Stelle nichts mehr stehen
local function drop(u, i, over)
    local b = table.remove(u.s.buffs, i)
    loops(u, b, false)
    paint(u)
    if over then B.run(sheet(b).last, u, b.by, b.stacks) end
    emit("buff", { u = u, name = b.name, on = false, by = b.by })
end
function B.remove(u, name)
    for i = #u.s.buffs, 1, -1 do
        local b = u.s.buffs[i]
        if b and b.name == name then drop(u, i, false) end
    end
end
function B.cleanse(u, tag)
    for i = #u.s.buffs, 1, -1 do
        local b = u.s.buffs[i]
        if b and table.find(sheet(b).tags, tag) then drop(u, i, false) end
    end
end
function B.clear(u)
    for i = #u.s.buffs, 1, -1 do
        if u.s.buffs[i] then drop(u, i, false) end
    end
end
-- Klänge beenden, wenn die Figur geht
function B.hush(u)
    for _, b in u.s.buffs do
        loops(u, b, false)
    end
end
function B.has(u, what)
    for _, b in u.s.buffs do
        if b.name == what or table.find(sheet(b).tags, what) then return true end
    end
    return false
end
-- Erst alles dazu, dann alles mal
function B.stat(u, name, base)
    local add, mul = 0, 1
    for _, b in u.s.buffs do
        local d = sheet(b)
        add += (d.add[name] or 0) * b.stacks
        if d.mul[name] then mul *= d.mul[name] ^ b.stacks end
    end
    return (base + add) * mul
end
-- Schaden, bevor er ankommt: Widerstand, dann Schilde. Gibt zurück, was übrig bleibt
function B.soften(u, amount, kind)
    for _, b in u.s.buffs do
        local r = sheet(b).resist
        amount *= (r[kind or ""] or r.all or 1)
    end
    for i = #u.s.buffs, 1, -1 do
        local b = u.s.buffs[i]
        if b and b.shield > 0 and amount > 0 then
            local k = math.min(b.shield, amount)
            b.shield -= k
            amount -= k
            emit("shielded", { u = u, name = b.name, amount = k })
            if b.shield <= 0 then drop(u, i, true) end
        end
    end
    return amount
end
function B.step(u, dt)
    for i = #u.s.buffs, 1, -1 do
        local b = u.s.buffs[i]
        if not b then continue end
        local d = sheet(b)
        if #d.effect > 0 then
            b.next -= dt
            if b.next <= 0 then
                b.next += d.every
                B.run(d.effect, u, b.by, b.stacks)
            end
        end
        if d.fx.kind and u.e.alive then
            b.fx = (b.fx or 0) + dt
            if b.fx > 0.06 then
                b.fx = 0
                local f = table.clone(d.fx)
                f.pos = u.e.pos + v3(0, rand(0.3, 1.6), 0)
                fx:burst(f)
            end
        end
        if b.ends then
            b.left -= dt
            -- Der eigene Effekt kann ihn schon weggenommen haben
            if b.left <= 0 and u.s.buffs[i] == b then drop(u, i, true) end
        end
    end
end

return B
