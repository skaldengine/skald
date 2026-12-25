local St = {}
local from = nil
local function over(t) return t ~= nil and t.stopped end
local list = {}

function St.add(name, f) list[name] = f end
function St.knows(name) return list[name] ~= nil end
local function thing(name)
    local d = _story("cast", name)
    local e = world:find(d and d.entity or name)
    if not e then error("the scene has no entity '" .. tostring(name) .. "'", 0) end
    return e
end
St.thing = thing
local function number(v, or_else)
    if v == nil then return or_else end
    return tonumber(v) or error("'" .. v .. "' is not a number", 0)
end
local function spot(v)
    local x, y, z = string.match(v or "", "^([^,]+),([^,]+),([^,]+)$")
    if x then return v3(tonumber(x), tonumber(y), tonumber(z)) end
    return thing(v).pos
end

function St.run(op, talk, t)
    local f = list[op.name]
    if not f then
        local have = {}
        for n in list do
            table.insert(have, n)
        end
        table.sort(have)
        local where = `dialogue/{talk.name}.talk, line {op.at}`
        error(`{where}: unknown command '@{op.name}'. Available: {table.concat(have, ", ")}`, 0)
    end
    from = t
    local ok, e = xpcall(f, function(m) return m end, op.args)
    if not ok then error(`dialogue/{talk.name}.talk, line {op.at}: {e}`, 0) end
end

St.add("wait", function(a)
    local talk, t, till = from, 0, number(a[1], 1)
    repeat
        t += wait_real(0)
    until t >= till or St.fast or over(talk)
end)
St.add("anim", function(a) thing(a[1]):play(a[2], { fade = 0.3, hold = a[3] == "hold" }) end)
St.add("base", function(a) thing(a[1]):base(a[2]) end)
St.add("look", function(a) thing(a[1]):look(if a[2] then thing(a[2]) else nil) end)
St.add("sound", function(a) audio:play(a[1], { vol = number(a[2], 1) }) end)
St.add("music", function(a) play_music(a[1], number(a[2], 0.6)) end)
St.add("fade", function(a) fade_to(if a[1] == "out" then 0 else 1, if St.fast then 0.1 else number(a[2], 0.8)) end)
St.add("shake", function(a) cam:shake(number(a[1], 0.3)) end)
St.add("event", function(a) emit(a[1], { args = a }) end)
St.add("cutscene", function(a) require("skald/story").play(a[1]) end)
St.add("face", function(a)
    local talk, e, to = from, thing(a[1]), spot(a[2])
    local t = 0
    while e.alive and not over(talk) and t < 1.5 and math.abs(wrap(yaw_to(e.pos, to) - e.yaw)) > 2 do
        local dt = wait_real(0)
        t += dt
        if e.alive then turn(e, yaw_to(e.pos, to), 200, dt) end
    end
end)
St.add("walk", function(a)
    local talk, e, to = from, thing(a[1]), spot(a[2])
    local speed, near = number(a[3], 1.5), number(a[4], 0.9)
    local t, last = 0, e.pos
    while not over(talk) and dist(e.pos, to) > near and t < 12 do
        local dt = wait_real(0)
        if not e.alive then return end
        t += dt
        turn(e, yaw_to(e.pos, to), 300, dt)
        e.vel = dir_of(e.yaw) * speed
        if t > 1 and dist(e.pos, last) < 0.001 then break end
        last = e.pos
        if St.fast then e:teleport(to + dir_of(yaw_to(to, e.pos)) * near) end
    end
    e.vel = v3()
end)

return St
