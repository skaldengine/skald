-- Wen er für den wichtigsten Gegner hält, und in welcher Stimmung er deshalb ist. Beides folgt allein aus dem, was er
-- weiß.
-- So viele sieht er sich an, wenn er sich entscheidet
local NEAR = 12

return function(Mind, M)
    -- Der wichtigste Gegner von diesen. Tote vergisst er
    local function pick(self, all)
        local best, here = nil, self.e.pos
        for _, k in all do
            if k.who.alive and not (M.dead and M.dead(k.who)) then
                -- `judge(me, k)`: wie sehr ihn dieser etwas angeht, nil = gar nicht. Vergessen wird er deshalb nicht
                local extra = if self.judge then self.judge(self, k) else 0
                if not extra then continue end
                local d = dist(k.pos, here)
                local s = (if k.level == "spotted" then 2 else k.aware) + (if k.seen then 0.5 else 0) - d * 0.02 + extra
                -- Beim alten Gegner bleiben, wenn der neue nicht klar wichtiger ist
                if self.foe and self.foe.who == k.who then s += 0.25 end
                if not best or s > best.s then best = { s = s, k = k } end
            else
                if not k.who.alive then self.vanished = time.now end
                self.e:forget(k.who)
            end
        end
        return best and best.k
    end

    -- Ruhig, misstrauisch, suchend oder im Kampf? Das folgt allein aus dem, was er weiß.
    function Mind:look_around()
        -- In einer Schlacht kennt er Hunderte. Die besten genügen, dazu der bisherige Gegner
        local all = self.e:known(NEAR)
        local many = #all == NEAR
        if many and self.foe then table.insert(all, self.e:knows(self.foe.who)) end
        self.foe = pick(self, all)
        if many and not self.foe then self.foe = pick(self, self.e:known()) end
        local f = self.foe
        if f and f.level == "spotted" then
            if f.since < (self.o.lose or 3.5) then
                self:set_level("combat", f.how)
            else
                self:set_level("searching", string.format("lost for %.1f s", f.since))
            end
        elseif self.level == "combat" or self.level == "searching" then
            if self.level == "combat" then
                self:set_level("searching", "lost")
            elseif self:mood() > (self.o.search or 20) then
                self:set_level("calm", "gave up")
            end
        elseif f and f.level == "suspicious" then
            self:set_level("suspicious", f.how)
        elseif self.level == "suspicious" and self:mood() > 3 then
            self:set_level("calm", "nothing there")
        end
    end
end
