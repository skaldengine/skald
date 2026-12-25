local SEEKS = 4
local frame, used = -1, 0

return function(Mind, count)
    function Mind:seek(o)
        local fights = self.foe ~= nil
        while true do
            if frame ~= time.now then
                frame, used = time.now, 0
            end
            if used < SEEKS then break end
            count("waits")
            wait(0)
            if fights and not self.foe then return {} end
        end
        used += 1
        count("seeks")
        return nav:seek(o)
    end

    function Mind:reach(goal, o, max)
        local e = self.e
        if self.keys then
            o = table.clone(o or {})
            local costs = table.clone(o.costs or {})
            for _, door in self.keys do
                costs[door] = 1
            end
            o.costs = costs
        end
        e:go_to(goal, o)
        local till = time.now + (max or 60)
        while time.now < till do
            wait(if self.slow > 1 or self.level == "calm" and self.easy then 0.1 else 0)
            local g = e.going
            if g == "there" then return true end
            if g == nil or g == "blocked" or g == "stuck" then return false end
        end
        return false
    end

    function Mind:turn_to(p, rate)
        local e = self.e
        local left = 4
        while left > 0 do
            local w = wrap(yaw_to(e.pos, p) - e.yaw)
            if math.abs(w) < 4 then return end
            turn(e, yaw_to(e.pos, p), (rate or 200) * clamp(math.abs(w) / 40, 0.2, 1), time.dt)
            left -= wait(0)
        end
    end

    function Mind:scan(secs)
        local e = self.e
        local t, yaw = 0, e.yaw
        while t < secs do
            e:look(e.pos + dir_of(yaw + rand(-65, 65)) * 6 + v3(0, 1.5, 0))
            local s = math.min(rand(0.9, 1.9), secs - t)
            t += math.max(wait(s), s)
        end
        e:look(nil)
    end
end
