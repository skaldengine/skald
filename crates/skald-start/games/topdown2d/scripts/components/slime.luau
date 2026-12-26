-- Waits, hops after the hero, and is thrown back when it is hit. The king is one of them, only bigger
local Slime = component({
    king = false, -- no blow stops its hop, the ground shakes under it, and it hurries when half of it is gone
    hp = 2, -- blows it takes
    rest = slider(0.9, 0.1, 5, "s"), -- between two hops
    speed = slider(4.2, 0, 20, "m/s"), -- while it hops
    sees = slider(7, 0, 30, "m"), -- how far away it notices the hero
    reach = slider(0.75, 0, 5, "m"), -- how near it hurts
    back = slider(7, 0, 20, "m/s"), -- how fast a blow throws it back
    color = { 0.6, 2.4, 1.3, 1 }, -- of its sparks
})

function Slime:start()
    self.hero = world:find("hero")
    self.full = self.hp
    self.home = self.object.pos
    self.wait, self.hop, self.push = rand(0.2, 1), 0, v2(0, 0)
end

function Slime:burst(count)
    fx:burst({
        kind = "sparks",
        pos = self.object.pos + v2(0, 0.4),
        count = count,
        spread = 4,
        size = 0.05,
        life = 0.5,
        drag = 4,
        color = self.color,
    })
end

-- `from` is where the blow came from. Returns true if that was the last one
function Slime:hit(from)
    local e = self.object
    self.hp -= 1
    local away = e.pos - from
    self.push = away / math.max(vector.magnitude(away), 0.1) * self.back
    -- A small one loses its hop, the king does not mind
    if not self.king then
        self.hop, self.wait = 0, math.max(self.wait, 0.45)
    end
    e:flash()
    e:squash(1.3, 0.7)
    self:burst(14)
    if self.hp > 0 then return false end
    self:burst(if self.king then 120 else 40)
    e:collider(false)
    go(function()
        tween(0.35, function(k) e.dissolve = k end)
        e:remove()
    end)
    return true
end

function Slime:think(dt)
    local e = self.object
    local way = self.hero.pos - e.pos
    if self.hop > 0 then
        self.hop -= dt
        if self.hop <= 0 then
            e.vel = v2(0, 0)
            e:squash(1.25, 0.75)
            if self.king then
                cam:shake(0.15)
                self:burst(20)
            end
        end
        return
    end
    self.push = damp(self.push, v2(0, 0), 9, dt)
    e.vel = self.push
    self.wait -= dt
    if self.wait > 0 then return end
    -- Home again when there is nobody to be seen
    local seen = vector.magnitude(way) < self.sees
    local goal = if seen then way else self.home - e.pos + v2(rand(-1, 1), rand(-1, 1))
    local long = vector.magnitude(goal)
    local angry = self.king and self.hp < self.full / 2
    self.wait = self.rest * rand(0.8, 1.3) * (if angry then 0.6 else 1)
    if long < 0.4 then return end
    self.hop = clamp(long / self.speed, 0.2, 0.42)
    e.vel = goal / long * self.speed
    e.flip = goal.x < 0
    e:play("hop", { again = true })
end

function Slime:tick(dt)
    if self.hp <= 0 then return end
    local e = self.object
    self:think(dt)
    if e.clip == "hop" and self.hop <= 0 then e:play("idle") end
    local way = self.hero.pos - e.pos
    -- scripts/start.luau hears this and takes a heart
    if vector.magnitude(v2(way.x, way.y * 1.3)) < self.reach then emit("stung", { from = e.pos }) end
end

return Slime
