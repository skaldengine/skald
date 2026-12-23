-- Kann verletzt werden und sterben. Rechnen tut skald/health
local Health = {
    keys = { hp = 100, shield = 0, regen = 0, after = 4, team = "", safe = 0, gone = -1 },
}
function Health.new(_, o)
    return {
        hp = o.hp, max = o.hp, shield = o.shield, team = o.team, dead = false, immune = 0, quiet = 99, since = 0, k = 1,
    }
end
function Health:tick(dt)
    local o = self.o
    self.immune = math.max(self.immune - dt, 0)
    self.quiet += dt
    if self.dead then
        self.since += dt
        if o.gone >= 0 and self.since >= o.gone then self.e:remove() end
        self.k = 0
        return
    end
    if o.regen > 0 and self.quiet > o.after then
        if o.shield > 0 then
            self.shield = math.min(self.shield + o.regen * dt, o.shield)
        else
            self.hp = math.min(self.hp + o.regen * dt, self.max)
        end
    end
    self.k = self.hp / self.max
end
function Health:state() return { hp = self.hp, shield = self.shield, dead = self.dead } end
function Health:restore(s)
    self.hp, self.shield, self.dead = s.hp, s.shield, s.dead
end
return Health
