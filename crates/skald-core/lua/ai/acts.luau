-- Bausteine für Abläufe, `me:reach(…)`, `me:turn_to(…)`, `me:scan(…)`. Jeder wartet, bis er fertig ist.
return function(Mind)
    -- Hingehen und warten. Rückgabe: true, wenn er angekommen ist
    function Mind:reach(goal, o, max)
        local e = self.e
        e:go_to(goal, o)
        local till = time.now + (max or 60)
        while time.now < till do
            -- Wer es nicht eilig hat, sieht nur ab und zu nach: In einem Dorf gehen Hunderte
            wait(if self.easy and self.level == "calm" then 0.1 else 0)
            local g = e.going
            if g == "there" then return true end
            if g == nil or g == "blocked" or g == "stuck" then return false end
        end
        return false
    end

    -- Sich hindrehen
    function Mind:turn_to(p, rate)
        local e = self.e
        for _ = 1, 240 do
            local w = wrap(yaw_to(e.pos, p) - e.yaw)
            if math.abs(w) < 4 then return end
            turn(e, yaw_to(e.pos, p), (rate or 200) * clamp(math.abs(w) / 40, 0.2, 1), time.dt)
            wait(0)
        end
    end

    -- Stehen und umherschauen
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
