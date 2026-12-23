-- Worauf die Maus zeigt, oder der Stick eines Gamepads.
--   pointer.show(true)
--   local at = pointer.ground(0)
local M = { x = 960, y = 540, on = false, click = false, drag = nil, speed = 1100 }
M.key = "attack"
local start, done = nil, nil

-- Strahl durch einen Punkt des Bildschirms. ui:project kennt die Öffnung, die gerade wirklich gilt
function M.ray(x, y, c, pane)
    c = c or cam
    x, y = x or M.x, y or M.y
    local ahead = vector.normalize(c.target - c.pos)
    local right = vector.normalize(vector.cross(ahead, UP))
    local up = vector.cross(right, ahead)
    local vx, vy, vw, vh = ui:view(pane or 1)
    local mx, my = vx + vw / 2, vy + vh / 2
    local px = ui:project(c.pos + ahead + right * 0.1, pane or 1)
    local k = (px - mx) * 10
    return c.pos, vector.normalize(ahead + right * ((x - mx) / k) + up * ((my - y) / k))
end
function M.hit(max)
    local from, dir = M.ray()
    return world:ray(from, dir, max or 200)
end
-- Punkt auf einer waagrechten Ebene, nil über dem Horizont
function M.ground(level, x, y, c, pane)
    local from, dir = M.ray(x, y, c, pane)
    if dir.y > -0.01 then return nil end
    return from + dir * ((from.y - (level or 0)) / -dir.y)
end
-- Das Ding mit diesem Tag, das dem Zeiger am nächsten ist, höchstens `reach` Punkte entfernt
function M.over(tag, reach)
    local best, far = nil, reach or 60
    for _, e in world:all(tag) do
        if not e.visible then continue end
        local x, y, seen = ui:project(e.pos + UP * e.height * 0.5)
        if not seen then continue end
        local d = math.sqrt((x - M.x) ^ 2 + (y - M.y) ^ 2)
        if d < far then
            best, far = e, d
        end
    end
    return best
end
-- Dinge im Rahmen, sobald er losgelassen wird, sonst nil
function M.box(tag)
    if not done then return nil end
    local out = {}
    for _, e in world:all(tag) do
        local x, y, seen = ui:project(e.pos + UP * e.height * 0.5)
        if seen and x > done.x and x < done.x2 and y > done.y and y < done.y2 then table.insert(out, e) end
    end
    return out
end
local function sorted(ax, ay, bx, by)
    return { x = math.min(ax, bx), y = math.min(ay, by), x2 = math.max(ax, bx), y2 = math.max(ay, by) }
end
local function step(_, real)
    M.click, done = false, nil
    if input.pointer_x and not input.pad then
        M.x, M.y, M.pad = input.pointer_x, input.pointer_y, false
    elseif input.pointer_x and input.look_x == 0 and input.look_y == 0 and not M.pad then
        M.x, M.y = input.pointer_x, input.pointer_y
    elseif input.pad then
        -- Der rechte Stick schiebt einen eigenen Zeiger
        M.pad = true
        local k = M.speed / 220
        M.x = clamp(M.x + input.look_x * k, 0, ui.width)
        M.y = clamp(M.y + input.look_y * k, 0, 1080)
    end
    if input:down(M.key) then
        start = start or { M.x, M.y }
        local wide = math.max(math.abs(M.x - start[1]), math.abs(M.y - start[2]))
        if wide > 12 or M.drag then M.drag = sorted(start[1], start[2], M.x, M.y) end
    elseif start then
        if M.drag then done = M.drag else M.click = true end
        start, M.drag = nil, nil
    end
end
local function paint()
    if M.drag and M.frame ~= false then
        local d = M.drag
        ui:rect(d.x, d.y, d.x2 - d.x, d.y2 - d.y, { 0.6, 0.85, 1, 0.10 }, 2)
        ui:frame(d.x, d.y, d.x2 - d.x, d.y2 - d.y, 1.5, { 0.7, 0.9, 1, 0.8 }, 2)
    end
    if M.pad and M.on then
        ui:ring(M.x, M.y, 11, 2.5, 1, { 1, 1, 1, 0.9 })
        ui:rect(M.x - 2, M.y - 2, 4, 4, { 1, 1, 1, 0.9 }, 2)
    end
end
local running = false
function M.show(on)
    M.on = on
    input:cursor(on)
    if running then return end
    running = true
    on_tick(step, -80)
    on_draw(paint, 30)
end

return M
