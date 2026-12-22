-- szene: start
-- zeit: 60
-- Testspieler für `skald test`: geht durch das Tor zum Kristall und berührt ihn.
return function()
    local held, kristall = world:find("held"), world:find("kristall")
    if store.beruehrt then pass("Kristall berührt nach " .. math.floor(time.now) .. " s") end
    local ziel = if held.pos.z > 13 then v3(0, 0, 11.5) else kristall.pos
    if dist(held.pos, kristall.pos) < 1.9 then return { use = math.floor(time.now * 2) % 2 == 0 } end
    -- Eingaben sind relativ zur Kamera
    local d, vorn = vector.normalize(flat(ziel - held.pos)), vector.normalize(flat(cam.target - cam.pos))
    return { x = vector.dot(d, vector.cross(vorn, UP)), y = vector.dot(d, vorn), sprint = held.pos.z > 13 }
end
