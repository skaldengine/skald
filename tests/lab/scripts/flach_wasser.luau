-- 2D: Kisten schwimmen im Wasser, Funken steigen aus der Lava, was hineinfällt, spritzt.
on("splash", function(e)
    fx:burst({
        kind = "dust",
        pos = e.pos,
        count = math.floor(6 + e.speed * 3),
        area = v3(0.4, 0, 0),
        vel = v2(0, e.speed * 0.5),
        spread = 1.6,
        size = 0.06,
        life = 0.6,
        gravity = 9,
        color = { 0.6, 0.9, 1, 0.9 },
    })
    store.splashes = (store.splashes or 0) + 1
end)

function start()
    fx:emitter({
        kind = "sparks",
        pos = v2(30, 3.7),
        area = v3(2.6, 0, 0),
        rate = 9,
        vel = v2(0, 1.6),
        spread = 0.5,
        size = 0.04,
        life = 1.8,
        drag = 0.4,
        color = { 5, 1.8, 0.4, 1 },
    })
end
