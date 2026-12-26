local seed = 7
local function rand(a, b)
    seed = (seed * 16807) % 2147483647
    return a + (b - a) * seed / 2147483647
end
local men = {}
for k = 1, 200 do
    local at = vector.create(rand(-40, 40), 0, rand(-40, 40))
    men[k] = { at = at, x = rand(-40, 40), z = rand(-40, 40), hp = k * 7 % 100, id = k }
end
local C = {}

function C.vectors_from_tables()
    local sum = vector.zero
    for _, m in men do
        for _, o in men do
            local d = m.at - o.at
            local l = vector.magnitude(d)
            if l > 0 and l < 6 then sum += d / (l * l) end
        end
    end
    return sum.x + sum.z, 40000
end
function C.vectors_annotated()
    local sum = vector.zero
    for _, m in men do
        local a: vector = m.at
        for _, o in men do
            local b: vector = o.at
            local d = a - b
            local l = vector.magnitude(d)
            if l > 0 and l < 6 then sum += d / (l * l) end
        end
    end
    return sum.x + sum.z, 40000
end
function C.vectors_as_parameters()
    local function pull(a, b, rate) return a + (b - a) * rate end
    local at = vector.zero
    for k = 1, 100 do
        for _, m in men do at = pull(at, m.at, 0.1) end
    end
    return at.x, 20000
end
function C.numbers_from_tables()
    local sum = 0
    for _, m in men do
        for _, o in men do
            local x, z = m.x - o.x, m.z - o.z
            local l = math.sqrt(x * x + z * z)
            if l > 0 and l < 6 then sum += x / l end
        end
    end
    return sum, 40000
end
function C.numbers_only()
    local s = 0
    for k = 1, 100000 do s = s * 0.5 + k % 7 end
    return s, 100000
end
function C.fields()
    local n = 0
    for _ = 1, 100 do
        for _, m in men do
            m.hp = m.hp + 1
            if m.hp > 100 then m.hp = 0 end
            n += m.id
        end
    end
    return n, 20000
end
function C.calls()
    local function add(a, b)
        if a > 1e9 then return b end
        return a + b
    end
    local f = { add = add }
    local s = 0
    for k = 1, 50000 do s = f.add(s, k) end
    return s, 50000
end
function C.small_tables()
    local n = 0
    for k = 1, 10000 do
        local t = { x = k, y = k + 1, z = k + 2 }
        n += t.y
    end
    return n, 10000
end
function C.closures()
    local n = 0
    for k = 1, 10000 do
        local f = function() return k end
        n += f()
    end
    return n, 10000
end
function C.texts()
    local n = 0
    for k = 1, 5000 do n += #string.format("%d:%d", k, k // 3) end
    return n, 5000
end
function C.sorting()
    local list = table.clone(men)
    table.sort(list, function(a, b) return if a.hp == b.hp then a.id < b.id else a.hp < b.hp end)
    return list[1].id, 200
end
function C.coroutines()
    local n = 0
    local co = coroutine.wrap(function()
        while true do n += coroutine.yield() end
    end)
    co()
    for _ = 1, 5000 do co(1) end
    return n, 5000
end
function C.map_math()
    local s = 0
    for k = 1, 20000 do
        s += math.sin(k * 0.01) * math.cos(k * 0.02) + math.clamp(k * 0.1, 0, 5) + math.max(k, 3)
    end
    return s, 20000
end
return C
