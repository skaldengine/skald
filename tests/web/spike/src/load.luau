local function walk(n)
    return if n < 2 then n else walk(n - 1) + walk(n - 2)
end

local all = {}
for i = 1, 400 do
    all[i] = { pos = vector.create(i, 0, i % 20), speed = vector.create(1, 0.5, 0), name = "thing" .. i, seen = 0 }
end
local sum = 0
for frame = 1, 60 do
    for _, a in all do
        a.pos += a.speed * (1 / 60)
        local far = vector.magnitude(a.pos - vector.create(20, 0, 10))
        if far < 15 then
            a.seen += 1
            sum += math.sin(far) * a.seen
        end
    end
    if frame % 10 == 0 then
        table.sort(all, function(a, b)
            return a.pos.x > b.pos.x
        end)
        sum += #string.format("%s %d", all[1].name, frame)
    end
end
return walk(22) + sum
