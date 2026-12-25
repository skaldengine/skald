-- Slimes: wait, hop after the hero, get thrown back when hit. The king is one of them, only bigger.
local slimes = { all = {} }

-- hp: blows it takes, rest: seconds between hops, speed: m/s while hopping, sees: metres, reach: distance that hurts
local KINDS = {
    slime = { hp = 2, rest = 0.9, speed = 4.2, sees = 7, reach = 0.75, back = 7, color = { 0.6, 2.4, 1.3, 1 } },
    king = { hp = 12, rest = 1.0, speed = 6.0, sees = 9, reach = 1.6, back = 2.5, color = { 2.4, 0.8, 2.2, 1 } },
}

function slimes.add(e, kind)
    local s = { e = e, kind = KINDS[kind], hp = KINDS[kind].hp, king = kind == "king",
        t = rand(0.2, 1), hop = 0, home = e.pos }
    table.insert(slimes.all, s)
    return s
end

function slimes.start()
    slimes.all = {}
    for _, e in world:all("slime") do
        slimes.add(e, if e.name == "king" then "king" else "slime")
    end
end

local function burst(s, count)
    fx:burst({
        kind = "sparks",
        pos = s.e.pos + v2(0, 0.4),
        count = count,
        spread = 4,
        size = 0.05,
        life = 0.5,
        drag = 4,
        color = s.kind.color,
    })
end

-- `from` is where the blow came from. Returns true if that was the last one
function slimes.hit(s, from)
    s.hp -= 1
    local away = s.e.pos - from
    s.push = away / math.max(vector.magnitude(away), 0.1) * s.kind.back
    -- A small one loses its hop, the king does not mind
    if not s.king then
        s.hop, s.t = 0, math.max(s.t, 0.45)
    end
    s.e:flash()
    s.e:squash(1.3, 0.7)
    burst(s, 14)
    if s.hp > 0 then return false end
    table.remove(slimes.all, table.find(slimes.all, s))
    burst(s, if s.king then 120 else 40)
    s.e:collider(false)
    local e = s.e
    go(function()
        tween(0.35, function(k) e.dissolve = k end)
        e:remove()
    end)
    return true
end

local function think(s, dt, who)
    local e, kind = s.e, s.kind
    local way = who.pos - e.pos
    local far = vector.magnitude(way)
    if s.hop > 0 then
        s.hop -= dt
        if s.hop <= 0 then
            e.vel = v2(0, 0)
            e:squash(1.25, 0.75)
            if s.king then
                cam:shake(0.15)
                burst(s, 20)
            end
        end
        return
    end
    s.push = damp(s.push or v2(0, 0), v2(0, 0), 9, dt)
    e.vel = s.push
    s.t -= dt
    if s.t > 0 then return end
    -- Home again when there is nobody to be seen
    local goal = if far < kind.sees then way else s.home - e.pos + v2(rand(-1, 1), rand(-1, 1))
    local long = vector.magnitude(goal)
    s.t = kind.rest * rand(0.8, 1.3) * (if s.king and s.hp < 6 then 0.6 else 1)
    if long < 0.4 then return end
    s.hop = clamp(long / kind.speed, 0.2, 0.42)
    e.vel = goal / long * kind.speed
    e.flip = goal.x < 0
    e:play("hop", { again = true })
end

-- `hurt` is called when one of them touches the hero
function slimes.step(dt, who, hurt)
    for _, s in table.clone(slimes.all) do
        think(s, dt, who)
        if s.e.clip == "hop" and s.hop <= 0 then s.e:play("idle") end
        local way = who.pos - s.e.pos
        if vector.magnitude(v2(way.x, way.y * 1.3)) < s.kind.reach then hurt(s.e.pos) end
    end
end

return slimes
