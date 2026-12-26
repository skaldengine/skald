import sys
from person import STEPS, STAND, Pose, figure
from form import Form
from cartwork import cartwork

PEOPLE = dict(
    man_a=("man", "textile_rust", "textile_grey", "straw", ("loincloth", "beard"), (1.06, 1.12)),
    man_b=("man", "textile_blue", "textile_brown", "cowl", ("bag", "coat"), (0.97, 0.95)),
    man_c=("man", "textile_green", "textile_grey", "felt", ("bag", "beard"), (1.12, 1.3)),
    woman_a=("woman", "textile_red", "linen", "hood", ("apron",), (1.0, 1.0)),
    woman_b=("woman", "textile_blue", "linen", "braid", ("apron", "cloak"), (0.94, 0.93)),
    woman_c=("woman", "textile_ochre", "textile_brown", "hood", ("cloak",), (1.12, 1.2)),
    kind_a=("kind", "textile_ochre", "textile_grey", "hair", (), (0.96, 0.98)),
    kind_b=("kind", "textile_green", "textile_brown", "braid", ("cloak",), (0.94, 0.95)),
)


def people(name):
    art, colour, second, hut, extra, build = PEOPLE[name]
    head = 0.72 if art == "kind" else 1.0
    for i in range(STEPS):
        for was, carries in (("walks", False), ("carries", True)):
            if art == "kind" and carries:
                continue
            f = Form(7)
            f.spot(k=head)
            figure(f, Pose(i / STEPS, carries), art, colour, second, hut, carries, extra, build)
            f.emit(f"{name}_{was}_{i}")
    for i in range(STAND):
        f = Form(7)
        f.spot(k=head)
        figure(f, Pose(None, False, i / STAND), art, colour, second, hut, False, extra, build)
        f.emit(f"{name}_stands_{i}")


if __name__ == "__main__":
    for n in PEOPLE:
        if len(sys.argv) < 2 or n in sys.argv[1:]:
            people(n)
    if len(sys.argv) < 2 or "cart" in sys.argv[1:]:
        for i in range(STEPS):
            cartwork(i / STEPS, False).emit(f"cart_empty_{i}")
            cartwork(i / STEPS, True).emit(f"cart_filled_{i}")
