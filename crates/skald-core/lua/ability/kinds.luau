-- Arten von Effekten. Jede bekommt x = { by, on, pos, dir, power, desc, u }: wer, wen, wo, wohin, wie stark.
-- Eigene kommen mit `ability.kinds.<name> = f` dazu, ihre Schlüssel mit `ability.keys("name", { … })`.
local desc = require("skald/ability/desc")
local buffs = require("skald/ability/buffs")
local shell = require("skald/arms/shell")
local K = {}

local SHOT = require("skald/arms/desc").fill({}, {
    speed = 40, gravity = 9.8, drag = 0, model = "", scale = 1, radius = 0.05, fuse = 0, bounce = 0, spin = 0,
}, "", print)
local function with(t)
    local o = table.clone(SHOT)
    for k, v in t do
        o[k] = v
    end
    return o
end
for name, keys in
    {
        damage = { amount = 10, type = "", armour = 0.5 },
        heal = { amount = 10 },
        buff = { buff = "", secs = 0, stacks = 1 },
        cleanse = { tag = "bad" },
        push = { speed = 6, up = 0.3 },
        blast = { radius = 4, damage = 90, edge = 0.2, push = 6, own = 0.5, power = -1, sound = "blast" },
        dash = { speed = 14, secs = 0.2, up = 0 },
        blink = {},
        shot = with({ effect = {} }),
        zone = { radius = 3, secs = 5, every = 0.5, height = 2.5, effect = {}, fx = {}, light = {}, loop = "" },
        spawn = { model = "", prefab = "", secs = 0, ahead = 0, collider = "", size = {} },
        restore = { pool = "", amount = 10 },
        call = { name = "", args = {} },
        fx = { fx = {}, height = 1, light = {} },
        sound = { sound = "", vol = 1 },
    }
do
    desc.kind(name, keys)
end

-- Zonen und Dinge auf Zeit
K.zones, K.things = {}, {}
-- Setzt `skald/ability`
K.hurt, K.mend, K.of, K.run, K.near = nil, nil, nil, nil, nil

function K.damage(x)
    if not x.on then return end
    local n = x.desc.amount * x.power
    if x.u then n = buffs.stat(x.u, "damage", n) end
    K.hurt(x.on, n, x)
end
function K.heal(x)
    if x.on then K.mend(x.on, x.desc.amount * x.power, x) end
end
function K.buff(x)
    local u = x.on and K.of(x.on)
    if not u then return end
    local name = x.desc.buff
    if type(name) == "table" then
        -- Steht im Effekt selbst: unter einem Namen, der zu dieser Tabelle gehört
        x.desc.own = x.desc.own or `{x.name or "own"}:{tostring(x.desc)}`
        name.name = x.desc.own
        desc.states[x.desc.own] = name
        name = x.desc.own
    end
    buffs.add(u, name, {
        secs = if x.desc.secs > 0 then x.desc.secs else nil,
        stacks = x.desc.stacks,
        by = x.by and x.by.id,
    })
end
function K.cleanse(x)
    local u = x.on and K.of(x.on)
    if u then buffs.cleanse(u, x.desc.tag) end
end
function K.push(x)
    if not x.on then return end
    local d = flat(x.on.pos - x.pos)
    d = if vector.magnitude(d) > 0.05 then vector.normalize(d) else (x.dir or UP)
    K.shove(x.on, d * (x.desc.speed * x.power) + v3(0, math.abs(x.desc.speed) * x.desc.up, 0))
end
-- Jemanden stoßen. `skald/shooter` ersetzt es durch sein eigenes Gehen
function K.shove(e, v)
    -- Was keine Beine hat, ist ein loser Körper oder steht fest
    if e.height <= 0 then
        e:push(v)
        return
    end
    e.vel = flat(v)
    if v.y > 0.5 then e.jump = v.y end
end
-- Explosion, mit Bild und Klang. Wände schützen. `skald/shooter` nimmt die seiner Waffen
function K.blast(x)
    -- Unter null ist `power` nur der Druck auf lose Dinge, in Vielfachen des Schadens
    local d, power = x.desc, if x.desc.power < 0 then x.power / x.desc.power else x.power
    require("skald/shooter/impact").blast(x.pos, d)
    require("skald/arms/blast").at(x.pos, d, K.near(x.pos, d.radius), function(e, k, dir)
        K.hurt(e, d.damage * k * power * (if e == x.by then d.own else 1), x)
        if e.alive then K.shove(e, (dir + v3(0, 0.35, 0)) * (d.push * k)) end
    end)
end
function K.dash(x)
    if not x.u then return end
    local d = flat(x.dir or x.by.forward)
    d = if vector.magnitude(d) > 0.05 then vector.normalize(d) else x.by.forward
    x.u.s.dash = { vel = d * x.desc.speed, left = x.desc.secs, up = x.desc.up }
end
function K.blink(x)
    if x.by and x.pos then x.by:teleport(x.pos) end
end
function K.shot(x)
    shell.throw({
        from = x.from or x.pos,
        dir = x.dir,
        desc = x.desc,
        by = x.by,
        over = function(s, h)
            K.run(x.desc.effect, x.u, {
                pos = s.pos, dir = x.dir, on = h and h.zone and h.entity, power = x.power, name = x.name, hit = true,
            })
            K.after(x, s, h)
        end,
    })
end
-- Eine Fähigkeit will wissen, wann ihr Geschoss ankam
function K.after() end
function K.zone(x)
    local d = x.desc
    local z = { pos = x.pos, left = d.secs, next = 0, by = x.by, u = x.u, desc = d, power = x.power, name = x.name }
    z.key = `zone:{x.by and x.by.id or 0}:{math.floor(time.now * 1000)}`
    if d.loop ~= "" then audio:loop(z.key, d.loop, 1, 0.3, { pos = x.pos }) end
    if d.light.power then
        z.lamp = world:spawn({ pos = x.pos + v3(0, 0.6, 0) })
        z.lamp:light(d.light)
    end
    table.insert(K.zones, z)
end
function K.spawn(x)
    local d = x.desc
    local yaw = if x.dir then yaw_to(v3(), x.dir) elseif x.by and x.by.alive then x.by.yaw else 0
    local at = { pos = x.pos + dir_of(yaw) * d.ahead, yaw = yaw }
    if d.prefab ~= "" then
        at.prefab = d.prefab
    else
        at.model = d.model
        if d.collider ~= "" then at.collider = { shape = d.collider, size = d.size } end
    end
    table.insert(K.things, { e = world:spawn(at), left = if d.secs > 0 then d.secs else math.huge })
end
function K.restore(x)
    local u = x.on and K.of(x.on)
    local p = u and u.s.pools[x.desc.pool]
    if p then p.at = math.min(p.at + x.desc.amount * x.power, p.max) end
end
K.calls = {}
function K.call(x)
    local f = K.calls[x.desc.name]
    if not f then error(`no function ability.calls.{x.desc.name} for an effect with kind = "call"`, 0) end
    f(x)
end
function K.fx(x)
    local f = table.clone(x.desc.fx)
    f.pos = x.pos + v3(0, x.desc.height, 0)
    if f.dir == nil and x.dir then f.dir = x.dir end
    fx:burst(f)
    if x.desc.light.power then K.flash(f.pos, x.desc.light) end
end
function K.sound(x) audio:play(x.desc.sound, { pos = x.pos, vol = x.desc.vol }) end

-- Kurzes Licht, das von selbst vergeht
function K.flash(pos, l)
    local e = world:spawn({ pos = pos })
    e:light(l)
    local p, s = l.power, 0.18
    go(function()
        tween(s, function(k) e.power = p * (1 - k) end)
        e:remove()
    end)
end

local function zones(dt)
    for i = #K.zones, 1, -1 do
        local z = K.zones[i]
        z.left -= dt
        z.next -= dt
        if z.next <= 0 then
            z.next += z.desc.every
            K.run(z.desc.effect, z.u, {
                pos = z.pos, power = z.power, name = z.name,
                all = K.near(z.pos, z.desc.radius, z.desc.height),
            })
        end
        if z.desc.fx.kind then
            local f = table.clone(z.desc.fx)
            local a, r = rand(0, 6.28), math.sqrt(rand(0, 1)) * z.desc.radius
            f.pos = z.pos + v3(math.cos(a) * r, 0.1, math.sin(a) * r)
            fx:burst(f)
        end
        if z.lamp then z.lamp.power = z.desc.light.power * math.min(z.left, 1) * rand(0.85, 1.1) end
        if z.left <= 0 then
            if z.desc.loop ~= "" then audio:loop(z.key, z.desc.loop, 0, 0.6) end
            if z.lamp then z.lamp:remove() end
            table.remove(K.zones, i)
        end
    end
end
function K.step(dt)
    zones(dt)
    for i = #K.things, 1, -1 do
        local t = K.things[i]
        t.left -= dt
        if t.left <= 0 or not t.e.alive then
            if t.e.alive then t.e:remove() end
            table.remove(K.things, i)
        end
    end
end
function K.clear()
    for _, z in K.zones do
        z.left = 0
    end
    for _, t in K.things do
        t.left = 0
    end
    K.step(0)
end

return K
