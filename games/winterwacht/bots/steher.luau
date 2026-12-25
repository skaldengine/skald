-- scene: winterwacht
-- time: 120
-- Zieht das Schwert und wehrt sich nicht: der Wächter muss den Helden besiegen, danach geht es in der Arena weiter.
local WEG = { v3(1.3, 0, 24), v3(0.3, 0, 13), v3(0, 0, 1.45) }
local i, t, kampf = 1, 0, 0
return function(dt)
    t += dt
    local held = world:find("held")
    if store.checkpoint == "arena" then
        kampf += dt
        if store.steher_fiel and held.clip ~= "tod" and kampf > 3 then
            pass("Held fällt nach " .. store.steher_fiel .. " s, Neustart in der Arena klappt")
        end
        if held.clip == "tod" and not store.steher_fiel then
            store.steher_fiel = math.floor(kampf)
            kampf = 0
        end
        if kampf > 60 then fail("Der Wächter trifft einen stehenden Gegner nicht") end
        return {}
    end
    if dist(held.pos, WEG[i]) < 1.2 and i < 3 then
        i += 1
    end
    local d = vector.normalize(flat(WEG[i] - held.pos) + v3(0, 0, 0.0001))
    local f = vector.normalize(flat(cam.target - cam.pos))
    return {
        x = d.x * -f.z + d.z * f.x,
        y = d.x * f.x + d.z * f.z,
        sprint = dist(held.pos, WEG[3]) > 6,
        use = math.floor(t * 2) % 2 == 0,
        skip = true,
    }
end
