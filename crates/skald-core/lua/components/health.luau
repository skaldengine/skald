local Health = component({
    hp = slider(100, 0, 1000),
    shield = slider(0, 0, 1000),
    regen = slider(0, 0, 100, "/s"),
    after = slider(4, 0, 60, "s"),
    team = "",
    safe = slider(0, 0, 5, "s"),
    gone = slider(-1, -1, 60, "s"),
})
Health.main = "hp"
Health.saves = { "hp", "max", "shield", "most", "dead" }
Health.help = {
    "Can be hurt and can die",
    hp = "Health at the beginning, and the most it can have",
    shield = "Taken first when it is hurt",
    regen = "How much comes back by itself",
    after = "Comes back only after this time without being hurt",
    team = "Members of one team cannot hurt each other",
    safe = "Nothing hurts it for this long after a hit",
    gone = "Removes the object this long after it died, -1 never does",
}

function Health:start()
    self.max, self.most = self.max or self.hp, self.most or self.shield
    self.dead = self.dead or false
    self.immune, self.quiet, self.since, self.k = 0, 99, 0, self.hp / math.max(self.max, 0.001)
end
function Health:hurt(amount, options) return require("skald/health").hurt(self.object, amount, options) end
function Health:heal(amount) return require("skald/health").heal(self.object, amount) end
function Health:kill(by, kind) return require("skald/health").kill(self.object, by, kind) end
function Health:reset() return require("skald/health").reset(self.object) end
function Health:tick(dt)
    self.immune = math.max(self.immune - dt, 0)
    self.quiet += dt
    if self.dead then
        self.since += dt
        self.k = 0
        if self.gone >= 0 and self.since >= self.gone then self.object:remove() end
        return
    end
    if self.regen > 0 and self.quiet > self.after then
        if self.most > 0 then
            self.shield = math.min(self.shield + self.regen * dt, self.most)
        else
            self.hp = math.min(self.hp + self.regen * dt, self.max)
        end
    end
    self.k = self.hp / self.max
end

return Health
