-- Waffen als Daten: lesen, halten, Schritt für Schritt schießen. Wer sie hält, weiß dieses Modul nicht.
-- Figuren damit gibt es in `skald/shooter`. Beschreibung in docs/en/weapons.md
local desc = require("skald/arms/desc")
local gun = require("skald/arms/gun")

return {
    load = desc.load,
    all = desc.all,
    define = desc.define,
    check = desc.check,
    hold = gun.hold,
    now = gun.now,
    step = gun.step,
    give = gun.give,
    drop = gun.drop,
    fill = gun.fill,
    spread = gun.spread,
    fall = gun.fall,
    damage = gun.damage,
    kill_time = gun.kill_time,
    luck = gun.luck,
    rays = gun.rays,
}
