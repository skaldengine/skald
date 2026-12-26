local T = {}

function T.seek(list, width, t)
    local a, b = 0, #list // width - 1
    if t >= list[b * width + 1] then return b * width, b * width, 0 end
    while b - a > 1 do
        local mid = (a + b) // 2
        if list[mid * width + 1] <= t then a = mid else b = mid end
    end
    local from, to = list[a * width + 1], list[b * width + 1]
    return a * width, b * width, clamp((t - from) / math.max(to - from, 1e-6), 0, 1)
end
function T.mul(ax, ay, az, aw, bx, by, bz, bw)
    return aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz
end
function T.turned(q, v)
    local u = v3(q[1], q[2], q[3])
    return v + 2 * vector.cross(u, vector.cross(u, v) + v * q[4])
end
function T.slerp(list, a, b, k)
    local ax, ay, az, aw = list[a + 2], list[a + 3], list[a + 4], list[a + 5]
    local bx, by, bz, bw = list[b + 2], list[b + 3], list[b + 4], list[b + 5]
    local d = ax * bx + ay * by + az * bz + aw * bw
    local sign = if d < 0 then -1 else 1
    local i, j = 1 - k, k * sign
    if d * sign < 0.9995 then
        local w = math.acos(d * sign)
        i, j = math.sin((1 - k) * w) / math.sin(w), math.sin(k * w) / math.sin(w) * sign
    end
    return ax * i + bx * j, ay * i + by * j, az * i + bz * j, aw * i + bw * j
end
function T.stand(e)
    local x, y, z = e.right, e.up, -e.forward
    local w = math.sqrt(math.max(1 + x.x + y.y + z.z, 0)) / 2
    local a = math.sqrt(math.max(1 + x.x - y.y - z.z, 0)) / 2
    local b = math.sqrt(math.max(1 - x.x + y.y - z.z, 0)) / 2
    local c = math.sqrt(math.max(1 - x.x - y.y + z.z, 0)) / 2
    local most = math.max(w, a, b, c)
    if most == w then return { (y.z - z.y) / 4 / w, (z.x - x.z) / 4 / w, (x.y - y.x) / 4 / w, w } end
    if most == a then return { a, (x.y + y.x) / 4 / a, (z.x + x.z) / 4 / a, (y.z - z.y) / 4 / a } end
    if most == b then return { (x.y + y.x) / 4 / b, b, (y.z + z.y) / 4 / b, (z.x - x.z) / 4 / b } end
    return { (z.x + x.z) / 4 / c, (y.z + z.y) / 4 / c, c, (x.y - y.x) / 4 / c }
end
function T.home(e, home)
    local up, now = e.parent, e.local_pos
    if not up or now == home then return if up then e.pos else home end
    local d = (home - now) * up.world_scale
    return e.pos + up.right * d.x + up.up * d.y - up.forward * d.z
end

return T
