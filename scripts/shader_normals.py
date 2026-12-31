from shader_host import numbers

THINGS = (
    "a ball three times as long",
    "a long ball that leans",
    "relief on a wide, flat slab",
    "a ball of any even size",
    "a ball as it was made",
)


def normals():
    wrong = []
    for name, row in zip(THINGS, numbers("stretched", len(THINGS))):
        turned, beside = (max(r[k] for r in row) for k in (0, 1))
        print(f"{name:29} normals up to {turned:.3f} degrees off, what lies on it up to {beside:.3f}")
        if turned > (0 if name in THINGS[3:] else 0.05):
            wrong.append(f"{name}: its normals are {turned:.3f} degrees off")
        if beside > 0.05:
            wrong.append(f"{name}: slopes, stickers and shaders of the game are {beside:.3f} degrees off")
    return wrong
